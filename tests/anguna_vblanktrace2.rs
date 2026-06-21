use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblanktrace2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        let mut vblank_count = 0usize;
        let mut last_vcount = 0u16;
        let mut swi05_count = 0usize;
        loop {
            let vcount = gba.read16(0x04000006);
            if vcount == 160 && last_vcount == 159 { vblank_count += 1; }
            last_vcount = vcount;
            let pc = gba.pc();
            let op = gba.read16(pc);
            if (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x05 {
                swi05_count += 1;
                if swi05_count == 1 {
                    eprintln!("first VBlankIntrWait at step {} vblank_count {} pc={:08x}", step, vblank_count, pc);
                    // dump state
                    for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                    eprintln!();
                    eprintln!("dispcnt={:04x} dispstat={:04x} vcount={}", gba.read16(0x04000000), gba.read16(0x04000004), gba.read16(0x04000006));
                }
                if swi05_count == 10 {
                    eprintln!("10th VBlankIntrWait at step {} vblank_count {} pc={:08x}", step, vblank_count, pc);
                    break;
                }
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { eprintln!("timeout"); break; }
        }
    }
}
