use gba_emu::*;

#[test]
#[ignore]
fn minimal_mode3_red() {
    unsafe {
        emu_init();
        let buf = emu_rom_buffer();
        let mut rom = vec![0u8; 0x1000];
        rom[0..4].copy_from_slice(&0xEA00002Eu32.to_le_bytes());
        let code_addr = 0xC0usize;
        let mut write = |a: usize, v: u32| rom[a..a+4].copy_from_slice(&v.to_le_bytes());
        write(code_addr,     0xE59F0014);
        write(code_addr+4,   0xE59F1014);
        write(code_addr+8,   0xE5801000);
        write(code_addr+12,  0xE59F2010);
        write(code_addr+16,  0xE59F3010);
        write(code_addr+20,  0xE1C230B0);
        write(code_addr+24,  0xEAFFFFFE);
        write(code_addr+28,  0x04000000);
        write(code_addr+32,  0x00000403);
        write(code_addr+36,  0x06000000);
        write(code_addr+40,  0x0000001F);
        std::ptr::copy_nonoverlapping(rom.as_ptr(), buf, rom.len());
        emu_load_rom(rom.len() as i32);
        for i in 0..100 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} vcount={} dispstat={:04x}", i, gba.pc(), gba.read16(0x04000000), gba.read16(0x04000006), gba.read16(0x04000004));
        }
        let gba = GBA.as_mut().unwrap();
        eprintln!("after run_frame pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        eprintln!("dispcnt={:04x} pixel0={:04x}", gba.read16(0x04000000), gba.read16(0x06000000));
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        eprintln!("fb pixel0: {:02x} {:02x} {:02x} {:02x}", fb[0], fb[1], fb[2], fb[3]);
    }
}
