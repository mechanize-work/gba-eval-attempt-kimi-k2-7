use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_anguna_boot() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        eprintln!("reset pc={:08x} mode={:02x} thumb={}", gba.pc(), gba.mode(), gba.is_thumb());
        for i in 0..2000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            gba.step_cpu();
            let npc = gba.pc();
            if i < 100 || (i % 100 == 0) {
                eprintln!("{:4} {:08x} {} sp={:08x} lr={:08x} -> {:08x}", i, pc, if thumb{"T"}else{"A"}, sp, lr, npc);
            }
        }
    }
}
