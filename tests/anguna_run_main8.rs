use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main8() {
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
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("timeout"); }
        }
        // Replicate run_frame exactly
        let target_cycles: u64 = 280_896;
        let mut cpu_cycles_acc = 0u64;
        let mut timer_cycles_acc = 0u32;
        while cpu_cycles_acc < target_cycles {
            let c = gba.step_cpu();
            cpu_cycles_acc += c as u64;
            gba.ppu_advance(c);
            timer_cycles_acc += c;
            if timer_cycles_acc >= 64 {
                gba.tick_timers(timer_cycles_acc);
                timer_cycles_acc = 0;
            }
        }
        if timer_cycles_acc > 0 { gba.tick_timers(timer_cycles_acc); }
        eprintln!("after 1 run_frame pc={:08x} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
