use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_boot2() {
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
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { eprintln!("timeout"); break; }
        }
        eprintln!("DISPCNT set to {:04x} at step {} pc={:08x}", gba.read16(0x04000000), step, gba.pc());
        // run until frame 3 worth of cycles
        let target = step + 3 * 280_896;
        let mut last_report = step;
        while step < target {
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step - last_report >= 280_896 {
                eprintln!("step {} pc={:08x} dispcnt={:04x} pal0={:04x} vcount={}",
                    step, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000), gba.read16(0x04000006));
                last_report = step;
            }
        }
        eprintln!("final step {} pc={:08x} dispcnt={:04x} pal0={:04x}", step, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        // dump frame buffer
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
