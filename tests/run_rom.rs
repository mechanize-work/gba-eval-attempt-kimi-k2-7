use gba_emu::*;
use std::fs;

fn dump_fb(path: &str) {
    unsafe {
        let fb = std::slice::from_raw_parts(emu_framebuffer(), 240 * 160);
        let mut ppm = Vec::new();
        ppm.extend_from_slice(b"P6\n240 160\n255\n");
        for &c in fb {
            let r = (c & 0xFF) as u8;
            let g = ((c >> 8) & 0xFF) as u8;
            let b = ((c >> 16) & 0xFF) as u8;
            ppm.extend_from_slice(&[r, g, b]);
        }
        fs::write(path, &ppm).unwrap();
    }
}

#[test]
#[ignore]
fn run_anguna_frames() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..=3000 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            let dispcnt = gba.read16(0x04000000);
            let pal0 = gba.read16(0x05000000);
            if f % 20 == 0 || dispcnt != 0 {
                eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}",
                    f, gba.pc(), gba.is_thumb(), dispcnt, pal0);
            }
            if f == 600 || f == 1200 || f == 2000 || f == 3000 {
                let pc = gba.pc();
                eprintln!("  opcode at pc: {:08x}", gba.read32(pc));
                for i in 0..16 {
                    eprint!(" r{}={:08x}", i, gba.reg(i));
                }
                eprintln!();
            }
            if f == 0 || f == 200 || f == 600 || f == 1200 || f == 2000 || f == 3000 {
                let path = format!("/tmp/anguna_our_f{}.ppm", f);
                dump_fb(&path);
                eprintln!("  -> {}", path);
            }
        }
    }
}
