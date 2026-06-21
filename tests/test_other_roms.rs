use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn test_other_roms() {
    for rom_name in &["dev-roms/another-world.gba", "dev-roms/trogdor.gba", "dev-roms/meteorain.gba", "dev-roms/xniq.gba"] {
        unsafe {
            emu_init();
            let rom_bytes = fs::read(rom_name).unwrap();
            let buf = emu_rom_buffer();
            std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
            emu_load_rom(rom_bytes.len() as i32);
            let gba = GBA.as_mut().unwrap();
            for f in 0..100 {
                emu_run_frame();
                let dispcnt = gba.read16(0x04000000);
                if dispcnt != 0 {
                    eprintln!("{}: DISPCNT set at frame {} = {:04x} pc={:08x}", rom_name, f, dispcnt, gba.pc());
                    break;
                }
            }
        }
    }
}
