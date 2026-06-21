use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_clear_cycles() {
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
        let mut cycles = 0u64;
        for _ in 0..1_000_000 {
            let c = gba.step_cpu();
            cycles += c as u64;
            gba.ppu_advance(c);
            gba.tick_timers(c);
            if gba.pc() == 0x08000196 { break; }
        }
        eprintln!("cycles to clear: {}", cycles);
    }
}
