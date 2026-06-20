use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_caller2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut total = 0u64;
        while gba.pc() < 0x08000180 || gba.pc() > 0x080001b0 {
            gba.step_cpu();
            total += 1;
            if total > 500000 { eprintln!("timeout pc={:08x}", gba.pc()); return; }
        }
        let mut exits = 0;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            if pc >= 0x08000180 && pc <= 0x080001b0 && gba.pc() < 0x08000180 {
                exits += 1;
                if exits >= 2 {
                    eprintln!("exited twice, now pc={:08x}", gba.pc());
                    break;
                }
            }
        }
        for i in 0..80 {
            let pc = gba.pc();
            gba.step_cpu();
            eprintln!("{:2} pc={:08x} -> {:08x} r0={:08x} r1={:08x} r2={:08x} lr={:08x}",
                i, pc, gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(14));
            if i > 40 && gba.pc() >= 0x08000180 && gba.pc() <= 0x080001b0 { break; }
        }
    }
}
