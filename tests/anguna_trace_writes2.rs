use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // snapshot IO region before each step to detect writes
        let mut prev_io = [0u8; 0x80];
        let mut step = 0u64;
        for _ in 0..50_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            // copy io
            for a in 0..0x80 { prev_io[a] = gba.read8(0x04000000 + a as u32); }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..0x80 {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    eprintln!("step {} pc={:08x} thumb={} IO[{:02x}] {:02x} -> {:02x}", step, pc, thumb, a, prev_io[a], new);
                }
            }
            step += 1;
        }
    }
}
