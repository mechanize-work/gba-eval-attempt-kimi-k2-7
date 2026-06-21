use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_stack_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..226_170 {
            let pc = gba.pc();
            if i >= 226_140 {
                eprintln!("step {} pc={:08x} sp={:08x} lr={:08x} r0={:08x} r4={:08x}", i, pc, gba.reg(13), gba.reg(14), gba.reg(0), gba.reg(4));
            }
            gba.step_cpu();
        }
    }
}
