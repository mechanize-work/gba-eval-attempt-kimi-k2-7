use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_runframe3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // track r1 values at frame boundaries and loop iterations per frame
        for f in 0..100 {
            emu_run_frame();
            eprintln!("frame {} pc={:08x} r1={:08x}", f, gba.pc(), gba.reg(1));
        }
    }
}
