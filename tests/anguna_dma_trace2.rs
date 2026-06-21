use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_trace2() {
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
        // trace all writes to DMA3 CNT_H/CNT_L (0x040000B8/BA)
        let mut prev = gba.read32(0x040000B8);
        let mut writes = 0usize;
        for _ in 0..2_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            let cnt = gba.read32(0x040000B8);
            if cnt != prev {
                writes += 1;
                if writes <= 30 {
                    eprintln!("DMA3 CNT change pc={:08x} {:08x} -> {:08x} SAD={:08x} DAD={:08x}",
                        pc, prev, cnt, gba.read32(0x040000B0), gba.read32(0x040000B4));
                }
                prev = cnt;
            }
        }
    }
}
