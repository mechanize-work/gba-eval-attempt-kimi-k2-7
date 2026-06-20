use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_loop_code() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        eprintln!("iwram loop code:");
        for a in (0x03001170..0x030011a0).step_by(4) {
            eprintln!("  {:08x}: {:08x}", a, gba.read32(a));
        }
    }
}
