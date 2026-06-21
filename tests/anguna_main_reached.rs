use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_main_reached() {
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
        loop {
            if gba.pc() == 0x08000196 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 15_000_000 { panic!("never cleared"); }
        }
        // Now run until PC is outside crt0 (not 08000000-08000200) or stuck
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        for i in 0..1_000_000 {
            let pc = gba.pc();
            if pc < 0x08000000 || pc > 0x08000200 {
                eprintln!("left crt0 at i={} pc={:08x} r0={:08x} r1={:08x}", i, pc, gba.reg(0), gba.reg(1));
                for j in 0..30 {
                    eprintln!("  {}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                        j, gba.pc(), gba.read16(gba.pc()), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                    gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
                }
                return;
            }
            if pc == last_pc { stuck += 1; if stuck > 1000 { eprintln!("stuck at pc={:08x} i={}", pc, i); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("final pc={:08x}", gba.pc());
    }
}
