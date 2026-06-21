use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_main4() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        // Run frames and dump pc every 50000 cycles within frame 0
        for f in 0..3 {
            let mut cyc = 0u64;
            while cyc < 280_896 {
                let gba = GBA.as_mut().unwrap();
                let c = gba.step_cpu();
                cyc += c as u64;
                gba.ppu_advance(c);
                if cyc % 50000 == 0 { eprintln!("f{} cyc={} pc={:08x} dispcnt={:04x}", f, cyc, gba.pc(), gba.read16(0x04000000)); }
            }
            eprintln!("end frame {} pc={:08x} dispcnt={:04x} pal0={:04x}",
                f, GBA.as_mut().unwrap().pc(), GBA.as_mut().unwrap().read16(0x04000000), GBA.as_mut().unwrap().read16(0x05000000));
        }
    }
}
