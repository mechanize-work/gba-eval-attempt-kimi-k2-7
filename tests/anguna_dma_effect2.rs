use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect2() {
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
        // track DMA3 CNT_L to detect start
        let mut prev_cnt = gba.read32(0x040000B8);
        let mut started = false;
        for _ in 0..1_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            let cnt = gba.read32(0x040000B8);
            if cnt != prev_cnt {
                eprintln!("DMA3 CNT change pc={:08x} {:08x} -> {:08x} (SAD={:08x} DAD={:08x})", pc, prev_cnt, cnt, gba.read32(0x040000B0), gba.read32(0x040000B4));
                prev_cnt = cnt;
                if (cnt >> 16) & 0x8000 != 0 && !started {
                    started = true;
                    // wait until done
                    while (gba.read32(0x040000B8) >> 16) & 0x8000 != 0 {
                        gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
                    }
                    eprintln!("DMA3 complete");
                    // dump palette
                    let mut nz = 0;
                    for a in (0x05000000..0x05000200).step_by(2) {
                        if gba.read16(a) != 0 { nz += 1; if nz <= 20 { eprintln!("PAL[{:04x}]={:04x}", a, gba.read16(a)); } }
                    }
                    eprintln!("nonzero palette: {}", nz);
                    return;
                }
            }
        }
    }
}
