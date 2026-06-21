use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_boot() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        // run until DISPCNT non-zero
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { eprintln!("timeout"); break; }
        }
        eprintln!("DISPCNT set to {:04x} at step {} pc={:08x}", gba.read16(0x04000000), step, gba.pc());
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        // run 20 more instructions
        for _ in 0..30 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            eprintln!("pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} dispcnt={:04x}",
                pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.read16(0x04000000));
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
