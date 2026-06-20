use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_iwram2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for _ in 0..100 { emu_run_frame(); }
        let gba = GBA.as_mut().unwrap();
        for base in [0x03000e80u32, 0x03000f00, 0x03000f20] {
            eprintln!("IWRAM {:08x}:", base);
            for a in (base..base+0x60).step_by(4) {
                eprintln!("  {:08x}: {:08x}", a, gba.read32(a));
            }
        }
    }
}
