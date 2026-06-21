use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until init function
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        // now run frames with emu_run_frame and see pc
        for f in 0..6 {
            emu_run_frame();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                f, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        }
    }
}
