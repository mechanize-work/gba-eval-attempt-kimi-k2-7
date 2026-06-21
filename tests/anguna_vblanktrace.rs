use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblanktrace() {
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
        for _ in 0..1_000_000 {
            let vcount = gba.read16(0x04000006);
            if vcount == 160 && last_vcount == 159 { vblank_count += 1; }
            last_vcount = vcount;
            let pc = gba.pc();
            let op = gba.read16(pc);
            if (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x05 {
                eprintln!("VBlankIntrWait {} at step {} pc={:08x} vcount={} dispstat={:04x}",
                    vblank_count, step, pc, vcount, gba.read16(0x04000004));
                if vblank_count >= 3 { break; }
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
    }
}
