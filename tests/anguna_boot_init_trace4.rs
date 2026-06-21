use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_init_trace4() {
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
        // Run until we reach a function beyond the crt0 loops, printing every 1000th instruction
        let mut last_report = 0usize;
        for i in 0..100_000 {
            let pc = gba.pc();
            if i - last_report >= 1000 {
                eprintln!("{}: pc={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} dispcnt={:04x}",
                    i, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.read16(0x04000000));
                last_report = i;
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if pc != 0x08000190 && pc != 0x08000192 && pc != 0x08000194 && pc != 0x080001a0 && pc != 0x080001a2 && pc != 0x080001a4 && pc != 0x080001a6 && pc != 0x080001a8 && i > 100 {
                eprintln!("left crt0 loops at i={} pc={:08x}", i, pc);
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
        }
    }
}
