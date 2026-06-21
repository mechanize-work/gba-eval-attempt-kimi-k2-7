use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_dispcnt() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        let mut dispcnt_writes = 0usize;
        for _ in 0..10_000_000 {
            let pc = gba.pc();
            let old = gba.read16(0x04000000);
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            let new = gba.read16(0x04000000);
            if new != old {
                dispcnt_writes += 1;
                eprintln!("step {} pc={:08x} DISPCNT {:04x} -> {:04x}", step, pc, old, new);
                if dispcnt_writes >= 20 { break; }
            }
            step += 1;
        }
    }
}
