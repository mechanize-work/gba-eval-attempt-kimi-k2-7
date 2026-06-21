use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_immediate_test2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800849c { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        // Snapshot DMA3 regs before setup
        let mut prev = [0u32; 4];
        for ch in 0..4usize { prev[ch] = gba.read32((0x040000B0 + ch*12 + 8) as u32); }
        // Step until DMA3 enabled, then run run_dma(0) manually after
        loop {
            let pc = gba.pc();
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            let cnt = gba.read32(0x040000DC);
            if (cnt >> 16) & 0x8000 != 0 && cnt != prev[3] {
                prev[3] = cnt;
                eprintln!("DMA3 enabled pc={:08x} CNT={:08x} pal[0..4]={:04x?}",
                    pc, cnt, (0..4).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
                // Manually trigger immediate DMA
                gba.run_dma(0);
                eprintln!("after manual run_dma(0) pal[0..8]={:04x?}",
                    (0..8).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
                break;
            }
        }
    }
}
