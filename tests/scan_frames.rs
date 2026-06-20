use gba_emu::*;
use std::fs;

fn frame_summary() -> (u32, u16, u16, usize, usize, usize) {
    unsafe {
        let gba = GBA.as_mut().unwrap();
        let pc = gba.pc();
        let dispcnt = gba.read16(0x04000000);
        let pal0 = gba.read16(0x05000000);
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut white = 0usize;
        let mut black = 0usize;
        let mut other = 0usize;
        for i in 0..(240*160) {
            let r = fb[i*4];
            let g = fb[i*4+1];
            let b = fb[i*4+2];
            if r==255 && g==255 && b==255 { white += 1; }
            else if r==0 && g==0 && b==0 { black += 1; }
            else { other += 1; }
        }
        (pc, dispcnt, pal0, white, black, other)
    }
}

#[test]
#[ignore]
fn scan_our_anguna_frames() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for f in 0..=2000 {
            emu_run_frame();
            let (pc, dispcnt, pal0, white, black, other) = frame_summary();
            if f % 100 == 0 || dispcnt != 0 || other > 0 {
                eprintln!("frame {}: pc={:08x} dispcnt={:04x} pal0={:04x} white={} black={} other={}",
                    f, pc, dispcnt, pal0, white, black, other);
            }
        }
    }
}
