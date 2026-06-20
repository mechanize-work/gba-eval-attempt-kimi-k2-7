use gba_emu::*;
use std::fs;
use std::process::Command;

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

#[test]
#[ignore]
fn compare_minimal_mode3_oracle() {
    unsafe {
        emu_init();
        let buf = emu_rom_buffer();
        let mut rom = vec![0u8; 0x1000];
        rom[0..4].copy_from_slice(&0xEA00002Eu32.to_le_bytes());
        let code_addr = 0xC0usize;
        let mut write = |a: usize, v: u32| rom[a..a+4].copy_from_slice(&v.to_le_bytes());
        write(code_addr,     0xE59F0014);
        write(code_addr+4,   0xE59F1014);
        write(code_addr+8,   0xE5801000);
        write(code_addr+12,  0xE59F2010);
        write(code_addr+16,  0xE59F3010);
        write(code_addr+20,  0xE1C230B0);
        write(code_addr+24,  0xEAFFFFFE);
        write(code_addr+28, 0x04000000);
        write(code_addr+32, 0x00000403);
        write(code_addr+36, 0x06000000);
        write(code_addr+40, 0x0000001F);
        std::ptr::copy_nonoverlapping(rom.as_ptr(), buf, rom.len());
        emu_load_rom(rom.len() as i32);
        emu_run_frame();
        let fb_ptr = emu_framebuffer();
        let fb = std::slice::from_raw_parts(fb_ptr as *const u8, 240 * 160 * 4);
        let mut mine = Vec::with_capacity(240*160*3);
        for i in 0..(240*160) {
            mine.push(fb[i*4]);
            mine.push(fb[i*4+1]);
            mine.push(fb[i*4+2]);
        }
        // write rom file for oracle
        fs::write("minimal_mode3.gba", &rom).unwrap();
        fs::create_dir_all("oracle_minimal").unwrap();
        let status = Command::new("oracle")
            .args(&["run", "minimal_mode3.gba", "1", "--dump-frames", "oracle_minimal"])
            .status()
            .expect("oracle failed");
        assert!(status.success());
        let ref_data = fs::read("oracle_minimal/frame_00000.ppm").unwrap();
        let ref_pixels = &ref_data[15..];
        let mut mismatch = false;
        for i in 0..(240*160) {
            if mine[i*3] != ref_pixels[i*3] || mine[i*3+1] != ref_pixels[i*3+1] || mine[i*3+2] != ref_pixels[i*3+2] {
                eprintln!("mismatch pixel {} mine={:02x?} ref={:02x?}", i, &mine[i*3..i*3+3], &ref_pixels[i*3..i*3+3]);
                mismatch = true;
                break;
            }
        }
        dump_ppm_rgb("minimal_mine.ppm", &mine);
        fs::write("minimal_ref.ppm", &ref_data).unwrap();
        if mismatch { panic!("mismatch"); }
        eprintln!("minimal mode3 matches oracle!");
    }
}
