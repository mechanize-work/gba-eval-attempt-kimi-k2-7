use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_init_progress3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // run 100k steps from 0800812c and print PC every 1000
        for i in 0..100_000 {
            let pc = gba.pc();
            if i % 1000 == 0 { eprintln!("{}: pc={:08x} sp={:08x} lr={:08x}", i, pc, gba.reg(13), gba.reg(14)); }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
