use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_iwram_loop() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step until we are in the suspected loop at 0x03001170 or exit
        for i in 0..2_000_000 {
            let pc = gba.pc();
            let npc_before_step = gba.pc();
            gba.step_cpu();
            if pc >= 0x03001170 && pc <= 0x030011a0 {
                eprintln!("{:6} pc={:08x} -> {:08x} lr={:08x} sp={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} r4={:08x} r5={:08x} r6={:08x} r7={:08x}",
                    i, pc, gba.pc(), gba.reg(14), gba.reg(13), gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(4), gba.reg(5), gba.reg(6), gba.reg(7));
                if i > 10000 { break; }
            }
        }
    }
}
