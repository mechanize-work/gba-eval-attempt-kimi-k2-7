use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main15() {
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
        // Exact run_frame but call ppu_advance(1) per cycle and tick_timers each c
        let mut cpu_acc = 0u64;
        let mut tacc = 0u32;
        while cpu_acc < 280_896 {
            let c = gba.step_cpu();
            for _ in 0..c { gba.ppu_advance(1); gba.tick_timers(1); }
            cpu_acc += c as u64;
            tacc += c;
        }
        eprintln!("after frame pc={:08x} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
