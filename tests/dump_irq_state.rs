use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_irq_state() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        emu_run_frame();
        let gba = GBA.as_mut().unwrap();
        eprintln!("after frame 0: pc={:08x} thumb={}", gba.pc(), gba.is_thumb());
        eprintln!("IE={:04x} IF={:04x} DISPSTAT={:04x} DISPCNT={:04x} IME={:04x}",
            gba.read16(0x04000200), gba.read16(0x04000202), gba.read16(0x04000004), gba.read16(0x04000000), gba.read16(0x04000208));
    }
}
