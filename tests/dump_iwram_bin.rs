use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_iwram_bin() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for _ in 0..100 { emu_run_frame(); }
        let gba = GBA.as_mut().unwrap();
        let mut out = Vec::new();
        for a in (0x03000e00..0x03001000).step_by(4) {
            let v = gba.read32(a);
            out.extend_from_slice(&v.to_le_bytes());
        }
        fs::write("/tmp/anguna_iwram.bin", &out).unwrap();
        eprintln!("wrote /tmp/anguna_iwram.bin");
    }
}
