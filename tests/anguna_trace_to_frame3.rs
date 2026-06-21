use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_to_frame3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut frame = 0i32;
        let mut step = 0u64;
        while frame < 4 {
            let prev_fc = gba.frame_cycles();
            gba.step_cpu();
            let c = gba.step_cpu();
            gba.ppu_advance(c);
            gba.tick_timers(c);
            step += 1;
            let fc = gba.frame_cycles();
            if fc < prev_fc {
                frame += 1;
                eprintln!("frame {} ended at step {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                    frame, step, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
                if frame == 3 {
                    // dump first few non-black pixels
                    let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
                    let mut n = 0;
                    for y in 0..160 {
                        for x in 0..240 {
                            let i = (y*240+x)*4;
                            if fb[i]!=0 || fb[i+1]!=0 || fb[i+2]!=0 {
                                eprintln!("  pixel ({},{}) = {:02x}{:02x}{:02x}", x, y, fb[i], fb[i+1], fb[i+2]);
                                n += 1;
                                if n>=20 { break; }
                            }
                        }
                        if n>=20 { break; }
                    }
                    break;
                }
            }
            if step > 5_000_000 { panic!("too long"); }
        }
    }
}
