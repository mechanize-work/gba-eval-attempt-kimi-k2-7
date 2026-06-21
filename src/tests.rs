#[cfg(test)]
mod tests {
    use crate::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    static TEST_LOCK: AtomicBool = AtomicBool::new(false);
    pub struct TestGuard;
    impl Drop for TestGuard {
        fn drop(&mut self) { TEST_LOCK.store(false, Ordering::SeqCst); }
    }
    pub fn test_lock() -> TestGuard {
        while TEST_LOCK.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {}
        TestGuard
    }

    #[test]
    fn test_thumb_lsl_correct() {
        unsafe {
            let _guard = test_lock();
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
            let _guard = test_lock();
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
                gba.step_cpu();
                if gba.pc() == 0x08000000 { break; }
            }
            assert_eq!(gba.reg(0), 0x42);
            assert_eq!(gba.reg(1), 0x04);
        }
    }

    #[test]
    fn test_thumb_bl_bx() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(256,0);
            // main at 0x10: movs r0,#5; push {lr}; bl func; pop {pc}
            // func at 0x1c: adds r0,#7; bx lr
            let code: &[u8] = &[
                0x05,0x20, // movs r0,#5
                0x00,0xb5, // push {lr}
                0x00,0xf0,0x01,0xf8, // bl func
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
                gba.step_cpu();
                if gba.pc() == 0x08000100 { break; }
            }
            assert_eq!(gba.pc(), 0x08000100);
            assert_eq!(gba.reg(0), 12);
        }
    }

    #[test]
    fn test_thumb_subs_loop() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // movs r1,#8; loop: subs r1,#4; bne loop; bx lr
            let code: &[u8] = &[
                0x08,0x21, // movs r1, #8
                0x04,0x39, // loop: subs r1, #4
                0xfd,0xd1, // bne loop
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
            for _ in 0..30 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.reg(1), 0);
        }
    }

    #[test]
    fn test_fifo_push_pop() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.fifo_push(0, 10);
            gba.fifo_push(0, 20);
            gba.fifo_push(1, -5);
            assert_eq!(gba.fifo_pop(0), 10);
            assert_eq!(gba.fifo_pop(0), 20);
            assert_eq!(gba.fifo_pop(1), -5);
            // wrap-around fill
            for i in 0..35 {
                gba.fifo_push(0, i as i8);
            }
            assert_eq!(gba.fifo_pop(0), 3);
        }
    }

    #[test]
    fn test_thumb_push_pop() {
        unsafe {
            let _guard = test_lock();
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
            for _ in 0..20 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.pc(), 0x08000050);
            assert_eq!(gba.reg(0), 1);
            assert_eq!(gba.reg(1), 2);
        }
    }

    #[test]
    fn test_thumb_ldm_stm() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            let code: &[u8] = &[
                0x05,0x20, // movs r0,#5
                0x0a,0x21, // movs r1,#10
                0x01,0x4a, // ldr r2, =base
                0x03,0xc2, // STMIA r2!, {r0,r1}
                0x70,0x47, // bx lr
                0x00,0x00, // nop (align literal pool)
                0x00,0x00,0x00,0x03, // base = 0x03000000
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
            assert_eq!(gba.reg(2), 0x03000008);
            // memory at 0x03000000 should contain 5 and 10
            assert_eq!(gba.read32(0x03000000), 5);
            assert_eq!(gba.read32(0x03000004), 10);
        }
    }

    #[test]
    fn test_thumb_mul() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // movs r0,#7; movs r1,#6; muls r0,r1; bx lr
            let code: &[u8] = &[
                0x07,0x20, // movs r0,#7
                0x06,0x21, // movs r1,#6
                0x48,0x43, // muls r0,r0,r1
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
            assert_eq!(gba.reg(0), 42);
        }
    }

    #[test]
    fn test_arm_mul() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // mov r0,#7; mov r1,#6; mul r2,r0,r1; mov pc,lr
            let code: &[u8] = &[
                0x07,0x00,0xa0,0xe3, // mov r0, #7
                0x06,0x10,0xa0,0xe3, // mov r1, #6
                0x90,0x01,0x02,0xe0, // mul r2, r0, r1
                0x0e,0xf0,0xa0,0xe1, // mov pc, lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[14] = 0x08000050;
            gba.set_pc(0x08000010);
            for _ in 0..20 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.reg(2), 42);
        }
    }

    #[test]
    fn test_arm_iwram_clear_loop() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            let code: &[u8] = &[
                0x00,0x20,0xa0,0xe3, // mov r2,#0
                0x02,0x30,0xa0,0xe1, // mov r3,r2
                // loop
                0x01,0x20,0x82,0xe2, // add r2,r2,#1
                0x20,0x00,0x52,0xe3, // cmp r2,#0x20
                0x10,0x30,0x80,0xe5, // str r3,[r0,#0x10]
                0x14,0x30,0x80,0xe5, // str r3,[r0,#0x14]
                0x18,0x30,0x80,0xe5, // str r3,[r0,#0x18]
                0x24,0x00,0x80,0xe2, // add r0,r0,#0x24
                0xf7,0xff,0xff,0x1a, // bne loop
                0x0e,0xf0,0xa0,0xe1, // mov pc, lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[14] = 0x08000050;
            gba.set_pc(0x08000010);
            for i in 0..5000 {
                gba.step_cpu();
                if gba.pc() == 0x08000050 {
                    eprintln!("returned after {} steps", i);
                    break;
                }
            }
            assert_eq!(gba.pc(), 0x08000050);
            assert_eq!(gba.reg(2), 0x20);
        }
    }

    fn test_arm_cmp_bne_loop() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // mov r2,#0; mov r1,#1; loop: add r2,r2,r1; cmp r2,#5; bne loop; mov pc,lr
            let code: &[u8] = &[
                0x00,0x20,0xa0,0xe3, // mov r2, #0
                0x01,0x10,0xa0,0xe3, // mov r1, #1
                0x01,0x20,0x82,0xe0, // loop: add r2, r2, r1
                0x05,0x00,0x52,0xe3, // cmp r2, #5
                0xfc,0xff,0xff,0x1a, // bne loop
                0x0e,0xf0,0xa0,0xe1, // mov pc, lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[14] = 0x08000050;
            gba.set_pc(0x08000010);
            for _ in 0..50 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.reg(2), 5);
        }
    }

    #[test]
    fn test_arm_mla() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // mov r0,#7; mov r1,#6; mov r3,#5; mla r2,r0,r1,r3; mov pc,lr
            let code: &[u8] = &[
                0x07,0x00,0xa0,0xe3, // mov r0, #7
                0x06,0x10,0xa0,0xe3, // mov r1, #6
                0x05,0x30,0xa0,0xe3, // mov r3, #5
                0x90,0x31,0x22,0xe0, // mla r2, r0, r1, r3
                0x0e,0xf0,0xa0,0xe1, // mov pc, lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[14] = 0x08000050;
            gba.set_pc(0x08000010);
            for _ in 0..20 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.reg(2), 47);
        }
    }

    #[test]
    fn test_arm_umull() {
        unsafe {
            let _guard = test_lock();
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(128,0);
            // mov r0,#1; lsl r0,#16; mov r1,#1; lsl r1,#16; umulls r2,r3,r0,r1; mov pc,lr
            let code: &[u8] = &[
                0x01,0x00,0xa0,0xe3, // mov r0, #1
                0x00,0x08,0xa0,0xe1, // mov r0, r0, lsl #16
                0x01,0x10,0xa0,0xe3, // mov r1, #1
                0x01,0x18,0xa0,0xe1, // mov r1, r1, lsl #16
                0x90,0x21,0x83,0xe0, // umull r2, r3, r0, r1
                0x0e,0xf0,0xa0,0xe1, // mov pc, lr
            ];
            rom[0x10..0x10+code.len()].copy_from_slice(code);
            ROM_LEN = 128;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.set_mode(MODE_SYS);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[14] = 0x08000050;
            gba.set_pc(0x08000010);
            for _ in 0..20 { gba.step_cpu(); if gba.pc() == 0x08000050 { break; } }
            assert_eq!(gba.reg(2), 0);
            assert_eq!(gba.reg(3), 1);
        }
    }

    #[test]
    fn test_reset_pc_bios_swi() {
        unsafe {
            let _guard = test_lock();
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

    #[test]
    #[ignore]
    fn test_dma3_immediate_copy() {
        use crate::{GBA, ROM_BUF, ROM_MAX, ROM_LEN, emu_init};
        use crate::tests::tests::test_lock;
        unsafe {
            let _guard = test_lock();
            emu_init();
            let gba = GBA.as_mut().unwrap();
            gba.reset();
            ROM_BUF.resize(ROM_MAX, 0);
            ROM_LEN = ROM_MAX;
            // Prepare source data in ROM
            let off = 0x1234;
            for (i, b) in [0x10,0x21,0x18,0xff].iter().enumerate() {
                ROM_BUF[off+i] = *b;
            }
            // Set DMA3 regs: SAD=0x08001234, DAD=0x05000000, CNT=0x84000001 (32-bit, immediate, 1 word)
            gba.write16(0x040000D4, (0x08001234 & 0xffff) as u16);
            gba.write16(0x040000D6, (0x08001234 >> 16) as u16);
            gba.write16(0x040000D8, 0);
            gba.write16(0x040000DA, 0x0500);
            gba.write16(0x040000DC, 1);
            gba.write16(0x040000DE, 0x8400);
            gba.run_dma(0);
            let v = gba.read32(0x05000000);
            assert_eq!(v, 0xff182110, "DMA copy mismatch got {:08x}", v);
        }
    }
