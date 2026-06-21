use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect8() {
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
        // Step until first DMA transfer (any channel) after DISPCNT set
        let mut prev = [0u32; 4];
        for ch in 0..4usize { prev[ch] = gba.read32((0x040000B0 + ch*12 + 8) as u32); }
        for _ in 0..300_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            for ch in 0..4usize {
                let base = (0x040000B0 + ch*12) as u32;
                let cnt = gba.read32(base+8);
                if cnt != prev[ch] {
                    prev[ch] = cnt;
                    if (cnt >> 16) & 0x8000 != 0 {
                        eprintln!("DMA{} enable SAD={:08x} DAD={:08x} CNT={:08x} pc={:08x} vc={}",
                            ch, gba.read32(base), gba.read32(base+4), cnt, gba.pc(), gba.read16(0x04000006));
                    }
                }
            }
        }
    }
}
