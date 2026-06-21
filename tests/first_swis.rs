use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn first_swis() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..1_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let op = if thumb { gba.read16(pc) as u32 } else { gba.read32(pc) };
            if thumb && (op & 0xFF00) == 0xdf00 {
                eprintln!("first SWI at step {} pc={:08x} op={:04x}", i, pc, op);
                return;
            }
            gba.step_cpu();
        }
        eprintln!("no SWI in first 1M steps");
    }
}
