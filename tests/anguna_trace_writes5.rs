use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes5() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until 08000186
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached"); }
        }
        // continue running, tracking all I/O writes and any palette/VRAM writes
        let mut prev_io = [0u8; 0x300];
        let mut prev_pal = [0u8; 0x400];
        for a in 0..prev_io.len() { prev_io[a] = gba.read8(0x04000000 + a as u32); }
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        let mut count = 0usize;
        loop {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            count += 1;
            for a in 0..prev_io.len() {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    eprintln!("IO[{:03x}] {:02x} -> {:02x} at pc={:08x}", a, prev_io[a], new, pc);
                    prev_io[a] = new;
                }
            }
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] {
                    eprintln!("PAL[{:03x}] {:02x} -> {:02x} at pc={:08x}", a, prev_pal[a], new, pc);
                    prev_pal[a] = new;
                }
            }
            if count > 5_000_000 { eprintln!("timeout pc={:08x}", gba.pc()); break; }
        }
    }
}
