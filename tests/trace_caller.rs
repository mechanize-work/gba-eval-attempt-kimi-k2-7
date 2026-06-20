use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_caller() {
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
        let mut steps = 0u64;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            steps += 1;
            if pc >= 0x08000180 && pc <= 0x080001b0 && gba.pc() < 0x08000180 {
                eprintln!("loop exited after {} steps pc={:08x} -> {:08x}", steps, pc, gba.pc());
                break;
            }
            if steps > 300000 { eprintln!("timeout pc={:08x} r1={:08x}", gba.pc(), gba.reg(1)); break; }
        }
        for i in 0..50 {
            let pc = gba.pc();
            gba.step_cpu();
            eprintln!("{:2} pc={:08x} -> {:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} lr={:08x}",
                i, pc, gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(14));
        }
    }
}
