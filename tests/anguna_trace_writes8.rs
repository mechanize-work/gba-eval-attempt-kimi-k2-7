use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes8() {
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
        // Track all writes to IO, PAL, VRAM for next 50M steps
        let mut prev_io = [0u8; 0x300];
        let mut prev_pal = [0u8; 0x400];
        let mut prev_vram = [0u8; 0x1000];
        for a in 0..prev_io.len() { prev_io[a] = gba.read8(0x04000000 + a as u32); }
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        for a in 0..prev_vram.len() { prev_vram[a] = gba.read8(0x06000000 + a as u32); }
        let mut io_writes = 0usize;
        let mut pal_writes = 0usize;
        let mut vram_writes = 0usize;
        for _ in 0..50_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..prev_io.len() {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    io_writes += 1;
                    if io_writes <= 30 { eprintln!("IO[{:03x}] {:02x}->{:02x} pc={:08x}", a, prev_io[a], new, pc); }
                    prev_io[a] = new;
                }
            }
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] {
                    pal_writes += 1;
                    if pal_writes <= 30 { eprintln!("PAL[{:03x}] {:02x}->{:02x} pc={:08x}", a, prev_pal[a], new, pc); }
                    prev_pal[a] = new;
                }
            }
            for a in 0..prev_vram.len() {
                let new = gba.read8(0x06000000 + a as u32);
                if new != prev_vram[a] {
                    vram_writes += 1;
                    if vram_writes <= 30 { eprintln!("VRAM[{:04x}] {:02x}->{:02x} pc={:08x}", a, prev_vram[a], new, pc); }
                    prev_vram[a] = new;
                }
            }
            if io_writes >= 100 && pal_writes >= 10 && vram_writes >= 10 { break; }
        }
        eprintln!("totals: io={} pal={} vram={} pc={:08x}", io_writes, pal_writes, vram_writes, gba.pc());
    }
}
