use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main19() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        // Use emu_run_frame for 20 frames, check if we leave crt0
        for f in 0..20 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            let pc = gba.pc();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                f, pc, gba.read16(0x04000000), gba.read16(0x05000000));
            if pc < 0x08000000 || pc > 0x08000200 { break; }
        }
    }
}
