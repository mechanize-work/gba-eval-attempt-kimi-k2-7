use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn check_if() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..50 { gba.run_frame(); }
        eprintln!("read16 IF={:04x}", gba.read16(0x04000202));
    }
}
