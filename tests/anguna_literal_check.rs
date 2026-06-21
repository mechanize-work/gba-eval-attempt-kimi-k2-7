use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_literal_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // step the LDR r3,[pc,#132]
        gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        eprintln!("after LDR r3={:08x} pc={:08x}", gba.reg(3), gba.pc());
        eprintln!("literal at aligned pc+4+132 = 0x0800020c: {:08x}", gba.read32(0x0800020c));
    }
}
