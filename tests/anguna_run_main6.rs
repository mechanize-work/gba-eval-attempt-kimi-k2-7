use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main6() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("timeout"); }
        }
        // Run until pc outside crt0, using step_cpu and ppu_advance(1), not batch timers
        for i in 0..1_000_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            let pc = gba.pc();
            if pc < 0x08000000 || pc > 0x08000200 {
                eprintln!("left crt0 at i={} pc={:08x}", i, pc);
                return;
            }
        }
        eprintln!("still in crt0 pc={:08x}", gba.pc());
    }
}
