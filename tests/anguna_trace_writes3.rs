use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut prev_io = [0u8; 0x80];
        let mut step = 0u64;
        let mut printed = 0usize;
        for _ in 0..2_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            for a in 0..0x80 { prev_io[a] = gba.read8(0x04000000 + a as u32); }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..0x80 {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    eprintln!("step {} pc={:08x} thumb={} IO[{:02x}] {:02x} -> {:02x}", step, pc, thumb, a, prev_io[a], new);
                    printed += 1;
                    if printed >= 100 { return; }
                }
            }
            step += 1;
        }
    }
}
