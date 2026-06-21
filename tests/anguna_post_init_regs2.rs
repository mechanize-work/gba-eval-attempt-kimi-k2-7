use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_post_init_regs2() {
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
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("never returned"); }
        }
        // run the clear loop until r1=0
        let mut last_r1 = 0u32;
        for i in 0..200_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if gba.pc() == 0x08000196 { eprintln!("clear done at i={} r0={:08x}", i, gba.reg(0)); break; }
            if i % 10000 == 0 { eprintln!("i={} pc={:08x} r0={:08x} r1={:08x}", i, gba.pc(), gba.reg(0), gba.reg(1)); }
            if gba.pc() == 0x08000190 && gba.reg(1) == last_r1 { eprintln!("stuck at i={} r1={}", i, last_r1); break; }
            last_r1 = if gba.pc()==0x08000194 { gba.reg(1) } else { last_r1 };
        }
        // after clear, run more
        for i in 0..30 {
            eprintln!("post {}: pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                i, gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
