use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect7() {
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
        eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x} vc={}", step, gba.pc(), gba.read16(0x04000000), gba.read16(0x04000006));
        // Step until DMA3 VBlank enable or 200k steps
        let mut found = false;
        for _ in 0..300_000 {
            let cnt = gba.read32(0x040000DC);
            let hi = (cnt >> 16) & 0xffff;
            if (hi & 0x8000) != 0 && ((hi >> 12) & 3) == 1 {
                eprintln!("DMA3 VBlank enabled SAD={:08x} DAD={:08x} CNT={:08x}",
                    gba.read32(0x040000D4), gba.read32(0x040000D8), cnt);
                found = true; break;
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        if !found { eprintln!("not found"); return; }
        // Now run until vcount 160 and print palette before/after
        let before = gba.read16(0x05000000);
        eprintln!("pal[0]={:04x} before vblank", before);
        let mut last_vc = gba.read16(0x04000006);
        for _ in 0..300_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            let vc = gba.read16(0x04000006);
            if vc == 160 && last_vc == 159 {
                eprintln!("vblank reached pal[0]={:04x}", gba.read16(0x05000000));
                return;
            }
            last_vc = vc;
        }
        eprintln!("no vblank");
    }
}
