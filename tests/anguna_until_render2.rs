use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_until_render2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        // run 2M more steps
        for _ in 0..2_000_000 {
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
        eprintln!("after 2M pc={:08x} dispcnt={:04x} pal0={:04x}", gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        // Check for any non-zero palette
        let mut nz = 0;
        for a in (0x05000000..0x05000400).step_by(2) {
            if gba.read16(a) != 0 { nz += 1; if nz <= 20 { eprintln!("PAL[{:04x}]={:04x}", a, gba.read16(a)); } }
        }
        eprintln!("nonzero palette entries: {}", nz);
        // Check for any non-zero VRAM
        let mut nzv = 0;
        for a in (0x06000000..0x06010000).step_by(4) {
            if gba.read32(a) != 0 { nzv += 1; if nzv <= 20 { eprintln!("VRAM[{:04x}]={:08x}", a, gba.read32(a)); } }
        }
        eprintln!("nonzero VRAM words: {}", nzv);
    }
}
