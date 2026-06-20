use gba_emu::*;
use std::fs;
fn save_ppm(path: &str) {
    unsafe {
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut ppm = Vec::new();
        ppm.extend_from_slice(b"P6\n240 160\n255\n");
        for i in 0..(240*160) {
            ppm.push(fb[i*4]);
            ppm.push(fb[i*4+1]);
            ppm.push(fb[i*4+2]);
        }
        fs::write(path, &ppm).unwrap();
    }
}
#[test]
#[ignore]
fn dump_ours() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..6 {
            emu_run_frame();
            save_ppm(&format!("/tmp/anguna_ours_f{}.ppm", f));
        }
    }
}
