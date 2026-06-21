use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_state() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        eprintln!("initial pc={:08x} thumb={}", gba.pc(), gba.is_thumb() as u8);
        for i in 0..20 {
            let c = gba.step_cpu();
            gba.ppu_advance(c); gba.tick_timers(c);
            eprintln!("{}: pc={:08x} thumb={} in_bios={}", i, gba.pc(), gba.is_thumb() as u8, gba.in_bios());
        }
    }
}
