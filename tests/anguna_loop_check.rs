use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_loop_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000190
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000190 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // run the loop until r1 <= 0 or r0 reaches end of EWRAM
        let mut iter = 0;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if pc == 0x08000194 {
                iter += 1;
                if iter % 0x10000 == 0 { eprintln!("iter {} r0={:08x} r1={:08x}", iter, gba.reg(0), gba.reg(1)); }
                if gba.reg(1) == 0 || gba.reg(0) >= 0x02040000 { eprintln!("loop ended iter={} r0={:08x} r1={:08x}", iter, gba.reg(0), gba.reg(1)); break; }
            }
            step += 1;
            if step > 50_000_000 { eprintln!("timeout pc={:08x}", gba.pc()); break; }
        }
        eprintln!("after loop: pc={:08x} r0={:08x} r1={:08x} r2={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2));
    }
}
