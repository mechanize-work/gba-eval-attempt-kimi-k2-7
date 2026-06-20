use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn compare_xniq_60() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/xniq.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..60 {
            emu_run_frame();
            let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
            let ref_path = format!("/tmp/oracle_xniq/frame_{:05}.ppm", f);
            let ref_data = fs::read(&ref_path).unwrap();
            let ref_pixels = &ref_data[15..];
            let mut mismatch = None;
            for i in 0..(240*160) {
                if fb[i*4] != ref_pixels[i*3] || fb[i*4+1] != ref_pixels[i*3+1] || fb[i*4+2] != ref_pixels[i*3+2] {
                    mismatch = Some(i);
                    break;
                }
            }
            if let Some(idx) = mismatch {
                let x = idx % 240; let y = idx / 240;
                let gba = GBA.as_mut().unwrap();
                eprintln!("first mismatch xniq frame {} pixel ({},{}): mine={:02x?} ref={:02x?} pc={:08x} dispcnt={:04x} pal0={:04x}",
                    f, x, y, &fb[idx*4..idx*4+4], &ref_pixels[idx*3..idx*3+3], gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
                return;
            }
        }
        eprintln!("xniq frames 0-59 match oracle");
    }
}
