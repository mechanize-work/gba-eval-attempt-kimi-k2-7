use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main5() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        // run until init returns to 00186
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("timeout"); }
        }
        // Run 280k cycles like emu_run_frame but without audio/timers batch
        let mut cyc = 0u64;
        while cyc < 280_896 {
            let c = gba.step_cpu();
            cyc += c as u64;
            gba.ppu_advance(c);
            gba.tick_timers(c);
        }
        eprintln!("after 1 frame-like run pc={:08x} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
