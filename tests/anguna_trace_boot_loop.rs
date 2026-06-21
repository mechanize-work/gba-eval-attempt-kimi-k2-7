use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_boot_loop() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000190 loop
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000190 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        eprintln!("at 08000190 step={} r0={:08x} r1={:08x}", step, gba.reg(0), gba.reg(1));
        // run until loop end
        let mut iter = 0u64;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if pc == 0x08000194 {
                iter += 1;
                if gba.reg(1) == 0 { eprintln!("loop ended iter={} step={}", iter, step+iter*3); break; }
            }
            if iter > 100000 { eprintln!("timeout"); break; }
        }
        eprintln!("after loop pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        // run until next BL or function call
        for i in 0..50 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            eprintln!("{}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                i, pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
