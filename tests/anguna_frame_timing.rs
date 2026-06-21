use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_frame_timing() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        let mut frame = 0usize;
        let mut last_vcount = 0u16;
        let mut vblanks = 0usize;
        loop {
            let pc = gba.pc();
            let vcount = gba.read16(0x04000006);
            if vcount == 160 && last_vcount == 159 { vblanks += 1; }
            last_vcount = vcount;
            // stop when we've seen a few vblanks and DISPCNT non-zero
            if vblanks >= 5 && gba.read16(0x04000000) != 0 {
                eprintln!("vblank={} pc={:08x} dispcnt={:04x} vcount={}", vblanks, pc, gba.read16(0x04000000), vcount);
                break;
            }
            if step > 5_000_000 { 
                eprintln!("timeout: vblanks={} pc={:08x} dispcnt={:04x} vcount={}", vblanks, pc, gba.read16(0x04000000), vcount);
                break; 
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
        eprintln!("steps until dispcnt non-zero: {}", step);
    }
}
