use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_our_anguna_frame0() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        emu_run_frame();
        let fb_ptr = emu_framebuffer();
        let fb = std::slice::from_raw_parts(fb_ptr as *const u8, 240 * 160 * 4);
        let mut ppm = Vec::with_capacity(15 + 240 * 160 * 3);
        ppm.extend_from_slice(b"P6\n240 160\n255\n");
        for i in 0..(240 * 160) {
            ppm.push(fb[i * 4]);
            ppm.push(fb[i * 4 + 1]);
            ppm.push(fb[i * 4 + 2]);
        }
        fs::write("/tmp/our_anguna_f0.ppm", &ppm).unwrap();
        let gba = GBA.as_mut().unwrap();
        eprintln!("after frame 0: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.is_thumb(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
