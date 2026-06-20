use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_loop() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut last_r1 = 0u32;
        for f in 0..100 {
            gba.run_frame();
            let pc = gba.pc();
            let r1 = gba.reg(1);
            if pc >= 0x08000180 && pc <= 0x08000196 && r1 != last_r1 {
                eprintln!("frame {}: pc={:08x} r0={:08x} r1={:08x} r2={:08x} lr={:08x}",
                    f, pc, gba.reg(0), r1, gba.reg(2), gba.reg(14));
                last_r1 = r1;
            }
        }
    }
}
