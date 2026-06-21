use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_decode_check2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000190 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // trace one loop iteration, checking write to EWRAM[r0]
        for i in 0..3 {
            let pc = gba.pc();
            let r0 = gba.reg(0);
            let r2 = gba.reg(2);
            eprintln!("before step {} pc={:08x} r0={:08x} r1={:08x} r2={:08x}", i, pc, r0, gba.reg(1), r2);
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            eprintln!("after step {} pc={:08x} EWRAM[{:08x}]={:08x}", i, gba.pc(), r0, gba.read32(r0));
        }
    }
}
