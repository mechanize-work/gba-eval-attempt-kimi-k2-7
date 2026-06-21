use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_check_bg() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..4 { emu_run_frame(); }
        let dispcnt = gba.read16(0x04000000);
        eprintln!("dispcnt={:04x} mode={}", dispcnt, dispcnt & 7);
        for bg in 0..4 {
            let cnt = gba.read16(0x04000008 + bg*2);
            let hofs = gba.read16(0x04000010 + bg*2);
            let vofs = gba.read16(0x04000012 + bg*2);
            eprintln!("BG{}CNT={:04x} HOFS={:04x} VOFS={:04x}", bg, cnt, hofs, vofs);
        }
        eprintln!("PAL0={:04x}", gba.read16(0x05000000));
        eprintln!("VRAM[0]={:08x}", gba.read32(0x06000000));
        // check OBJ palette
        eprintln!("OBJ PAL0={:04x}", gba.read16(0x05000200));
    }
}
