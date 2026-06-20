use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_sp() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut total = 0usize;
        let mut prev_mode = gba.mode();
        let mut prev_sp = gba.reg(13);
        let mut prev_pc = gba.pc();
        for f in 0..2 {
            for _ in 0..(280_896*2) {
                let pc = gba.pc();
                let mode = gba.mode();
                let sp = gba.reg(13);
                if (pc >= 0x080000e0 && pc <= 0x08000120) || (pc >= 0x03007f00 && pc <= 0x03007ff0) || mode != prev_mode || sp != prev_sp {
                    eprintln!("step {} pc={:08x} mode={} sp={:08x} (prev pc={:08x})", total, pc, mode, sp, prev_pc);
                }
                prev_mode = mode; prev_sp = sp; prev_pc = pc;
                if pc == 0x18 {
                    eprintln!("-- IRQ taken --");
                }
                gba.step_cpu();
                gba.ppu_advance(1);
                gba.tick_timers(1);
                total += 1;
            }
        }
    }
}
