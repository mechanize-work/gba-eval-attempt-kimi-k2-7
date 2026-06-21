use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblank_swi_detail2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            let pc = gba.pc();
            let op = gba.read16(pc);
            if gba.is_thumb() && (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x05 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("no swi 05"); }
        }
        // run until VBlank interrupt wakes us up or we leave the wait loop
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        let mut vblank_seen = false;
        for i in 0..500_000 {
            let pc = gba.pc();
            let vcount = gba.read16(0x04000006);
            let dispstat = gba.read16(0x04000004);
            if vcount >= 160 { vblank_seen = true; }
            if i < 50 || (vblank_seen && i < 1000) {
                eprintln!("{}: pc={:08x} vcount={} dispstat={:04x} if={:04x}", i, pc, vcount, dispstat, gba.read16(0x04000202));
            }
            if pc == last_pc { stuck += 1; if stuck > 100000 { eprintln!("stuck at pc={:08x} step {}", pc, i); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if vblank_seen && i > 1000 { break; }
        }
    }
}
