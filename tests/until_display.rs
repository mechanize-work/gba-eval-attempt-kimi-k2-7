use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn until_display() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..10000 {
            emu_run_frame();
            let dispcnt = gba.read16(0x04000000);
            if dispcnt != 0 {
                eprintln!("frame {} dispcnt={:04x} pc={:08x}", f, dispcnt, gba.pc());
                break;
            }
            if f % 1000 == 0 { eprintln!("frame {} pc={:08x} r1={:08x}", f, gba.pc(), gba.reg(1)); }
        }
    }
}
