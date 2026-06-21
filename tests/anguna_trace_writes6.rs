use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes6() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // run until return to 08000186 after the init function
        let mut count = 0usize;
        loop {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned at count={}", count); break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            count += 1;
            if count > 10000 { eprintln!("timeout pc={:08x}", pc); break; }
        }
        eprintln!("after init function: r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        // now run the next init loop/function
        for i in 0..100 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            eprintln!("{}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                i, pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
