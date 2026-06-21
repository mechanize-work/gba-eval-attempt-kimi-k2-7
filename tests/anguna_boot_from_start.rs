use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_from_start() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // Use full run_frame until frame 3 oracle mismatch (frame 3 has content)
        for f in 0..5 {
            emu_run_frame();
            let gba = GBA.as_mut().unwrap();
            eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} vcount={} dispstat={:04x}",
                f, gba.pc(), gba.is_thumb(), gba.read16(0x04000000), gba.read16(0x04000006), gba.read16(0x04000004));
            let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
            let mut colors = std::collections::HashMap::new();
            for i in 0..(240*160) {
                let c = (fb[i*4] as u32) | ((fb[i*4+1] as u32) << 8) | ((fb[i*4+2] as u32) << 16);
                *colors.entry(c).or_insert(0) += 1;
            }
            let mut top: Vec<_> = colors.iter().collect();
            top.sort_by_key(|x| -(*x.1 as i32));
            eprintln!("  top colors: {:?}", top.iter().take(5).map(|(c,n)| (format!("{:06x}",c), n)).collect::<Vec<_>>());
        }
    }
}
