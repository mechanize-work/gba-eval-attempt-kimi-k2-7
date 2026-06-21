use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn steps_to_bl() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..10_000_000 {
            if gba.pc() == 0x08000178 {
                eprintln!("reached 0x08000178 in {} steps", i);
                return;
            }
            gba.step_cpu();
        }
        eprintln!("did not reach 0x08000178 in 10M steps, pc={:08x} r0={:08x} r1={:08x} r2={:08x}", gba.pc(), gba.reg(0), gba.reg(1), gba.reg(2));
    }
}
