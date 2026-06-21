use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_init_progress() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 0800812c (init function)
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached 0800812c"); }
        }
        eprintln!("at 0800812c step={}", step);
        // run 5000 steps and see where we end up
        for i in 0..5000 {
            let pc = gba.pc();
            if i < 50 || (pc >= 0x08013000 && pc < 0x08014000) || (pc >= 0x08008000 && pc < 0x08009000) {
                eprintln!("{}: pc={:08x} sp={:08x} lr={:08x}", i, pc, gba.reg(13), gba.reg(14));
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
