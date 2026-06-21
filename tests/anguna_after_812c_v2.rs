use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_after_812c_v2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached"); }
        }
        // Step and detect any change to IWRAM or EWRAM or IO written by function
        let mut prev_ewram = [0u8; 64];
        let mut prev_iwram = [0u8; 64];
        let mut count = 0usize;
        loop {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned at count={}", count); break; }
            if count > 2000 { eprintln!("timeout pc={:08x}", pc); break; }
            // snapshot
            for a in 0..64 { prev_ewram[a] = gba.read8(0x02000000 + a as u32); }
            for a in 0..64 { prev_iwram[a] = gba.read8(0x03000000 + a as u32); }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..64 {
                let new = gba.read8(0x02000000 + a as u32);
                if new != prev_ewram[a] {
                    eprintln!("  EWRAM[{:04x}] {:02x} -> {:02x} after pc={:08x}", a, prev_ewram[a], new, pc);
                }
            }
            for a in 0..64 {
                let new = gba.read8(0x03000000 + a as u32);
                if new != prev_iwram[a] {
                    eprintln!("  IWRAM[{:04x}] {:02x} -> {:02x} after pc={:08x}", a, prev_iwram[a], new, pc);
                }
            }
            count += 1;
        }
    }
}
