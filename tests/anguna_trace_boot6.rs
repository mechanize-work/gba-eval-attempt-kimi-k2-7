use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_boot6() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("DISPCNT set at step {} pc={:08x}", step, gba.pc());
        // Run 4 frames using emu_run_frame and check palette
        for f in 0..4 {
            emu_run_frame();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} pal[0..4]={:04x?} vcount={}",
                f, gba.pc(), gba.read16(0x04000000),
                (0..4).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>(),
                gba.read16(0x04000006));
        }
        let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        let mut cols = std::collections::HashMap::new();
        for i in 0..(240*160) {
            let c = (fb[i*4] as u32) | ((fb[i*4+1] as u32) << 8) | ((fb[i*4+2] as u32) << 16);
            *cols.entry(c).or_insert(0) += 1;
        }
        let mut top: Vec<_> = cols.iter().collect();
        top.sort_by_key(|x| -(*x.1 as i32));
        eprintln!("top colors: {:?}", top.iter().take(5).map(|(c,n)| (format!("{:06x}",c), n)).collect::<Vec<_>>());
    }
}
