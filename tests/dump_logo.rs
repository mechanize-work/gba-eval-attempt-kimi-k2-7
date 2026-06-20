use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_logo_state() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for f in 0..5 {
            gba.run_frame();
            let pc = gba.pc();
            eprintln!("frame {}: pc={:08x} thumb={} dispcnt={:04x} pal0={:04x}",
                f, pc, gba.is_thumb(), gba.read16(0x04000000), gba.read16(0x05000000));
            let fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
            let mut counts = [0usize;4]; // white, black, red(logo), other
            for i in 0..(240*160) {
                let (r,g,b,a) = (fb[i*4], fb[i*4+1], fb[i*4+2], fb[i*4+3]);
                if r==255 && g==255 && b==255 { counts[0]+=1; }
                else if r==0 && g==0 && b==0 { counts[1]+=1; }
                else if r==0 && g==0 && b==255 && a==255 { counts[2]+=1; }
                else { counts[3]+=1; }
            }
            eprintln!("  fb white={} black={} red={} other={}", counts[0], counts[1], counts[2], counts[3]);
        }
    }
}
