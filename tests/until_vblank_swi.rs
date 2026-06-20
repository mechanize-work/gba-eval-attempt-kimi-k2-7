use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn until_vblank_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut swis = 0;
        for i in 0..50_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let opcode = if thumb { gba.read16(pc) as u32 } else { gba.read32(pc) };
            if thumb && (opcode & 0xFF00) == 0xdf00 {
                swis += 1;
                if (opcode & 0xFF) == 0x05 || (opcode & 0xFF) == 0x04 {
                    eprintln!("VBlankIntrWait/IntrWait at step {} pc={:08x} swi_count={}", i, pc, swis);
                    break;
                }
                if swis > 20 {
                    eprintln!("reached swi_count {} step {} last pc={:08x} op={:04x}", swis, i, pc, opcode);
                    break;
                }
            }
            gba.step_cpu();
        }
    }
}
