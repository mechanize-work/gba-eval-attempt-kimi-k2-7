use gba_emu::*;
use std::fs;

fn dump_ppm(path: &str) {
    unsafe {
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut ppm = Vec::with_capacity(15 + 240*160*3);
        ppm.extend_from_slice(b"P6\n240 160\n255\n");
        for i in 0..(240*160) {
            ppm.push(fb[i*4]); ppm.push(fb[i*4+1]); ppm.push(fb[i*4+2]);
        }
        fs::write(path, &ppm).unwrap();
    }
}

#[test]
#[ignore]
fn dump_aw_frames() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/another-world.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..=3 {
            emu_run_frame();
            dump_ppm(&format!("/tmp/aw_our_f{}.ppm", f));
            let gba = GBA.as_mut().unwrap();
            eprintln!("frame {}: pc={:08x} dispcnt={:04x} pal0={:04x}", f, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        }
    }
}
