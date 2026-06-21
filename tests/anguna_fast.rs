use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_60_frames() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..60 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            let dispcnt = gba.read16(0x04000000);
            eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x}", f, gba.pc(), gba.is_thumb(), dispcnt);
            if dispcnt != 0 {
                eprintln!("  DISPCNT became non-zero at frame {}", f);
                for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                eprintln!();
                break;
            }
        }
    }
}
