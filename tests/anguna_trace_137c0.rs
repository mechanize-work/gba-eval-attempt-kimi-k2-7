use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_137c0() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x080137c0 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached"); }
        }
        eprintln!("at 080137c0 step={} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", step, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        // execute the indirect branch table and see where we land
        for i in 0..20 {
            let pc = gba.pc();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let op = gba.read16(pc);
            eprintln!("{}: pc={:08x} sp={:08x} lr={:08x} op={:04x}", i, pc, sp, lr, op);
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
