use gba_emu::*;
use std::fs;
use std::process::Command;

fn fb_to_rgba(fb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(fb.len());
    for i in 0..(240 * 160) {
        let c = u32::from_le_bytes([fb[i * 4], fb[i * 4 + 1], fb[i * 4 + 2], fb[i * 4 + 3]]);
        out.push((c & 0xff) as u8);
        out.push(((c >> 8) & 0xff) as u8);
        out.push(((c >> 16) & 0xff) as u8);
        out.push(((c >> 24) & 0xff) as u8);
    }
    out
}

#[test]
#[ignore]
fn compare_another_world_60() {
    let rom = "dev-roms/another-world.gba";
    let ref_dir = "/tmp/oracle_aw_60";
    fs::create_dir_all(ref_dir).unwrap();
    let status = Command::new("oracle").args(&["run", rom, "60", "--dump-frames", ref_dir]).status().unwrap();
    assert!(status.success());
    unsafe {
        emu_init();
        let rom_bytes = fs::read(rom).unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..60 {
            emu_run_frame();
            if f < 10 { continue; } // skip boot/white frames
            let fb_ptr = emu_framebuffer();
            let fb = std::slice::from_raw_parts(fb_ptr as *const u8, 240*160*4);
            let mine = fb_to_rgba(fb);
            let ref_data = fs::read(format!("{}/frame_{:05}.ppm", ref_dir, f)).unwrap();
            let ref_pixels = &ref_data[15..];
            let mut first = None;
            for i in 0..(240*160) {
                if mine[i*4] != ref_pixels[i*3] || mine[i*4+1] != ref_pixels[i*3+1] || mine[i*4+2] != ref_pixels[i*3+2] {
                    first = Some(i); break;
                }
            }
            if let Some(idx) = first {
                let gba = GBA.as_mut().unwrap();
                let x = idx % 240; let y = idx / 240;
                eprintln!("first diff frame {} pixel ({},{}): mine={:02x?} ref={:02x?} pc={:08x} dispcnt={:04x} pal0={:04x}",
                    f, x, y, &mine[idx*4..idx*4+3], &ref_pixels[idx*3..idx*3+3],
                    gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
                panic!("first diff frame {}", f);
            }
        }
        eprintln!("MATCH frames 9..59");
    }
}
