use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_post_init_regs3() {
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
        // Run the clear loop until r1 becomes 0, checking progress
        let mut last_r1 = gba.reg(1);
        let mut same_count = 0u32;
        for i in 0..1_000_000 {
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if gba.pc() == 0x08000194 {
                let r1 = gba.reg(1);
                if r1 == last_r1 {
                    same_count += 1;
                    if same_count > 5 { eprintln!("stuck at r1={:08x} i={}", r1, i); break; }
                } else {
                    same_count = 0;
                    last_r1 = r1;
                }
            }
            if gba.pc() == 0x08000196 { eprintln!("clear done at i={} r0={:08x}", i, gba.reg(0)); break; }
        }
    }
}
