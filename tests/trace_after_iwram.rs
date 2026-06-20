use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_after_iwram() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        eprintln!("before IWRAM loop: pc={:08x}", gba.pc());
        // run until we return to ROM (>=0x08000000)
        for i in 0..20000 {
            let pc = gba.pc();
            gba.step_cpu();
            if pc >= 0x08000000 || gba.pc() >= 0x08000000 {
                eprintln!("{:6} pc={:08x} -> {:08x} lr={:08x} sp={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                    i, pc, gba.pc(), gba.reg(14), gba.reg(13), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                if i > 1000 { break; }
            }
        }
    }
}
