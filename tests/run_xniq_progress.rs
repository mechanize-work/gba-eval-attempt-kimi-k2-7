use gba_emu::*;
use std::fs;
#[test]
#[ignore]
fn run_xniq_progress() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/xniq.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut last_pc = 0u32;
        for f in 0..=1000 {
            gba.run_frame();
            let pc = gba.pc();
            let dispcnt = gba.read16(0x04000000);
            let pal0 = gba.read16(0x05000000);
            if pc != last_pc || dispcnt != 0 || f % 100 == 0 {
                eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}", f, pc, gba.is_thumb(), dispcnt, pal0);
                last_pc = pc;
            }
        }
    }
}
