use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_register_trace() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut last = 0u64;
        for _ in 0..300_000 {
            let pc = gba.pc();
            if pc == 0x080001a8 {
                eprintln!("reached 080001a8");
                for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                eprintln!();
                break;
            }
            gba.step_cpu();
            last += 1;
        }
        eprintln!("steps={}", last);
    }
}
