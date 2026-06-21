use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_loop_check2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000190
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000190 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // check if EWRAM is actually being cleared
        eprintln!("EWRAM before: {:08x} {:08x} {:08x} {:08x}", gba.read32(0x02000000), gba.read32(0x02000004), gba.read32(0x0203fffc), gba.read32(0x0203fff8));
        // run until loop end
        let mut iter = 0u64;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if pc == 0x08000194 {
                iter += 1;
                if gba.reg(1) == 0 || gba.reg(0) >= 0x02040000 { break; }
            }
            step += 1;
            if step > 50_000_000 { break; }
        }
        eprintln!("EWRAM after: {:08x} {:08x} {:08x} {:08x}", gba.read32(0x02000000), gba.read32(0x02000004), gba.read32(0x0203fffc), gba.read32(0x0203fff8));
        eprintln!("pc={:08x} next op={:04x}", gba.pc(), gba.read16(gba.pc()));
        // step a few more
        for _ in 0..20 {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            eprintln!("pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        }
    }
}
