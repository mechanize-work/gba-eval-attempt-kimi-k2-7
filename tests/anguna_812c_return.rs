use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_812c_return() {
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
        // Run until return to 08000187 or PC loops at 08000190
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        for i in 0..200_000 {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned to 08000186 at i={}", i); break; }
            if pc == last_pc { stuck += 1; if stuck > 1000 { eprintln!("stuck at pc={:08x} i={}", pc, i); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("final pc={:08x} sp={:08x} lr={:08x}", gba.pc(), gba.reg(13), gba.reg(14));
    }
}
