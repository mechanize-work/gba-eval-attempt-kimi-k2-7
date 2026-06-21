use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main12() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // Run until init returns
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("timeout"); }
        }
        // Run with ppu_advance(1) and tick_timers(1) per step (no batch) for 1M steps
        for i in 0..1_000_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if i % 50000 == 0 { eprintln!("i={} pc={:08x} dispcnt={:04x}", i, gba.pc(), gba.read16(0x04000000)); }
        }
    }
}
