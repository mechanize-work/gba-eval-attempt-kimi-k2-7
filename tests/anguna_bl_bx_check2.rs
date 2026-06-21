use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_bl_bx_check2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        eprintln!("at 08000180 r3={:08x}", gba.reg(3));
        gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        eprintln!("after 08000182 r14={:08x} pc={:08x}", gba.reg(14), gba.pc());
        gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        eprintln!("after 08000184 r14={:08x} pc={:08x}", gba.reg(14), gba.pc());
        gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        eprintln!("after 08000186 pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
    }
}
