use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until return from init to 00186
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 10_000_000 { panic!("timeout"); }
        }
        eprintln!("init returned at step {} pc={:08x}", step, gba.pc());
        // now run 1 frame with emu_run_frame
        emu_run_frame();
        eprintln!("after 1 frame pc={:08x} dispcnt={:04x} pal0={:04x}",
            gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        // run until pc outside crt0 using emu_run_frame
        for f in 0..20 {
            emu_run_frame();
            let pc = gba.pc();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                f, pc, gba.read16(0x04000000), gba.read16(0x05000000));
            if pc < 0x08000000 || pc > 0x08000200 { break; }
        }
    }
}
