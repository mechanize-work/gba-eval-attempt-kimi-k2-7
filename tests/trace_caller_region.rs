use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_caller_region() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut in_region = false;
        let mut steps = 0;
        while !in_region {
            let pc = gba.pc();
            if pc >= 0x08000130 && pc < 0x08000180 { in_region = true; }
            else { gba.step_cpu(); steps += 1; if steps > 500000 { eprintln!("timeout pc={:08x}", pc); return; }}
        }
        for i in 0..200 {
            let pc = gba.pc();
            if pc >= 0x08000130 && pc < 0x08000180 {
                in_region = true;
                let op = gba.read16(pc);
                eprintln!("{:3} pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} r4={:08x} r5={:08x} lr={:08x}",
                    i, pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(4), gba.reg(5), gba.reg(14));
            } else if in_region {
                eprintln!("left caller region to pc={:08x}", pc);
                break;
            }
            gba.step_cpu();
        }
    }
}
