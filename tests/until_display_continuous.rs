use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn until_display_continuous() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut timer_acc = 0u32;
        for i in 0..50_000_000 {
            let c = gba.step_cpu();
            gba.ppu_advance(c);
            timer_acc += c;
            if timer_acc >= 64 { gba.tick_timers(timer_acc); timer_acc = 0; }
            if gba.read16(0x04000000) != 0 {
                eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", i, gba.pc(), gba.read16(0x04000000));
                return;
            }
        }
        eprintln!("DISPCNT not set within 50M steps. pc={:08x}", gba.pc());
    }
}
