use gba_emu::*;
use std::fs;
fn save_ppm(path: &str) {
    unsafe {
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut ppm = Vec::new();
        ppm.extend_from_slice(b"P6\n240 160\n255\n");
        for i in 0..(240*160) {
            ppm.push(fb[i*4]); ppm.push(fb[i*4+1]); ppm.push(fb[i*4+2]);
        }
        fs::write(path, &ppm).unwrap();
    }
}
#[test]
#[ignore]
fn run_xniq() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/xniq.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..=100 {
            gba.run_frame();
            let dispcnt = gba.read16(0x04000000);
            let pal0 = gba.read16(0x05000000);
            if f % 10 == 0 || dispcnt != 0 {
                eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}", f, gba.pc(), gba.is_thumb(), dispcnt, pal0);
            }
        }
        save_ppm("/tmp/xniq_ours_f100.ppm");
    }
}
