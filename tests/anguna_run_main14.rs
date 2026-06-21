use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main14() {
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
        // Run with batch ppu_advance like run_frame but tick timers each step
        let mut acc = 0u64;
        let mut last_i = 0u64;
        for i in 0..1_000_000 {
            let c = gba.step_cpu();
            gba.ppu_advance(c);
            gba.tick_timers(c);
            acc += c as u64;
            let pc = gba.pc();
            if pc < 0x08000000 || pc > 0x08000200 {
                eprintln!("left crt0 at i={} acc={} pc={:08x}", i, acc, pc);
                return;
            }
            if acc - last_i as u64 >= 50000 {
                eprintln!("acc={} pc={:08x} dispcnt={:04x}", acc, pc, gba.read16(0x04000000));
                last_i = acc;
            }
        }
        eprintln!("still in crt0 acc={}", acc);
    }
}
