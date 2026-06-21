use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes4() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // snapshot full IWRAM and EWRAM at boot
        let mut prev_ewram = vec![0u8; 0x40000];
        let mut prev_iwram = vec![0u8; 0x8000];
        let mut prev_io = [0u8; 0x100];
        for a in 0..prev_ewram.len() { prev_ewram[a] = gba.read8(0x02000000 + a as u32); }
        for a in 0..prev_iwram.len() { prev_iwram[a] = gba.read8(0x03000000 + a as u32); }
        for a in 0..prev_io.len() { prev_io[a] = gba.read8(0x04000000 + a as u32); }
        let mut step = 0u64;
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        let target = 0x08000186;
        loop {
            let pc = gba.pc();
            if pc == target { eprintln!("reached target step={}", step); break; }
            if pc == last_pc { stuck += 1; if stuck > 100000 { eprintln!("stuck at pc={:08x}", pc); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            // check writes to IO
            for a in 0..prev_io.len() {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    eprintln!("IO[{:02x}] {:02x} -> {:02x} at step {} pc={:08x}", a, prev_io[a], new, step, pc);
                    prev_io[a] = new;
                }
            }
            step += 1;
            if step > 2_000_000 { eprintln!("timeout"); break; }
        }
    }
}
