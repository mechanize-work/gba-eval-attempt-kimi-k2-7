use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect() {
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
        eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", step, gba.pc(), gba.read16(0x04000000));
        // Trigger the first DMA3 transfer manually and check effect
        // Actually just run until first DMA completion and dump PAL/VRAM
        let mut prev_pal = [0u8; 0x400];
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        let mut transfers = 0usize;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            let cnt = gba.read32(0x040000B8);
            if (cnt >> 16) & 0x8000 != 0 {
                transfers += 1;
                if transfers == 1 {
                    eprintln!("first DMA3 start at pc={:08x} SAD={:08x} DAD={:08x} CNT={:08x}", pc, gba.read32(0x040000B0), gba.read32(0x040000B4), cnt);
                    // run until it completes (repeat flag? no, just wait until enable clears)
                    while (gba.read32(0x040000B8) >> 16) & 0x8000 != 0 {
                        gba.step_cpu();
                        gba.ppu_advance(1);
                        gba.tick_timers(1);
                    }
                    eprintln!("DMA3 done");
                    // compare palette
                    let mut nz = 0;
                    for a in 0..prev_pal.len() {
                        let new = gba.read8(0x05000000 + a as u32);
                        if new != prev_pal[a] { nz += 1; if nz <= 20 { eprintln!("PAL[{:04x}] {:02x}->{:02x}", a, prev_pal[a], new); } }
                    }
                    eprintln!("nonzero palette changes: {}", nz);
                    break;
                }
            }
            step += 1;
            if step > 1_000_000 { eprintln!("no DMA start"); break; }
        }
    }
}
