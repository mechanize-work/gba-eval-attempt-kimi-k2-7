use gba_emu::*;

#[test]
#[ignore]
fn minimal_mode3_trace() {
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
        write(code_addr+20,  0xE1C020B0);
        write(code_addr+24,  0xEAFFFFFE);
        write(code_addr+28,  0x04000000);
        write(code_addr+32,  0x00000403);
        write(code_addr+36,  0x06000000);
        write(code_addr+40,  0x0000001F);
        std::ptr::copy_nonoverlapping(rom.as_ptr(), buf, rom.len());
        emu_load_rom(rom.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step from reset through ROM setup
        for i in 0..60 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let cpsr = gba.cycles();
            let dispcnt = gba.read16(0x04000000);
            let vram0 = gba.read16(0x06000000);
            let if_ = gba.read16(0x04000202);
            let ie = gba.read16(0x04000200);
            let ime = gba.read16(0x04000208);
            eprintln!("step {:3} pc={:08x} thumb={} sp={:08x} dispcnt={:04x} vram0={:04x} IF={:04x} IE={:04x} IME={:04x}", i, pc, thumb, sp, dispcnt, vram0, if_, ie, ime);
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
