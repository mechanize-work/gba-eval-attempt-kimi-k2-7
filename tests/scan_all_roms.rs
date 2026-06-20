use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn scan_all_roms() {
    unsafe {
        for rom_name in &["dev-roms/another-world.gba", "dev-roms/meteorain.gba", "dev-roms/trogdor.gba", "dev-roms/xniq.gba"] {
            emu_init();
            let rom_bytes = fs::read(rom_name).unwrap();
            let buf = emu_rom_buffer();
            std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
            emu_load_rom(rom_bytes.len() as i32);
            eprintln!("=== {} ===", rom_name);
            for f in 0..=60 {
                emu_run_frame();
                if f % 10 == 0 {
                    let gba = GBA.as_mut().unwrap();
                    let dispcnt = gba.read16(0x04000000);
                    let pal0 = gba.read16(0x05000000);
                    let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
                    let mut black=0; let mut white=0; let mut other=0;
                    for i in 0..(240*160) {
                        let (r,g,b) = (fb[i*4], fb[i*4+1], fb[i*4+2]);
                        if r==255 && g==255 && b==255 { white += 1; }
                        else if r==0 && g==0 && b==0 { black += 1; }
                        else { other += 1; }
                    }
                    eprintln!("frame {}: pc={:08x} dispcnt={:04x} pal0={:04x} w={} b={} o={}",
                        f, gba.pc(), dispcnt, pal0, white, black, other);
                }
            }
        }
    }
}
