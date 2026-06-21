use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_until_swi2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut swi_count = 0;
        let mut step = 0u64;
        for _ in 0..5_000_000 {
            let pc = gba.pc();
            if gba.is_thumb() {
                let op = gba.read16(pc);
                if (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x0c {
                    swi_count += 1;
                    if swi_count == 2 {
                        eprintln!("second SWI 0c at step {} pc={:08x} sp={:08x} lr={:08x}", step, pc, gba.reg(13), gba.reg(14));
                        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                        eprintln!();
                        // stack dump
                        let sp = gba.reg(13);
                        for a in (sp..sp+0x40).step_by(4) {
                            eprintln!("  [{:08x}] = {:08x}", a, gba.read32(a));
                        }
                        break;
                    }
                }
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
    }
}
