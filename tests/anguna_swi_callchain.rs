use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_swi_callchain() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08013260 { break; }
            gba.step_cpu();
            step += 1;
            if step > 2_000_000 { panic!("never reached 08013260"); }
        }
        eprintln!("at 08013260 step={} sp={:08x} lr={:08x}", step, gba.reg(13), gba.reg(14));
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        // run until 100 instructions before 080133bc, then single step
        let mut count = 0;
        loop {
            if gba.pc() == 0x080133bc { 
                eprintln!("reached SWI at step={}", step);
                break; 
            }
            gba.step_cpu();
            step += 1;
            count += 1;
            if count > 10000 { panic!("did not reach SWI"); }
        }
    }
}
