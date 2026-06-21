use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblank_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step until we reach a VBlankIntrWait SWI (0x05) or 2M steps
        let mut step = 0u64;
        loop {
            let pc = gba.pc();
            let op = gba.read16(pc);
            if gba.is_thumb() && (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x05 {
                eprintln!("VBlankIntrWait at step {} pc={:08x} sp={:08x} lr={:08x}", step, pc, gba.reg(13), gba.reg(14));
                for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                eprintln!();
                break;
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { eprintln!("no VBlankIntrWait found"); break; }
        }
    }
}
