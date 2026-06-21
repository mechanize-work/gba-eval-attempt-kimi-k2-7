use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect10() {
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
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        // Run until first VBlank after DISPCNT set (vc 159->160)
        let mut last_vc = gba.read16(0x04000006);
        loop {
            let vc = gba.read16(0x04000006);
            if vc == 160 && last_vc == 159 { break; }
            last_vc = vc;
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("first vblank after DISPCNT set: pc={:08x} pal[0]={:04x} vram[0]={:04x}",
            gba.pc(), gba.read16(0x05000000), gba.read16(0x06000000));
        // Step a bit more and check again
        for _ in 0..10000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("after 10k steps: pc={:08x} pal[0]={:04x} vram[0]={:04x} dispcnt={:04x}",
            gba.pc(), gba.read16(0x05000000), gba.read16(0x06000000), gba.read16(0x04000000));
    }
}
