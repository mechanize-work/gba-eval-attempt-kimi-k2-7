use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn until_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..10_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let opcode = if thumb { gba.read16(pc) as u32 } else { gba.read32(pc) };
            if thumb && (opcode & 0xFF00) == 0xdf00 {
                eprintln!("SWI at step {} pc={:08x} op={:04x}", i, pc, opcode);
                break;
            }
            if gba.read16(0x04000000) != 0 {
                eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", i, pc, gba.read16(0x04000000));
                break;
            }
            gba.step_cpu();
        }
    }
}
