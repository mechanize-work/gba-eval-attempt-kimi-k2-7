use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn until_display_from_bl() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_026 { gba.step_cpu(); }
        for i in 0..10_000_000 {
            gba.step_cpu();
            if gba.read16(0x04000000) != 0 {
                eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", i, gba.pc(), gba.read16(0x04000000));
                return;
            }
            if i % 1_000_000 == 0 { eprintln!("step {} pc={:08x} r1={:08x}", i, gba.pc(), gba.reg(1)); }
        }
        eprintln!("no DISPCNT in 10M steps, pc={:08x}", gba.pc());
    }
}
