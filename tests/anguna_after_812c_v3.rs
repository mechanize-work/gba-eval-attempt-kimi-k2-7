use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_after_812c_v3() {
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
        // step, logging all memory writes in range 02000000-03008000 and 04000000-04000300
        let mut count = 0usize;
        let mut prev = [0u8; 0x300];
        loop {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned at count={}", count); break; }
            if count > 2000 { eprintln!("timeout pc={:08x}", pc); break; }
            for a in 0..prev.len() { prev[a] = gba.read8(0x02000000 + a as u32); }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..prev.len() {
                let new = gba.read8(0x02000000 + a as u32);
                if new != prev[a] {
                    eprintln!("  MEM[{:08x}] {:02x} -> {:02x} after pc={:08x}", 0x02000000 + a as u32, prev[a], new, pc);
                }
            }
            count += 1;
        }
    }
}
