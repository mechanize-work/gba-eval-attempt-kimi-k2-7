use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect4() {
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
        eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", step, gba.pc(), gba.read16(0x04000000));
        // Step until first VBlank after DISPCNT set and dump palette/VRAM first bytes
        let mut last_vcount = gba.read16(0x04000006);
        loop {
            let vc = gba.read16(0x04000006);
            if vc == 160 && last_vcount == 159 { break; }
            last_vcount = vc;
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("first vblank reached pc={:08x} pal[0..8]={:02x?} vram[0..8]={:02x?}",
            gba.pc(),
            (0..8).map(|a| gba.read8(0x05000000 + a)).collect::<Vec<_>>(),
            (0..8).map(|a| gba.read8(0x06000000 + a)).collect::<Vec<_>>());
    }
}
