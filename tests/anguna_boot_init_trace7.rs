use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_init_trace7() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // Run until PC is outside 08000180-08000200 range (after crt0)
        for i in 0..200_000 {
            let pc = gba.pc();
            if pc < 0x08000180 || pc >= 0x08000200 {
                eprintln!("left crt0 at i={} pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                    i, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                // print next 50
                for j in 0..50 {
                    let pc2 = gba.pc();
                    let op = gba.read16(pc2);
                    eprintln!("  {}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                        j, pc2, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                    gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
                }
                break;
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
