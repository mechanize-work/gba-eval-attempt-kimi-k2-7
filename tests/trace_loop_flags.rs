use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_loop_flags() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        // run until we hit 0x08000190 first time after IWRAM
        let mut printed = 0;
        for i in 0..10000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            gba.step_cpu();
            if pc >= 0x0800018e && pc <= 0x08000196 {
                eprintln!("{:3} pc={:08x} thumb={} r0={:08x} r1={:08x} r2={:08x} -> {:08x}",
                    i, pc, thumb, gba.reg(0), gba.reg(1), gba.reg(2), gba.pc());
                printed += 1;
                if printed > 30 { break; }
            }
        }
    }
}
