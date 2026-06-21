use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect5() {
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
        // Run one frame from DISPCNT set, check if VBlank DMA fires
        let mut prev_pal = [0u8; 0x400];
        let mut prev_vram = [0u8; 0x20];
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        for a in 0..prev_vram.len() { prev_vram[a] = gba.read8(0x06000000 + a as u32); }
        let start_fc = gba.frame_cycles();
        let mut frames = 0i32;
        loop {
            let fc = gba.frame_cycles();
            if fc < start_fc { frames += 1; }
            if frames >= 2 { break; }
            let pc = gba.pc();
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            // check for PAL/VRAM changes
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] { eprintln!("PAL[{:03x}] changed to {:02x} at pc={:08x}", a, new, pc); prev_pal[a]=new; }
            }
            for a in 0..prev_vram.len() {
                let new = gba.read8(0x06000000 + a as u32);
                if new != prev_vram[a] { eprintln!("VRAM[{:04x}] changed to {:02x} at pc={:08x}", a, new, pc); prev_vram[a]=new; }
            }
        }
    }
}
