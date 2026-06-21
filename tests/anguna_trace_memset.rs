use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_memset() {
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
            if step > 5_000_000 { panic!("never reached"); }
        }
        eprintln!("at 0800812c step={} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", step, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        // run 10000 steps or until 0800814a
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        loop {
            let pc = gba.pc();
            if pc == 0x0800814a { eprintln!("reached 0800814a step={}", step); break; }
            if pc == last_pc { stuck += 1; if stuck > 100 { eprintln!("stuck at pc={:08x}", pc); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_100_000 { eprintln!("timeout pc={:08x}", pc); break; }
        }
        eprintln!("at pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
    }
}
