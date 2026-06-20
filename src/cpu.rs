use crate::*;

impl Gba {
    #[inline(always)]
    pub fn step_cpu(&mut self) -> u32 {
        // Interrupt dispatch / wake from halt
        if !self.flag(FLAG_I) && (self.ie & self.if_ & 0x3FFF) != 0 && (read_u16_le(&self.io, 0x208) & 1) != 0 {
            self.halted = false;
            let pc = self.regs[15];
            let old_cpsr = self.cpsr;
            let was_thumb = self.thumb;
            self.set_mode(MODE_IRQ);
            self.set_flag(FLAG_I, true);
            self.set_flag(FLAG_T, false);
            self.thumb = false;
            self.spsr_irq = old_cpsr;
            // LR_irq is set so that the standard SUBS PC,LR,#4 return resumes at the
            // instruction that would have been executed next.
            self.regs[14] = pc.wrapping_add(4);
            self.regs[15] = 0x18;
            return 3;
        }
        if self.halted {
            return 1;
        }
        let pc = self.regs[15];
        if self.thumb {
            self.step_thumb(pc)
        } else {
            self.step_arm(pc)
        }
    }

    fn step_arm(&mut self, pc: u32) -> u32 {
        let opcode = self.read32(pc);
        self.regs[15] = pc.wrapping_add(4);
        let op = (opcode >> 25) & 0b111;
        match op {
            0b000 => {
                // Miscellaneous load/store (LDRH/STRH/LDRSB/LDRSH) when bit 4 and bit 7 are set
                // and it is not a multiply (bits 7-4 == 1001).
                if ((opcode >> 4) & 1) != 0 && ((opcode >> 7) & 1) != 0 && ((opcode >> 4) & 0xF) != 0x9 {
                    self.arm_misc_load_store(opcode, pc)
                } else {
                    self.arm_data_processing(opcode, pc)
                }
            }
            0b001 => self.arm_data_processing(opcode, pc),
            0b010 => self.arm_load_store_word_byte(opcode, pc),
            0b011 => self.arm_misc_load_store(opcode, pc),
            0b100 => self.arm_block_transfer(opcode, pc),
            0b101 => self.arm_branch(opcode, pc),
            0b110 => { /* coprocessor - undefined */ self.regs[15] = pc.wrapping_add(4); 1 }
            0b111 => self.arm_swi_or_bkpt(opcode, pc),
            _ => 1,
        }
    }

    fn step_thumb(&mut self, pc: u32) -> u32 {
        let opcode = self.read16(pc);
        self.regs[15] = pc.wrapping_add(2);
        let op5 = (opcode >> 11) & 0x1F;
        match op5 {
            0b00000..=0b00010 => self.thumb_move_shifted(opcode),
            0b00011 => self.thumb_add_subtract(opcode),
            0b00100..=0b00111 => self.thumb_immediate(opcode),
            0b01000 => {
                if ((opcode >> 10) & 1) != 0 {
                    self.thumb_hi_reg_bx(opcode)
                } else {
                    self.thumb_alu(opcode)
                }
            }
            0b01001 => self.thumb_pc_relative_load(opcode, pc),
            0b01011 => self.thumb_load_store_reg_offset(opcode),
            0b01100..=0b01101 => self.thumb_load_store_immediate_word_byte(opcode),
            0b10000..=0b10001 => self.thumb_load_store_halfword(opcode),
            0b10010..=0b10011 => self.thumb_load_store_sp_relative(opcode),
            0b10010..=0b10011 => self.thumb_load_address(opcode, pc),
            0b10100..=0b10101 => self.thumb_add_offset_sp(opcode),
            0b10110 | 0b10111 => {
                let sub = (opcode >> 9) & 0x3;
                if sub == 0b00 {
                    self.thumb_add_offset_sp(opcode)
                } else if sub == 0b10 {
                    self.thumb_push_pop(opcode)
                } else {
                    1
                }
            }
            0b11000..=0b11001 => self.thumb_multiple_load_store(opcode),
            0b11010..=0b11011 => self.thumb_conditional_branch(opcode, pc),
            0b11100 => self.thumb_unconditional_branch(opcode, pc),
            0b11101..=0b11111 => self.thumb_long_branch_link(opcode, pc),
            _ => 1,
        }
    }

    // --- ARM ---
    fn arm_data_processing(&mut self, opcode: u32, pc: u32) -> u32 {
        // BX
        if (opcode & 0x0FF000F0) == 0x01200010 {
            let rm = (opcode & 0xF) as usize;
            let target = if rm == 15 { pc.wrapping_add(8) } else { self.regs[rm] };
            self.thumb = (target & 1) != 0;
            self.set_flag(FLAG_T, self.thumb);
            self.regs[15] = target & !1;
            return 1;
        }
        // MRS/MSR (bits 25-23 must be 0b010)
        if ((opcode >> 23) & 0b111) == 0b010 {
            let use_spsr = ((opcode >> 22) & 1) != 0;
            if ((opcode >> 21) & 1) == 0 {
                // MRS Rd, PSR
                let rd = ((opcode >> 12) & 0xF) as usize;
                self.regs[rd] = if use_spsr { self.spsr_current() } else { self.cpsr };
            } else {
                // MSR PSR_fields, Rm/imm
                let source = if ((opcode >> 25) & 1) != 0 {
                    let imm = opcode & 0xFF;
                    let rot = ((opcode >> 8) & 0xF) * 2;
                    imm.rotate_right(rot)
                } else {
                    let rm = (opcode & 0xF) as usize;
                    self.regs[rm]
                };
                let mask = (opcode >> 16) & 0xF;
                self.msr(use_spsr, mask, source);
            }
            return 1;
        }
        let i = (opcode >> 25) & 1 != 0;
        let s = (opcode >> 20) & 1 != 0;
        let rn = ((opcode >> 16) & 0xF) as usize;
        let rd = ((opcode >> 12) & 0xF) as usize;
        let subcode = (opcode >> 21) & 0xF;
        let mut operand2;
        let mut shifter_carry = self.flag(FLAG_C);
        if i {
            let imm = opcode & 0xFF;
            let rot = ((opcode >> 8) & 0xF) * 2;
            operand2 = imm.rotate_right(rot);
            if rot == 0 { shifter_carry = self.flag(FLAG_C); } else { shifter_carry = (operand2 >> 31) & 1 != 0; }
        } else {
            let rm = (opcode & 0xF) as usize;
            let shift_type = (opcode >> 5) & 0b11;
            let reg_shift = (opcode >> 4) & 1 != 0;
            let val = if rm == 15 { pc.wrapping_add(8) } else { self.regs[rm] };
            let shift_amount;
            if reg_shift {
                let rs = ((opcode >> 8) & 0xF) as usize;
                shift_amount = self.regs[rs] & 0xFF;
                // +1 I cycle for register shift
            } else {
                shift_amount = (opcode >> 7) & 0x1F;
            }
            let (v, c) = self.shift(val, shift_type, shift_amount, self.flag(FLAG_C));
            operand2 = v;
            shifter_carry = c;
        }
        let a = if rn == 15 { pc.wrapping_add(8) } else { self.regs[rn] };
        let mut result: u32 = 0;
        match subcode {
            0x0 => { result = a & operand2; }
            0x1 => { result = a ^ operand2; }
            0x2 => { let (r, c, v) = self.sub_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x3 => { let (r, c, v) = self.sub_flags(operand2, a); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x4 => { let (r, c, v) = self.add_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x5 => { let (r, c, v) = self.add_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x6 => { let (r, c, v) = self.add_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x7 => { let (r, c, v) = self.sub_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0x8 => { result = a & operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            0x9 => { result = a ^ operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            0xA => { let (r, c, v) = self.sub_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0xB => { let (r, c, v) = self.add_flags(a, operand2); result = r; if s { self.set_flag(FLAG_C, c); self.set_flag(FLAG_V, v); } }
            0xC => { result = a | operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            0xD => { result = operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            0xE => { result = a & !operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            0xF => { result = !operand2; if s { self.set_flag(FLAG_C, shifter_carry); } }
            _ => {}
        }
        // ARM multiplier field: bits 7-4 must be 1001 for MUL/MLA/UMULL/etc.
        // Detect MUL/MLA inside data-processing class (op=0b000, bit 4 set).
        // This check must come before the bottom flag-write block.
        if !i && ((opcode >> 4) & 0xF) == 0x9 {
            let rm = (opcode & 0xF) as usize;
            let rs = ((opcode >> 8) & 0xF) as usize;
            let rd_mul = ((opcode >> 16) & 0xF) as usize;
            let rn_mul = ((opcode >> 12) & 0xF) as usize;
            let a = if rm == 15 { pc.wrapping_add(8) } else { self.regs[rm] };
            let b = if rs == 15 { pc.wrapping_add(8) } else { self.regs[rs] };
            let signed = ((opcode >> 22) & 1) != 0;
            let accumulate = ((opcode >> 21) & 1) != 0;
            let long = ((opcode >> 23) & 1) != 0;
            if long {
                let result = if signed {
                    ((a as i32 as i64) * (b as i32 as i64)) as u64
                } else {
                    (a as u64) * (b as u64)
                };
                let result = if accumulate {
                    result.wrapping_add(((self.regs[rd_mul] as u64) << 32) | (self.regs[rn_mul] as u64))
                } else { result };
                self.regs[rd_mul] = (result >> 32) as u32;
                self.regs[rn_mul] = result as u32;
                if s {
                    self.set_flag(FLAG_Z, result == 0);
                    self.set_flag(FLAG_N, (result >> 63) & 1 != 0);
                }
            } else {
                let mut result = a.wrapping_mul(b);
                if accumulate {
                    // MLA accumulates from Rn, not Rs/Rm; Rn field is bits 12-15.
                    let acc = if rn_mul == 15 { pc.wrapping_add(8) } else { self.regs[rn_mul] };
                    result = result.wrapping_add(acc);
                }
                // ARM multiply: Rd = Rm * Rs; the "Rd" field for MUL/MLA is bits 16-19,
                // while Rn (bits 12-15) is the accumulator. Write result to Rd (rd_mul).
                self.regs[rd_mul] = result;
                if s {
                    self.set_flag(FLAG_Z, result == 0);
                    self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
                }
            }
            return 1;
        }
        if s {
            self.set_flag(FLAG_Z, result == 0);
            self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
            if rd == 15 {
                // SPSR->CPSR for exception returns
                let new_cpsr = match self.mode() {
                    MODE_FIQ => self.spsr_fiq,
                    MODE_IRQ => self.spsr_irq,
                    MODE_SVC => self.spsr_svc,
                    MODE_ABT => self.spsr_abt,
                    MODE_UND => self.spsr_und,
                    _ => self.cpsr,
                };
                self.cpsr = new_cpsr;
                self.thumb = (self.cpsr & FLAG_T) != 0;
                self.regs[15] = result & !1;
            } else {
                // CMP/CMN/TST/TEQ (subcodes A,B,8,9) do not write Rd
                if subcode != 0x8 && subcode != 0x9 && subcode != 0xA && subcode != 0xB {
                    self.regs[rd] = result;
                }
            }
        } else {
            self.regs[rd] = result;
        }
        1
    }

    fn arm_load_store_word_byte(&mut self, opcode: u32, pc: u32) -> u32 {
        let load = (opcode >> 20) & 1 != 0;
        let byte = (opcode >> 22) & 1 != 0;
        let up = (opcode >> 23) & 1 != 0;
        let pre = (opcode >> 24) & 1 != 0;
        let rn = ((opcode >> 16) & 0xF) as usize;
        let rd = ((opcode >> 12) & 0xF) as usize;
        let mut offset = opcode & 0xFFF;
        let mut addr = if rn == 15 { pc.wrapping_add(8) } else { self.regs[rn] };
        if pre {
            addr = if up { addr.wrapping_add(offset) } else { addr.wrapping_sub(offset) };
        }
        if load {
            let val = if byte { self.read8(addr) as u32 } else { self.read32(addr) };
            self.regs[rd] = val;
        } else {
            let val = self.regs[rd];
            if byte { self.write8(addr, val as u8); } else { self.write32(addr, val); }
        }
        if !pre || ((opcode >> 21) & 1 != 0) {
            if !pre {
                addr = self.regs[rn];
                addr = if up { addr.wrapping_add(offset) } else { addr.wrapping_sub(offset) };
            }
            self.regs[rn] = addr;
        }
        1
    }

    fn arm_misc_load_store(&mut self, opcode: u32, pc: u32) -> u32 {
        // LDRH/STRH/LDRSB/LDRSH
        let load = (opcode >> 20) & 1 != 0;
        let pre = (opcode >> 24) & 1 != 0;
        let up = (opcode >> 23) & 1 != 0;
        let i = (opcode >> 22) & 1 != 0;
        let rn = ((opcode >> 16) & 0xF) as usize;
        let rd = ((opcode >> 12) & 0xF) as usize;
        let mut offset;
        if i {
            let hi = (opcode >> 8) & 0xF;
            let lo = opcode & 0xF;
            offset = (hi << 4) | lo;
        } else {
            let rm = (opcode & 0xF) as usize;
            offset = if rm == 15 { pc.wrapping_add(8) } else { self.regs[rm] };
        }
        let mut addr = if rn == 15 { pc.wrapping_add(8) } else { self.regs[rn] };
        if pre {
            addr = if up { addr.wrapping_add(offset) } else { addr.wrapping_sub(offset) };
        }
        let h = (opcode >> 5) & 1 != 0;
        let s = (opcode >> 6) & 1 != 0;
        if load {
            let val = if s && h {
                let v = self.read16(addr & !1) as i16 as i32 as u32;
                v
            } else if s {
                let v = self.read8(addr) as i8 as i32 as u32;
                v
            } else {
                self.read16(addr & !1) as u32
            };
            self.regs[rd] = val;
        } else {
            self.write16(addr & !1, self.regs[rd] as u16);
        }
        if !pre || ((opcode >> 21) & 1 != 0) {
            if !pre {
                addr = self.regs[rn];
                addr = if up { addr.wrapping_add(offset) } else { addr.wrapping_sub(offset) };
            }
            self.regs[rn] = addr;
        }
        1
    }

    fn arm_block_transfer(&mut self, opcode: u32, pc: u32) -> u32 {
        let pre = (opcode >> 24) & 1 != 0;
        let up = (opcode >> 23) & 1 != 0;
        let s = (opcode >> 22) & 1 != 0;
        let w = (opcode >> 21) & 1 != 0;
        let load = (opcode >> 20) & 1 != 0;
        let rn = ((opcode >> 16) & 0xF) as usize;
        let reglist = opcode & 0xFFFF;
        let addr = if rn == 15 { pc.wrapping_add(8) } else { self.regs[rn] };
        let count = reglist.count_ones() as u32;
        if count == 0 { return 1; }
        let mut cur = if up {
            if pre { addr.wrapping_add(4) } else { addr }
        } else {
            if pre { addr.wrapping_sub(4) } else { addr }
        };
        let step = |a: u32| if up { a.wrapping_add(4) } else { a.wrapping_sub(4) };
        // For descending modes the first register in the list is stored at the highest address.
        let regs_iter: Box<dyn Iterator<Item = usize>> = if up {
            Box::new(0..16)
        } else {
            Box::new((0..16).rev())
        };
        for r in regs_iter {
            if reglist & (1 << r) != 0 {
                if load {
                    self.regs[r] = self.read32(cur);
                } else {
                    self.write32(cur, self.regs[r]);
                }
                cur = step(cur);
            }
        }
        if w && rn != 15 {
            self.regs[rn] = if up { addr.wrapping_add(count * 4) } else { addr.wrapping_sub(count * 4) };
        }
        if load && (reglist & (1 << 15)) != 0 {
            if s {
                let new_cpsr = match self.mode() {
                    MODE_FIQ => self.spsr_fiq,
                    MODE_IRQ => self.spsr_irq,
                    MODE_SVC => self.spsr_svc,
                    MODE_ABT => self.spsr_abt,
                    MODE_UND => self.spsr_und,
                    _ => self.cpsr,
                };
                self.cpsr = new_cpsr;
                self.thumb = (self.cpsr & FLAG_T) != 0;
            }
            self.regs[15] &= !1;
        }
        1
    }

    fn arm_branch(&mut self, opcode: u32, pc: u32) -> u32 {
        let cond = (opcode >> 28) & 0xF;
        if !self.condition(cond) {
            return 1;
        }
        let link = (opcode >> 24) & 1 != 0;
        let offset = ((opcode & 0xFFFFFF) as u32).wrapping_shl(8) as i32 >> 8; // sign extend 24-bit
        let target = pc.wrapping_add(8).wrapping_add((offset as u32).wrapping_shl(2));
        if link {
            self.regs[14] = pc.wrapping_add(4);
        }
        self.regs[15] = target;
        1
    }

    fn arm_swi_or_bkpt(&mut self, opcode: u32, pc: u32) -> u32 {
        let swi_num = opcode & 0xFFFFFF;
        if swi_num == 0x04 || swi_num == 0x05 {
            // IntrWait / VBlankIntrWait: clear requested flags on wake.
            if (self.ie & self.if_ & 0x3FFF) != 0 {
                self.if_ &= !((self.ie & 0x3FFF) | 1);
                write_u16_le(&mut self.io, 0x202, self.if_);
            }
            self.halted = true;
            self.regs[15] = pc.wrapping_add(4);
            return 1;
        }
        if swi_num == 0x0B || swi_num == 0x0C {
            // CPUSet (0x0B) / CPUFastSet (0x0C): fast memory copy/fill.
            // R0 = source, R1 = dest, R2 = count (bits 0-20), bit 24 = fill mode.
            let src = self.regs[0];
            let dst = self.regs[1];
            let count = self.regs[2] & 0x1FFFFF;
            let fill = (self.regs[2] >> 24) & 1 != 0;
            // Count is rounded up to multiple of 8 words.
            let n = ((count + 7) & !7) as usize;
            if swi_num == 0x0C {
                // CPUFastSet: source/dest addresses are copied to r3/r4? Some
                // implementations leave source in r0, dest in r1; games usually
                // ignore register values after SWI. We update dest pointer.
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..n {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..n {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            } else {
                // CPUSet: copies/fills count words one by one.
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..(count as usize) {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..(count as usize) {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            }
            self.regs[15] = pc.wrapping_add(4);
            return 1 + (n as u32) / 8; // rough cycle cost
        }
        // SWI enters Supervisor mode, saves PC in R14_svc, CPSR in SPSR_svc, PC=0x08
        let old_cpsr = self.cpsr;
        self.set_mode(MODE_SVC);
        self.set_flag(FLAG_I, true);
        self.set_flag(FLAG_T, false);
        self.thumb = false;
        self.spsr_svc = old_cpsr;
        // ARM SWI: return to instruction after SWI (PC+4). Thumb SWI: return to A+2,
        // but R14_svc must be odd (A+3) so the BIOS can read the SWI number at LR-2.
        self.regs[14] = pc.wrapping_add(4);
        self.regs[15] = 0x08;
        1
    }

    // Separate Thumb SWI path so it can pass an odd LR for SWI number decoding.
    fn thumb_swi_exception(&mut self, pc: u32) -> u32 {
        // Read the SWI number from the Thumb instruction at LR-2 (the SWI opcode).
        let swi_addr = pc; // the SWI opcode address
        let swi_num = (self.read16(swi_addr) & 0xFF) as u32;
        if swi_num == 0x04 || swi_num == 0x05 {
            if (self.ie & self.if_ & 0x3FFF) != 0 {
                self.if_ &= !((self.ie & 0x3FFF) | 1);
                write_u16_le(&mut self.io, 0x202, self.if_);
            }
            self.halted = true;
            self.regs[15] = pc.wrapping_add(2);
            return 1;
        }
        if swi_num == 0x0B || swi_num == 0x0C {
            let src = self.regs[0];
            let dst = self.regs[1];
            let count = self.regs[2] & 0x1FFFFF;
            let fill = (self.regs[2] >> 24) & 1 != 0;
            let n = ((count + 7) & !7) as usize;
            if swi_num == 0x0C {
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..n {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..n {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            } else {
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..(count as usize) {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..(count as usize) {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            }
            self.regs[15] = pc.wrapping_add(2);
            return 1 + (n as u32) / 8;
        }
        let old_cpsr = self.cpsr;
        self.set_mode(MODE_SVC);
        self.set_flag(FLAG_I, true);
        self.set_flag(FLAG_T, false);
        self.thumb = false;
        self.spsr_svc = old_cpsr;
        // Thumb SWI: LR is odd (A+3) so BIOS reads SWI number at LR-2 and returns to A+2.
        self.regs[14] = pc.wrapping_add(3);
        self.regs[15] = 0x08;
        1
    }

    // --- Thumb ---
    fn thumb_move_shifted(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rs = ((op >> 3) & 0x7) as usize;
        let offset = ((op >> 6) & 0x1F) as u32;
        let op_type = (op >> 11) & 0x3;
        let val = self.regs[rs];
        let (result, carry) = match op_type {
            0b00 => self.shift(val, 0b00, offset, self.flag(FLAG_C)), // LSL
            0b01 => self.shift(val, 0b10, if offset == 0 { 32 } else { offset }, self.flag(FLAG_C)), // LSR
            0b10 => self.shift(val, 0b11, if offset == 0 { 32 } else { offset }, self.flag(FLAG_C)), // ASR
            _ => (val, self.flag(FLAG_C)),
        };
        self.regs[rd] = result;
        self.set_flag(FLAG_Z, result == 0);
        self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
        self.set_flag(FLAG_C, carry);
        1
    }

    fn thumb_add_subtract(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rs = ((op >> 3) & 0x7) as usize;
        let imm = ((op >> 6) & 0x7) as u32;
        let sub = (op >> 9) & 1 != 0;
        let immediate = (op >> 10) & 1 != 0;
        let b = if immediate { imm } else { self.regs[imm as usize] };
        let a = self.regs[rs];
        let (result, c, v) = if sub { self.sub_flags(a, b) } else { self.add_flags(a, b) };
        self.regs[rd] = result;
        self.set_flag(FLAG_Z, result == 0);
        self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
        self.set_flag(FLAG_C, c);
        self.set_flag(FLAG_V, v);
        1
    }

    fn thumb_immediate(&mut self, op: u16) -> u32 {
        let rd = ((op >> 8) & 0x7) as usize;
        let imm = (op & 0xFF) as u32;
        let op_type = (op >> 11) & 0x3;
        let (result, c, v) = match op_type {
            0b10 => self.add_flags(self.regs[rd], imm), // ADD Rd,#imm
            0b11 => self.sub_flags(self.regs[rd], imm), // SUB Rd,#imm
            0b01 => self.sub_flags(self.regs[rd], imm), // CMP Rd,#imm
            0b00 => (imm, imm != 0, false), // MOV Rd,#imm (carry unaffected? set?)
            _ => (0, false, false),
        };
        self.set_flag(FLAG_Z, result == 0);
        self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
        if op_type != 0b00 {
            self.set_flag(FLAG_C, c);
            self.set_flag(FLAG_V, v);
        }
        if op_type != 0b01 { // CMP doesn't write Rd
            self.regs[rd] = result;
        }
        1
    }

    fn thumb_alu(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rs = ((op >> 3) & 0x7) as usize;
        let alu_op = (op >> 6) & 0xF;
        let a = self.regs[rd];
        let b = self.regs[rs];
        let mut result = 0u32;
        match alu_op {
            0x0 => { result = a & b; self.regs[rd] = result; }
            0x1 => { result = a ^ b; self.regs[rd] = result; }
            0x2 => { let (r, c) = self.shift(a, 0b00, b & 0xFF, self.flag(FLAG_C)); result = r; self.regs[rd] = r; self.set_flag(FLAG_C, c); }
            0x3 => { let (r, c) = self.shift(a, 0b01, b & 0xFF, self.flag(FLAG_C)); result = r; self.regs[rd] = r; self.set_flag(FLAG_C, c); }
            0x4 => { let (r, c) = self.shift(a, 0b10, b & 0xFF, self.flag(FLAG_C)); result = r; self.regs[rd] = r; self.set_flag(FLAG_C, c); }
            0x5 => { let (r,c,v) = self.add_flags(a,b); result=r; self.regs[rd]=r; self.set_flag(FLAG_C,c); self.set_flag(FLAG_V,v); }
            0x6 => { let (r,c,v) = self.sub_flags(a,b); result=r; self.regs[rd]=r; self.set_flag(FLAG_C,c); self.set_flag(FLAG_V,v); }
            0x7 => { let (r, c) = self.shift(a, 0b11, b & 0xFF, self.flag(FLAG_C)); result = r; self.regs[rd] = r; self.set_flag(FLAG_C, c); }
            0x8 => { let (r,c,v) = self.sub_flags(a,b); result=r; self.set_flag(FLAG_C,c); self.set_flag(FLAG_V,v); }
            0x9 => { result = 0u32.wrapping_sub(b); self.regs[rd]=result; }
            0xA => { let (r,c,v) = self.sub_flags(a,b); result=r; self.set_flag(FLAG_C,c); self.set_flag(FLAG_V,v); }
            0xB => { let (r,c,v) = self.add_flags(a,b); result=r; self.set_flag(FLAG_C,c); self.set_flag(FLAG_V,v); }
            0xC => { result = a | b; self.regs[rd]=result; }
            0xD => { result = a.wrapping_mul(b); self.regs[rd]=result; }
            0xE => { result = a & !b; self.regs[rd]=result; }
            0xF => { result = !b; self.regs[rd]=result; }
            _ => {}
        }
        self.set_flag(FLAG_Z, result == 0);
        self.set_flag(FLAG_N, (result >> 31) & 1 != 0);
        1
    }

    fn thumb_hi_reg_bx(&mut self, op: u16) -> u32 {
        let op_type = (op >> 8) & 0x3;
        if op_type == 0b11 {
            // BX Rm: register number is in bits 6-3.
            let rs = ((op >> 3) & 0xF) as usize;
            let target = self.regs[rs];
            self.thumb = (target & 1) != 0;
            self.set_flag(FLAG_T, self.thumb);
            self.regs[15] = target & !1;
            return 1;
        }
        let h1 = (op >> 7) & 1;
        let h2 = (op >> 6) & 1;
        let rd = ((op & 0x7) as usize) | ((h1 as usize) << 3);
        let rs = (((op >> 3) & 0x7) as usize) | ((h2 as usize) << 3);
        match op_type {
            0b00 => { self.regs[rd] = self.regs[rd].wrapping_add(self.regs[rs]); }
            0b01 => {
                let val = self.regs[rs];
                self.set_flag(FLAG_Z, val == 0);
                self.set_flag(FLAG_N, (val >> 31) & 1 != 0);
                // CMP does not write Rd
            }
            0b10 => { self.regs[rd] = self.regs[rs]; }
            _ => {}
        }
        1
    }

    fn thumb_thumb_misc(&mut self, op: u16, _pc: u32) -> u32 {
        // bits 10-8 select sub-op
        let sub = (op >> 8) & 0x7;
        match sub {
            0b000 | 0b001 => {
                // ADD SP, #imm
                let offset = ((op & 0x7F) as u32) << 2;
                let sub = (op >> 7) & 1 != 0;
                self.regs[13] = if sub { self.regs[13].wrapping_sub(offset) } else { self.regs[13].wrapping_add(offset) };
            }
            _ => {
                // not implemented: CPSR, B{cond}X, etc.
            }
        }
        1
    }

    fn thumb_pc_relative_load(&mut self, op: u16, pc: u32) -> u32 {
        let rd = ((op >> 8) & 0x7) as usize;
        let offset = ((op & 0xFF) as u32) << 2;
        // Thumb PC reads as address of current instruction + 4, aligned down to word.
        let addr = (pc.wrapping_add(4) & !3).wrapping_add(offset);
        let val = self.read32(addr);
        self.regs[rd] = val;
        1
    }

    fn thumb_load_store_reg_offset(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rb = ((op >> 3) & 0x7) as usize;
        let ro = ((op >> 6) & 0x7) as usize;
        let byte = ((op >> 10) & 1) != 0;
        let load = ((op >> 11) & 1) != 0;
        let addr = self.regs[rb].wrapping_add(self.regs[ro]);
        if load {
            self.regs[rd] = if byte { self.read8(addr) as u32 } else { self.read32(addr) };
        } else {
            if byte { self.write8(addr, self.regs[rd] as u8); } else { self.write32(addr, self.regs[rd]); }
        }
        1
    }

    fn thumb_load_store_immediate_word_byte(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rb = ((op >> 3) & 0x7) as usize;
        let offset = (((op >> 6) & 0x1F) as u32) << if ((op >> 12) & 1) != 0 { 0 } else { 2 };
        let load = ((op >> 11) & 1) != 0;
        let byte = ((op >> 12) & 1) != 0;
        let addr = self.regs[rb].wrapping_add(offset);
        if load {
            self.regs[rd] = if byte { self.read8(addr) as u32 } else { self.read32(addr) };
        } else {
            if byte { self.write8(addr, self.regs[rd] as u8); } else { self.write32(addr, self.regs[rd]); }
        }
        1
    }

    fn thumb_load_store_halfword(&mut self, op: u16) -> u32 {
        let rd = (op & 0x7) as usize;
        let rb = ((op >> 3) & 0x7) as usize;
        let offset = (((op >> 6) & 0x1F) as u32) << 1;
        let load = ((op >> 11) & 1) != 0;
        let addr = self.regs[rb].wrapping_add(offset);
        if load {
            self.regs[rd] = self.read16(addr & !1) as u32;
        } else {
            self.write16(addr & !1, self.regs[rd] as u16);
        }
        1
    }

    fn thumb_load_store_sp_relative(&mut self, op: u16) -> u32 {
        let rd = ((op >> 8) & 0x7) as usize;
        let offset = ((op & 0xFF) as u32) << 2;
        let load = ((op >> 11) & 1) != 0;
        let addr = self.regs[13].wrapping_add(offset);
        if load {
            self.regs[rd] = self.read32(addr);
        } else {
            self.write32(addr, self.regs[rd]);
        }
        1
    }

    fn thumb_load_address(&mut self, op: u16, pc: u32) -> u32 {
        let rd = ((op >> 8) & 0x7) as usize;
        let offset = ((op & 0xFF) as u32) << 2;
        let sp = ((op >> 11) & 1) != 0;
        let base = if sp { self.regs[13] } else { pc.wrapping_add(4) & !3 };
        self.regs[rd] = base.wrapping_add(offset);
        1
    }

    fn thumb_add_offset_sp(&mut self, op: u16) -> u32 {
        let offset = ((op & 0x7F) as u32) << 2;
        let sub = ((op >> 7) & 1) != 0;
        self.regs[13] = if sub { self.regs[13].wrapping_sub(offset) } else { self.regs[13].wrapping_add(offset) };
        1
    }

    fn thumb_multiple_load_store(&mut self, op: u16) -> u32 {
        let load = ((op >> 11) & 1) != 0;
        let rb = ((op >> 8) & 0x7) as usize;
        let reglist = (op & 0xFF) as u32;
        let count = reglist.count_ones();
        let mut addr = self.regs[rb];
        for r in 0..8 {
            if reglist & (1 << r) != 0 {
                if load {
                    self.regs[r] = self.read32(addr);
                } else {
                    self.write32(addr, self.regs[r]);
                }
                addr = addr.wrapping_add(4);
            }
        }
        self.regs[rb] = self.regs[rb].wrapping_add((count * 4) as u32);
        1
    }

    fn thumb_push_pop(&mut self, op: u16) -> u32 {
        let load = ((op >> 11) & 1) != 0;
        let r = ((op >> 8) & 1) != 0;
        let mut reglist = (op & 0xFF) as u32;
        if r { reglist |= if load { 0x8000 } else { 0x4000 }; } // LR for push, PC for pop
        let count = reglist.count_ones();
        if load {
            let mut addr = self.regs[13];
            for r in 0..16 {
                if reglist & (1 << r) != 0 {
                    let val = self.read32(addr);
                    if r == 15 {
                        self.thumb = (val & 1) != 0;
                        self.set_flag(FLAG_T, self.thumb);
                        self.regs[15] = val & !1;
                    } else {
                        self.regs[r] = val;
                    }
                    addr = addr.wrapping_add(4);
                }
            }
            self.regs[13] = addr;
        } else {
            let new_sp = self.regs[13].wrapping_sub(count * 4);
            let mut addr = new_sp;
            for r in 0..16 {
                if reglist & (1 << r) != 0 {
                    self.write32(addr, self.regs[r]);
                    addr = addr.wrapping_add(4);
                }
            }
            self.regs[13] = new_sp;
        }
        1
    }

    fn thumb_conditional_branch(&mut self, op: u16, pc: u32) -> u32 {
        let cond = (op >> 8) & 0xF;
        let offset = (((op as i32) << 24) >> 24) as u32;
        let target = pc.wrapping_add(4).wrapping_add(offset << 1);
        if self.condition(cond as u32) {
            self.regs[15] = target;
        }
        1
    }

    fn thumb_unconditional_branch(&mut self, op: u16, pc: u32) -> u32 {
        let offset = (((op as i32) << 21 >> 21) as u32) << 1;
        self.regs[15] = pc.wrapping_add(4).wrapping_add(offset);
        1
    }

    fn thumb_long_branch_link(&mut self, op: u16, pc: u32) -> u32 {
        let h = (op >> 11) & 1;
        let offset = (op & 0x7FF) as u32;
        if h == 0 {
            // First instruction: LR = PC+4 + (sign-extended offset << 12)
            let v = ((offset << 21) as i32 >> 21) as u32;
            self.regs[14] = pc.wrapping_add(4).wrapping_add(v << 12);
        } else {
            // Second instruction: save return address, jump
            let lr = self.regs[14];
            self.regs[14] = self.regs[15] | 1; // return to instruction after BL pair, Thumb
            self.regs[15] = lr.wrapping_add(offset << 1) & !1;
        }
        1
    }

    fn thumb_swi(&mut self, pc: u32) -> u32 {
        let swi_num = (self.read16(pc) & 0xFF) as u32;
        if swi_num == 0x04 || swi_num == 0x05 {
            // IntrWait / VBlankIntrWait: halt CPU until interrupt, then return after SWI.
            // The BIOS clears the VBlank (bit 0) and HBlank (bit 1) flags on wake so the
            // caller does not immediately re-enter the IRQ dispatcher.
            if (self.ie & self.if_ & 0x3FFF) != 0 {
                self.if_ &= !((self.ie & 0x3FFF) | 1);
                write_u16_le(&mut self.io, 0x202, self.if_);
            }
            self.halted = true;
            self.regs[15] = pc.wrapping_add(2);
            return 1;
        }
        if swi_num == 0x0B || swi_num == 0x0C {
            let src = self.regs[0];
            let dst = self.regs[1];
            let count = self.regs[2] & 0x1FFFFF;
            let fill = (self.regs[2] >> 24) & 1 != 0;
            let n = ((count + 7) & !7) as usize;
            if swi_num == 0x0C {
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..n {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..n {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            } else {
                if fill {
                    let val = self.read32(src & !3);
                    for i in 0..(count as usize) {
                        self.write32((dst + (i as u32) * 4) & !3, val);
                    }
                } else {
                    for i in 0..(count as usize) {
                        let v = self.read32((src + (i as u32) * 4) & !3);
                        self.write32((dst + (i as u32) * 4) & !3, v);
                    }
                }
            }
            self.regs[15] = pc.wrapping_add(2);
            return 1 + (n as u32) / 8;
        }
        self.thumb_swi_exception(pc);
        1
    }

    // --- flags/shifts ---
    fn shift(&self, val: u32, stype: u32, amount: u32, c_in: bool) -> (u32, bool) {
        if amount == 0 { return (val, c_in); }
        match stype {
            0b00 => { // LSL
                if amount >= 32 { return (0, amount == 32 && ((val >> 0) & 1 != 0)); }
                ((val << amount), ((val >> (32 - amount)) & 1) != 0)
            }
            0b01 => { // LSR
                if amount >= 32 { return (0, amount == 32 && ((val >> 31) & 1 != 0)); }
                ((val >> amount), ((val >> (amount - 1)) & 1) != 0)
            }
            0b10 => { // ASR
                if amount >= 32 { let msb = (val >> 31) & 1; return (((val as i32) >> 31) as u32, msb != 0); }
                (((val as i32) >> amount) as u32, ((val >> (amount - 1)) & 1) != 0)
            }
            0b11 => { // ROR
                let amount = amount & 0x1F;
                if amount == 0 { return (val, c_in); }
                let r = val.rotate_right(amount);
                (r, ((val >> (amount - 1)) & 1) != 0)
            }
            _ => (val, c_in),
        }
    }

    fn add_flags(&self, a: u32, b: u32) -> (u32, bool, bool) {
        let r = (a as u64).wrapping_add(b as u64);
        let result = r as u32;
        let c = r > 0xFFFFFFFF;
        let v = (((a ^ result) & (b ^ result)) >> 31) & 1 != 0;
        (result, c, v)
    }
    fn sub_flags(&self, a: u32, b: u32) -> (u32, bool, bool) {
        let result = a.wrapping_sub(b);
        let c = (a as u64) >= (b as u64);
        let v = (((a ^ b) & (a ^ result)) >> 31) & 1 != 0;
        (result, c, v)
    }
}
