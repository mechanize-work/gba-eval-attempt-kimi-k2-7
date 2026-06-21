use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_detail() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step until 08000180
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached 08000180"); }
        }
        eprintln!("at 08000180 step={}", step);
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        // single step 40 instructions
        for _ in 0..40 {
            let pc = gba.pc();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let op = gba.read16(pc);
            eprintln!("step {} pc={:08x} sp={:08x} lr={:08x} op={:04x}", step, pc, sp, lr, op);
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
    }
}
