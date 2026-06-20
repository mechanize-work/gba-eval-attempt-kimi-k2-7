use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn decode_loop() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        // run until we enter the loop region
        let mut steps = 0;
        while gba.pc() < 0x08000180 || gba.pc() > 0x080001b0 {
            gba.step_cpu();
            steps += 1;
            if steps > 100000 { eprintln!("timeout pc={:08x}", gba.pc()); return; }
        }
        // trace 0x08000180-0x080001b0 region for 100 instructions
        let mut seen = 0;
        for i in 0..200 {
            let pc = gba.pc();
            if pc >= 0x08000180 && pc <= 0x080001b0 {
                seen += 1;
                let thumb = gba.is_thumb();
                let op = if thumb { gba.read16(pc) as u32 } else { gba.read32(pc) };
                eprintln!("{:3} pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} r4={:08x} lr={:08x}",
                    i, pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(4), gba.reg(14));
                if seen > 60 { break; }
            }
            gba.step_cpu();
        }
    }
}
