use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn check_iwram_init() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step until just before BL 0x080137c0
        for _ in 0..225_026 { gba.step_cpu(); }
        eprintln!("before BL: pc={:08x}", gba.pc());
        // step through BL target and examine IWRAM 0x030046b0-0x030046c0
        for _ in 0..10 { gba.step_cpu(); }
        eprintln!("after BL entry: pc={:08x}", gba.pc());
        for a in (0x030046b0..0x030046c0).step_by(4) {
            eprintln!("{:08x}: {:08x}", a, gba.read32(a));
        }
    }
}
