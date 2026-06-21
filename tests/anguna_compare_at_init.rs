use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_compare_at_init() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // Step until we reach 0800812c
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // Compare state to oracle at same point? We don't have oracle here.
        // Instead dump key registers and memory hexdump of iwram top.
        eprintln!("at 0800812c:");
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        eprintln!("thumb={}", if gba.is_thumb() {1} else {0});
        eprintln!("IWRAM top 64 bytes:");
        for a in 0..64 {
            if a % 16 == 0 { eprint!("\n{:08x}: ", 0x03007fc0+a); }
            eprint!("{:02x} ", gba.read8(0x03007fc0 + a));
        }
        eprintln!();
    }
}
