use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_handler_bytes() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..100 { gba.run_frame(); }
        eprintln!("PC={:08x} mode={}", gba.pc(), gba.mode());
        eprintln!("IWRAM handler bytes:");
        for a in (0x03000ef8..=0x03000f48).step_by(4) {
            eprintln!("{:08x}: {:08x}", a, gba.read32(a));
        }
        eprintln!("IE={:04x} IF={:04x} IME={:04x}", gba.read16(0x04000200), gba.read16(0x04000202), gba.read16(0x04000208));
    }
}
