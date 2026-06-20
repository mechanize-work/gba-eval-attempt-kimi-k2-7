use gba_emu::*;
use std::fs;
use std::process::Command;

fn run_oracle(rom: &str, frames: usize, outdir: &str) {
    fs::create_dir_all(outdir).unwrap();
    let status = Command::new("oracle")
        .args(&["run", rom, &frames.to_string(), "--dump-frames", outdir])
        .status()
        .expect("oracle failed");
    assert!(status.success());
}

fn dump_ppm_rgb(path: &str, rgb: &[u8]) {
    let mut ppm = Vec::with_capacity(15 + 240 * 160 * 3);
    ppm.extend_from_slice(b"P6\n240 160\n255\n");
    for i in 0..(240 * 160) {
        ppm.push(rgb[i * 3]);
        ppm.push(rgb[i * 3 + 1]);
        ppm.push(rgb[i * 3 + 2]);
    }
    fs::write(path, &ppm).unwrap();
}

fn compare_with_oracle(rom: &str, frames: usize) -> Option<usize> {
    let ref_dir = format!("/tmp/oracle_cmp_{}", rom.replace(|c: char| !c.is_alphanumeric(), "_"));
    run_oracle(rom, frames, &ref_dir);
    eprintln!("compare_with_oracle rom={} frames={}", rom, frames);

    unsafe {
        emu_init();
        let rom_bytes = fs::read(rom).unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);

        for f in 0..frames {
            emu_run_frame();
            // Capture emulator state before taking any overlapping raw slices.
            let (pc, thumb, dispcnt, pal0) = {
                let gba = GBA.as_mut().unwrap();
                (gba.pc(), gba.is_thumb(), gba.read16(0x04000000), gba.read16(0x05000000))
            };
            let fb_ptr = emu_framebuffer();
            let fb = std::slice::from_raw_parts(fb_ptr as *const u8, 240 * 160 * 4);

            let ref_path = format!("{}/frame_{:05}.ppm", ref_dir, f);
            let ref_data = fs::read(&ref_path).unwrap();
            // PPM header: "P6\n240 160\n255\n" => 15 bytes
            let ref_pixels = &ref_data[15..];
            if ref_pixels.len() != 240 * 160 * 3 {
                panic!("unexpected ref size {} for frame {}", ref_pixels.len(), f);
            }
            let mut mismatch_idx = None;
            for i in 0..(240 * 160) {
                let r = fb[i * 4];
                let g = fb[i * 4 + 1];
                let b = fb[i * 4 + 2];
                if r != ref_pixels[i * 3] || g != ref_pixels[i * 3 + 1] || b != ref_pixels[i * 3 + 2] {
                    mismatch_idx = Some(i);
                    break;
                }
            }
            if let Some(idx) = mismatch_idx {
                let x = idx % 240;
                let y = idx / 240;
                eprintln!("first mismatch frame {} pixel ({},{}): mine={:02x?} ref={:02x?} pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}",
                    f, x, y, &fb[idx*4..idx*4+4], &ref_pixels[idx*3..idx*3+3],
                    pc, thumb, dispcnt, pal0);
                let mut mine_rgb = Vec::with_capacity(240*160*3);
                for i in 0..(240*160) {
                    mine_rgb.push(fb[i*4]);
                    mine_rgb.push(fb[i*4+1]);
                    mine_rgb.push(fb[i*4+2]);
                }
                dump_ppm_rgb(&format!("/tmp/mine_f{}.ppm", f), &mine_rgb);
                dump_ppm_rgb(&format!("/tmp/ref_f{}.ppm", f), ref_pixels);
                return Some(f);
            }
        }
    }
    None
}

#[test]
#[ignore]
fn compare_anguna_60() {
    let first = compare_with_oracle("dev-roms/anguna.gba", 60);
    eprintln!("FIRST_DIFF: {:?}", first);
    assert!(first.is_none(), "first differing frame: {:?}", first);
}
