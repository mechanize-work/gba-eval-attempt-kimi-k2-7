use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_simple() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut rom_count = 0u64;
        let mut iwram_count = 0u64;
        let mut bios_count = 0u64;
        let mut ewram_count = 0u64;
        let mut other_count = 0u64;
        for _ in 0..200_000 {
            let pc = gba.pc();
            let c = gba.step_cpu();
            match pc & 0xFF000000 {
                0x08000000 => rom_count += c as u64,
                0x03000000 => iwram_count += c as u64,
                0x00000000 => bios_count += c as u64,
                0x02000000 => ewram_count += c as u64,
                _ => other_count += c as u64,
            }
        }
        eprintln!("rom={} iwram={} bios={} ewram={} other={}", rom_count, iwram_count, bios_count, ewram_count, other_count);
    }
}
