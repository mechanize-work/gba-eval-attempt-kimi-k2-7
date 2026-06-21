use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_decode_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000190
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000190 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // single step the loop and check memory writes
        eprintln!("EWRAM before loop: {:08x} {:08x} {:08x} {:08x}", gba.read32(0x02000000), gba.read32(0x02000004), gba.read32(0x02000008), gba.read32(0x0200000c));
        for _ in 0..5 {
            let pc = gba.pc();
            let r0 = gba.reg(0);
            let r1 = gba.reg(1);
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            eprintln!("pc={:08x} r0={:08x} r1={:08x} EWRAM[r0-4]={:08x}", pc, r0, r1, gba.read32(r0.wrapping_sub(4)));
        }
    }
}
