use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_stack_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..226_170 {
            if i == 226_153 {
                eprintln!("before BL 0x0801260c: sp={:08x}", gba.reg(13));
                for a in (gba.reg(13)..gba.reg(13)+32).step_by(4) {
                    eprintln!("  {:08x}: {:08x}", a, gba.read32(a));
                }
            }
            if i == 226_168 {
                eprintln!("before bx r0: sp={:08x}", gba.reg(13));
                for a in (gba.reg(13)..gba.reg(13)+32).step_by(4) {
                    eprintln!("  {:08x}: {:08x}", a, gba.read32(a));
                }
            }
            gba.step_cpu();
        }
    }
}
