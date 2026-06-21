use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect9() {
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
        eprintln!("DISPCNT set at step {} pc={:08x} vc={}", step, gba.pc(), gba.read16(0x04000006));
        // Run one full frame from DISPCNT set, tracing every DMA enable and whether palette/VRAM changed
        let mut prev_pal = [0u8; 0x400];
        let mut prev_vram = [0u8; 0x100];
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        for a in 0..prev_vram.len() { prev_vram[a] = gba.read8(0x06000000 + a as u32); }
        let mut prev_dma = [0u32; 4];
        for ch in 0..4usize { prev_dma[ch] = gba.read32((0x040000B0 + ch*12 + 8) as u32); }
        let start_fc = gba.frame_cycles();
        let mut frames = 0i32;
        loop {
            let fc = gba.frame_cycles();
            if fc < start_fc { frames += 1; if frames >= 2 { break; } }
            let pc = gba.pc();
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            for ch in 0..4usize {
                let base = (0x040000B0 + ch*12) as u32;
                let cnt = gba.read32(base+8);
                if cnt != prev_dma[ch] {
                    prev_dma[ch] = cnt;
                    if (cnt >> 16) & 0x8000 != 0 {
                        eprintln!("DMA{} enable pc={:08x} vc={} SAD={:08x} DAD={:08x} CNT={:08x}",
                            ch, pc, gba.read16(0x04000006), gba.read32(base), gba.read32(base+4), cnt);
                    }
                }
            }
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] { eprintln!("PAL[{:03x}]={:02x} at pc={:08x} vc={}", a, new, pc, gba.read16(0x04000006)); prev_pal[a]=new; }
            }
            for a in 0..prev_vram.len() {
                let new = gba.read8(0x06000000 + a as u32);
                if new != prev_vram[a] { eprintln!("VRAM[{:04x}]={:02x} at pc={:08x} vc={}", a, new, pc, gba.read16(0x04000006)); prev_vram[a]=new; }
            }
        }
    }
}
