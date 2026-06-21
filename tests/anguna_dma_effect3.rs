use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect3() {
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
        // Snapshot VRAM and PAL
        let mut vram_before = [0u8; 0x18000];
        let mut pal_before = [0u8; 0x400];
        for a in 0..vram_before.len() { vram_before[a] = gba.read8(0x06000000 + a as u32); }
        for a in 0..pal_before.len() { pal_before[a] = gba.read8(0x05000000 + a as u32); }
        // Step 2M cycles (about 7 frames) and check if DMA copied palette/VRAM
        for _ in 0..2_000_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        let mut pal_diffs = 0usize; let mut vram_diffs = 0usize;
        for a in 0..pal_before.len() {
            let new = gba.read8(0x05000000 + a as u32);
            if new != pal_before[a] { pal_diffs += 1; }
        }
        for a in 0..vram_before.len() {
            let new = gba.read8(0x06000000 + a as u32);
            if new != vram_before[a] { vram_diffs += 1; }
        }
        eprintln!("after 2M steps: pal_diffs={} vram_diffs={} pc={:08x} dispcnt={:04x}",
            pal_diffs, vram_diffs, gba.pc(), gba.read16(0x04000000));
    }
}
