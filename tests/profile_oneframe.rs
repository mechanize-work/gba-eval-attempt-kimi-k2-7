use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_oneframe() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut total = 0u64;
        let mut rom = 0u64;
        let mut iwram = 0u64;
        let mut bios = 0u64;
        while total < 280_896 {
            let pc = gba.pc();
            let c = gba.step_cpu();
            total += c as u64;
            match pc & 0xFF000000 {
                0x08000000 => rom += c as u64,
                0x03000000 => iwram += c as u64,
                0x00000000 => bios += c as u64,
                _ => {}
            }
        }
        eprintln!("total={} rom={} iwram={} bios={}", total, rom, iwram, bios);
        eprintln!("pc after = {:08x} r1 = {:08x}", gba.pc(), gba.reg(1));
    }
}
