use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_until_main() {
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
        // run until we leave the init function area and reach main (likely 08000000 region or 08013000+)
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        for i in 0..1_000_000 {
            let pc = gba.pc();
            if pc == last_pc { stuck += 1; if stuck > 1000 { eprintln!("stuck at pc={:08x}", pc); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if pc >= 0x08013000 && pc < 0x08014000 && gba.pc() >= 0x08014000 {
                eprintln!("left init area at i={} to pc={:08x}", i, gba.pc());
                for j in 0..50 {
                    let pc2 = gba.pc();
                    let op = gba.read16(pc2);
                    eprintln!("  {}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x}",
                        j, pc2, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                    gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
                }
                break;
            }
        }
        eprintln!("final pc={:08x}", gba.pc());
    }
}
