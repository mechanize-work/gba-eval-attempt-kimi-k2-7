use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_trace3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run using emu_run_frame until frame 4
        for _ in 0..4 { emu_run_frame(); }
        eprintln!("after 4 frames pc={:08x} dispcnt={:04x}", gba.pc(), gba.read16(0x04000000));
        // now step and trace DMA3 changes
        let mut prev = gba.read32(0x040000B8);
        let mut writes = 0usize;
        for _ in 0..1_000_000 {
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
