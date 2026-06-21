use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main16() {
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
        // Run with ppu_advance(1) and tick_timers(1) per step for 280896 steps
        for _ in 0..280_896 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("after 280896 steps pc={:08x} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
