
use gba_emu::*;
use std::fs;
#[test]
#[ignore]
fn scan_states() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..=60 {
            emu_run_frame();
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let dispcnt = gba.read16(0x04000000);
            let pal0 = gba.read16(0x05000000);
            eprintln!("frame {}: pc={:08x} thumb={} sp={:08x} lr={:08x} dispcnt={:04x} pal0={:04x}",
                f, pc, thumb, sp, lr, dispcnt, pal0);
        }
    }
}
