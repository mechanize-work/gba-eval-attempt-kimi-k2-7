use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes9() {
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
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // only check I/O, PAL, VRAM every N steps
        let mut prev_io = [0u8; 0x80];
        let mut prev_pal = [0u8; 0x20];
        let mut prev_vram = [0u8; 0x20];
        for a in 0..prev_io.len() { prev_io[a] = gba.read8(0x04000000 + a as u32); }
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        for a in 0..prev_vram.len() { prev_vram[a] = gba.read8(0x06000000 + a as u32); }
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        let mut io_writes = 0usize;
        for step in 0..10_000_000 {
            let pc = gba.pc();
            if pc == last_pc { stuck += 1; if stuck > 1000 { eprintln!("stuck at pc={:08x}", pc); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if step & 0xff == 0 {
                for a in 0..prev_io.len() {
                    let new = gba.read8(0x04000000 + a as u32);
                    if new != prev_io[a] {
                        io_writes += 1;
                        if io_writes <= 50 { eprintln!("IO[{:02x}] {:02x}->{:02x} pc={:08x}", a, prev_io[a], new, pc); }
                        prev_io[a] = new;
                    }
                }
                for a in 0..prev_pal.len() {
                    let new = gba.read8(0x05000000 + a as u32);
                    if new != prev_pal[a] {
                        eprintln!("PAL[{:03x}] {:02x}->{:02x} pc={:08x}", a, prev_pal[a], new, pc);
                        prev_pal[a] = new;
                    }
                }
                for a in 0..prev_vram.len() {
                    let new = gba.read8(0x06000000 + a as u32);
                    if new != prev_vram[a] {
                        eprintln!("VRAM[{:04x}] {:02x}->{:02x} pc={:08x}", a, prev_vram[a], new, pc);
                        prev_vram[a] = new;
                    }
                }
                if io_writes > 0 && gba.read16(0x04000000) != 0 { eprintln!("DISPCNT non-zero after step {}", step); break; }
            }
        }
    }
}
