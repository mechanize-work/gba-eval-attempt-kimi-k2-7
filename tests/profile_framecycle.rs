use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_framecycle() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut total = 0u64;
        let mut r1vals = Vec::new();
        while total < 280_896 {
            let pc = gba.pc();
            let c = gba.step_cpu();
            total += c as u64;
            if pc == 0x08000192 && total % 10000 < 100 {
                r1vals.push((total, gba.reg(1)));
            }
        }
        for (t,r) in r1vals { eprintln!("{} r1={:08x}", t, r); }
        eprintln!("final pc={:08x} r1={:08x}", gba.pc(), gba.reg(1));
    }
}
