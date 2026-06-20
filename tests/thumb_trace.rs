use gba_emu::*;

#[test]
fn trace_thumb_lsl() {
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
        gba.set_pc(0x08000008);
        gba.step_cpu();
        eprintln!("after branch pc={:08x}", gba.pc());
        gba.step_cpu();
        eprintln!("after bx pc={:08x} thumb={}", gba.pc(), gba.is_thumb());
        gba.step_cpu();
        eprintln!("after ldr r0={:08x} pc={:08x}", gba.reg(0), gba.pc());
        eprintln!("mem 0x08000014 = {:08x}", gba.read32(0x08000014));
        gba.step_cpu();
        eprintln!("after lsl r0={:08x}", gba.reg(0));
    }
}
