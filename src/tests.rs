#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_thumb_lsl_correct() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(64,0);
            rom[8..12].copy_from_slice(&[0x01,0x00,0x8f,0xe2]);
            rom[12..16].copy_from_slice(&[0x10,0xff,0x2f,0xe1]);
            rom[0x10..0x12].copy_from_slice(&[0x00,0x48]); // LDR R0,[PC,#0]
            rom[0x12..0x14].copy_from_slice(&[0x40,0x01]); // LSLS R0,R0,#5
            rom[0x14..0x18].copy_from_slice(&[0x09,0x01,0x00,0x00]); // 0x109
            ROM_LEN = 64;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.regs[15] = 0x08000008;
            gba.step_cpu();
            gba.step_cpu();
            gba.step_cpu();
            assert_eq!(gba.regs[0], 0x109);
            gba.step_cpu();
            assert_eq!(gba.regs[0], 0x2120);
        }
    }

    #[test]
    fn test_thumb_bic_and_conditional() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // Thumb code at 0x08000010: movs r1,#0x2c; movs r2,#0x28; bics r1,r2; cmp r1,#4; beq ok; movs r0,#0xff; b end; ok: movs r0,#0x42; end: bx lr
            let code: &[u8] = &[
                0x2c,0x21, // movs r1,#0x2c
                0x28,0x22, // movs r2,#0x28
                0x91,0x43, // bics r1,r2
                0x04,0x29, // cmp r1,#4
                0x01,0xd0, // beq .ok
                0xff,0x20, // movs r0,#0xff
                0x00,0xe0, // b .end
                0x42,0x20, // .ok: movs r0,#0x42
                0x70,0x47, // bx lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_flag(FLAG_T, true);
            gba.thumb = true;
            gba.regs[14] = 0x08000000; // lr return address
            gba.set_pc(0x08000010);
            // step until bx lr or too many
            for _ in 0..20 {
                let pc = gba.pc();
                gba.step_cpu();
                eprintln!("pc={:08x} r0={:08x} r1={:08x} cpsr={:08x}", pc, gba.reg(0), gba.reg(1), gba.cpsr);
                if gba.pc() == 0x08000000 { break; }
            }
            assert_eq!(gba.reg(0), 0x42);
            assert_eq!(gba.reg(1), 0x04);
        }
    }

    #[test]
    fn test_thumb_bl_bx() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(256,0);
            // main at 0x10: movs r0,#5; push {lr}; bl func; pop {pc}
            // func at 0x1c: adds r0,#7; bx lr
            let code: &[u8] = &[
                0x05,0x20, // movs r0,#5
                0x00,0xb5, // push {lr}
                0x00,0xf0,0x02,0xf8, // bl func
                0x00,0xbd, // pop {pc}
                // func
                0x07,0x30, // adds r0,#7
                0x70,0x47, // bx lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 256;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, true);
            gba.thumb = true;
            gba.regs[14] = 0x08000100 | 1; // dummy return
            gba.set_pc(0x08000010);
            for _ in 0..30 {
                let pc = gba.pc();
                gba.step_cpu();
                eprintln!("pc={:08x} -> {:08x} r0={} lr={}", pc, gba.pc(), gba.reg(0), gba.reg(14));
                if gba.pc() == 0x08000100 { break; }
            }
            assert_eq!(gba.pc(), 0x08000100);
            assert_eq!(gba.reg(0), 12);
        }
    }

    #[test]
    fn test_thumb_push_pop() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            let code: &[u8] = &[
                0x01,0x20, // movs r0,#1
                0x02,0x21, // movs r1,#2
                0x00,0xb5, // push {lr}
                0x01,0xb4, // push {r0}
                0x01,0xbc, // pop {r0}
                0x00,0xbd, // pop {pc}
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.thumb = true;
            gba.set_flag(FLAG_T, true);
            gba.regs[14] = 0x08000050 | 1; // Thumb return address
            gba.set_pc(0x08000010);
            for _ in 0..20 {
                let pc = gba.pc();
                let sp = gba.reg(13);
                eprintln!("pc={:08x} sp={:08x} r0={} r1={} lr={}", pc, sp, gba.reg(0), gba.reg(1), gba.reg(14));
                gba.step_cpu();
                if gba.pc() == 0x08000050 { break; }
            }
            assert_eq!(gba.pc(), 0x08000050);
            assert_eq!(gba.reg(0), 1);
            assert_eq!(gba.reg(1), 2);
        }
    }

    #[test]
    fn test_thumb_ldm_stm() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            let code: &[u8] = &[
                0x05,0x20, // movs r0,#5
                0x0a,0x21, // movs r1,#10
                0x00,0x22, // movs r2,#0
                0xc0,0x00, // stm r0!, {r0,r1}? Wait list bits: r0=1,r1=2 -> list=3 -> 0xc003
                // Actually STMIA r2!, {r0,r1}: rb=r2, list=0x03 -> opcode = 0b1100 010 000000011 = 0xc203
                0x03,0xc2,
                0xd2,0x00, // beq end (never)
                0x70,0x47, // bx lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.thumb = true;
            gba.set_flag(FLAG_T, true);
            gba.regs[14] = 0x08000050 | 1;
            gba.set_pc(0x08000010);
            for _ in 0..20 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            // r2 should be original r2 + 8 = 8
            assert_eq!(gba.reg(2), 8);
            // memory at 0 should contain 5 and 10
            assert_eq!(gba.read32(0), 5);
            assert_eq!(gba.read32(4), 10);
        }
    }

    #[test]
    fn test_reset_pc_bios_swi() {
        unsafe {
            emu_init();
            let gba = GBA.as_mut().unwrap();
            gba.bios.fill(0);
            // SWI 0x00 at address 0 -> enters SVC, PC=0x08
            gba.bios[0..4].copy_from_slice(&[0x00,0x00,0x00,0xef]); // SWI 0
            gba.regs[15] = 0;
            gba.cpsr = 0;
            gba.set_mode(MODE_SVC);
            gba.set_flag(FLAG_I, true);
            gba.set_flag(FLAG_F, true);
            gba.step_cpu();
            assert_eq!(gba.mode(), MODE_SVC);
            assert_eq!(gba.regs[15], 0x08);
            assert!(gba.flag(FLAG_I));
        }
    }
}
