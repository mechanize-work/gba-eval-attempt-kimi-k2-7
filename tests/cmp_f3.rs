use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_f3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..=3 {
            emu_run_frame();
        }
        let gba = GBA.as_mut().unwrap();
        eprintln!("frame 3 pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}", gba.pc(), gba.is_thumb(), gba.read16(0x04000000), gba.read16(0x05000000));
        // dump FB and some IWRAM/VRAM/PAL
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        eprintln!("fb[0]={:02x}{:02x}{:02x}{:02x}", fb[0], fb[1], fb[2], fb[3]);
        eprintln!("fb[(196,29)] = {:02x}{:02x}{:02x}{:02x}", fb[(29*240+196)*4], fb[(29*240+196)*4+1], fb[(29*240+196)*4+2], fb[(29*240+196)*4+3]);
        eprintln!("iwram 7f00..7f10:");
        for a in (0x03007f00..0x03007f10).step_by(4) { eprintln!("  {:08x}: {:08x}", a, gba.read32(a)); }
    }
}
