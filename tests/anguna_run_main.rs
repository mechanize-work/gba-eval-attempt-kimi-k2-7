use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        // Run for 10 frames
        for _ in 0..10 { emu_run_frame(); }
        let gba = GBA.as_mut().unwrap();
        eprintln!("after 10 frames pc={:08x} dispcnt={:04x} pal[0..8]={:04x?}",
            gba.pc(), gba.read16(0x04000000),
            (0..8).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut cols = std::collections::HashMap::new();
        for i in 0..(240*160) {
            let c = (fb[i*4] as u32) | ((fb[i*4+1] as u32) << 8) | ((fb[i*4+2] as u32) << 16);
            *cols.entry(c).or_insert(0) += 1;
        }
        let mut top: Vec<_> = cols.iter().collect();
        top.sort_by_key(|x| -(*x.1 as i32));
        eprintln!("top colors: {:?}", top.iter().take(10).map(|(c,n)| (format!("{:06x}",c), n)).collect::<Vec<_>>());
    }
}
