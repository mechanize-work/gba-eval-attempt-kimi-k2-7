use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_100_frames() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..100 {
            emu_run_frame();
            if f % 10 == 0 {
                eprintln!("frame {} pc={:08x} dispcnt={:04x} DMA3CNT={:08x}", f, gba.pc(), gba.read16(0x04000000), gba.read32(0x040000B8));
            }
        }
    }
}
