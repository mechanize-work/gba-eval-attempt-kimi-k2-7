use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_halt_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..10 {
            eprintln!("frame {} pc={:08x} thumb={}", f, gba.pc(), gba.is_thumb());
            emu_run_frame();
        }
    }
}
