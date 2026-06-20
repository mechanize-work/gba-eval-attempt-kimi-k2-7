use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_iwram_full() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for _ in 0..100 { emu_run_frame(); }
        let gba = GBA.as_mut().unwrap();
        let mut data = Vec::with_capacity(32*1024);
        for a in 0..(32*1024) {
            data.push(gba.read8(0x03000000 + a as u32));
        }
        fs::write("/tmp/iwram_full.bin", &data).unwrap();
        eprintln!("dumped /tmp/iwram_full.bin");
    }
}
