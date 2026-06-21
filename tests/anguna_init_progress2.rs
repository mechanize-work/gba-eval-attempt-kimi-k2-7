use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_init_progress2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // run until return from 0800812c to 08000187
        let mut depth = 1i32;
        for i in 0..50_000 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            if (op & 0xf000) == 0xf000 {
                let h = (op >> 11) & 1;
                if h == 0 { depth += 1; }
            } else if (op & 0xff00) == 0xbd00 && ((op >> 8) & 1) != 0 {
                depth -= 1;
            }
            if i > 10 && depth == 0 {
                eprintln!("returned from 0800812c at i={} pc={:08x} r0={:08x} r1={:08x}", i, pc, gba.reg(0), gba.reg(1));
                // print next 30 instructions
                for j in 0..30 {
                    let pc2 = gba.pc();
                    let op2 = gba.read16(pc2);
                    eprintln!("  {}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                        j, pc2, op2, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                    gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
                }
                return;
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("did not return, pc={:08x}", gba.pc());
    }
}
