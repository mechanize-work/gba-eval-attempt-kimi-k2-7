use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_step_count() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut steps = 0u64;
        let mut frames = 0usize;
        let mut last_vcount = 0u16;
        while frames < 4 {
            let vcount = gba.read16(0x04000006);
            if vcount == 0 && last_vcount == 227 { frames += 1; }
            last_vcount = vcount;
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            steps += 1;
            if steps > 10_000_000 { eprintln!("timeout"); break; }
        }
        eprintln!("our steps to frame 4: {}", steps);
        eprintln!("pc={:08x} dispcnt={:04x} pal0={:04x}", gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
