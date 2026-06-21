use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_after_812c() {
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
            if step > 2_000_000 { panic!("never reached 0800812c"); }
        }
        eprintln!("at 0800812c step={}", step);
        // step until it returns to 08000186 or crashes
        for i in 0..2000 {
            let pc = gba.pc();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let op = gba.read16(pc);
            if i < 30 || pc < 0x08000000 || pc > 0x09000000 {
                eprintln!("{}: pc={:08x} sp={:08x} lr={:08x} op={:04x}", i, pc, sp, lr, op);
            }
            if pc == 0x08000186 { eprintln!("returned at step {}", i); break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if i > 1500 && pc == gba.pc() { eprintln!("stuck at pc={:08x}", pc); break; }
        }
    }
}
