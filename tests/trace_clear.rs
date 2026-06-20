use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_clear() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for step in 0..300_000 {
            let pc = gba.pc();
            if pc >= 0x08000180 && pc <= 0x08000196 {
                eprintln!("step {} pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} sp={:08x} lr={:08x}",
                    step, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(13), gba.reg(14));
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
