
use gba_emu::*;
use std::fs;
#[test]
#[ignore]
fn run_short() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..=500 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            let dispcnt = gba.read16(0x04000000);
            let pal0 = gba.read16(0x05000000);
            let pc = gba.pc();
            if f % 20 == 0 || dispcnt != 0 || pc != 0x03000f28 {
                eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}", f, pc, gba.is_thumb(), dispcnt, pal0);
            }
        }
    }
}
