use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_runframe5() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..2000 {
            emu_run_frame();
            let dispcnt = gba.read16(0x04000000);
            if dispcnt != 0 || f % 200 == 0 {
                eprintln!("frame {} pc={:08x} r1={:08x} dispcnt={:04x}", f, gba.pc(), gba.reg(1), dispcnt);
            }
            if dispcnt != 0 { break; }
        }
    }
}
