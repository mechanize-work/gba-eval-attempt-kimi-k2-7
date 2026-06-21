use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main11() {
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
        // Run many frames replicating run_frame, print when pc leaves crt0
        for f in 0..10 {
            let mut acc = 0u64;
            let mut tacc = 0u32;
            while acc < 280_896 {
                let c = gba.step_cpu();
                acc += c as u64;
                gba.ppu_advance(c);
                tacc += c;
                if tacc >= 64 { gba.tick_timers(tacc); tacc = 0; }
            }
            if tacc > 0 { gba.tick_timers(tacc); }
            let pc = gba.pc();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                f, pc, gba.read16(0x04000000), gba.read16(0x05000000));
            if pc < 0x08000000 || pc > 0x08000200 { break; }
        }
    }
}
