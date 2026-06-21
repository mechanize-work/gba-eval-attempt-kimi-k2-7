use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_ioram_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000180
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached"); }
        }
        eprintln!("at 08000180 step={}", step);
        // Run function at 0800812c until it returns
        // It was called via BL at 08000182/084
        // step until PC returns to 08000186
        let mut count = 0usize;
        loop {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned to 08000186"); break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            count += 1;
            if count > 100_000 { eprintln!("stuck at pc={:08x}", gba.pc()); break; }
        }
        eprintln!("after function: r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        eprintln!("IWRAM 03000000..03000040");
        for a in (0x03000000..0x03000040).step_by(4) {
            eprintln!("  [{:08x}] = {:08x}", a, gba.read32(a));
        }
    }
}
