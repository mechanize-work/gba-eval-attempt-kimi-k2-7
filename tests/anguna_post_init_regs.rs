use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_post_init_regs() {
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
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        // run until return to 08000186
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("never returned"); }
        }
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        // step the clear loop and see what happens
        for i in 0..50 {
            let pc = gba.pc();
            eprintln!("{}: pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", i, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
            if pc == 0x08000196 { eprintln!("clear done"); break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
