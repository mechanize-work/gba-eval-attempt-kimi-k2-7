use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_xniq() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/xniq.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for step in 0..2000 {
            let pc = gba.pc();
            if pc >= 0x08000140 && pc <= 0x08000156 {
                eprintln!("step {} pc={:08x} r0={:08x} r1={:08x} r2={:08x} sp={:08x} lr={:08x} thumb={}",
                    step, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(13), gba.reg(14), gba.is_thumb());
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
