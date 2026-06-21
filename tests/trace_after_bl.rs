use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_after_bl() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_026 { gba.step_cpu(); }
        eprintln!("before BL pc={:08x}", gba.pc());
        for i in 0..200 {
            let pc = gba.pc();
            gba.step_cpu();
            eprintln!("{:3} pc={:08x} -> {:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} lr={:08x}",
                i, pc, gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(14));
            if i > 30 && gba.pc() == 0x08000190 { break; }
        }
    }
}
