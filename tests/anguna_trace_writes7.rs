use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes7() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000180 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // run until return to 08000186
        let mut count = 0usize;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            count += 1;
            if count > 10000 { panic!("never returned"); }
        }
        // now run until something interesting: I/O write, palette write, VRAM write, or timeout
        let mut prev_io = [0u8; 0x300];
        let mut prev_pal = [0u8; 0x400];
        let mut prev_vram = [0u8; 0x20];
        let mut prev_iwram = [0u8; 0x20];
        let mut prev_ewram = [0u8; 0x20];
        for a in 0..prev_io.len() { prev_io[a] = gba.read8(0x04000000 + a as u32); }
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        for a in 0..prev_vram.len() { prev_vram[a] = gba.read8(0x06000000 + a as u32); }
        for a in 0..prev_iwram.len() { prev_iwram[a] = gba.read8(0x03000000 + a as u32); }
        for a in 0..prev_ewram.len() { prev_ewram[a] = gba.read8(0x02000000 + a as u32); }
        let mut found = false;
        for step in 0..50_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            for a in 0..prev_io.len() {
                let new = gba.read8(0x04000000 + a as u32);
                if new != prev_io[a] {
                    if !found { eprintln!("first IO write step={} pc={:08x} IO[{:03x}] {:02x}->{:02x}", step, pc, a, prev_io[a], new); found = true; }
                    prev_io[a] = new;
                }
            }
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] {
                    if !found { eprintln!("first PAL write step={} pc={:08x} PAL[{:03x}] {:02x}->{:02x}", step, pc, a, prev_pal[a], new); found = true; }
                    prev_pal[a] = new;
                }
            }
            for a in 0..prev_vram.len() {
                let new = gba.read8(0x06000000 + a as u32);
                if new != prev_vram[a] {
                    if !found { eprintln!("first VRAM write step={} pc={:08x} VRAM[{:03x}] {:02x}->{:02x}", step, pc, a, prev_vram[a], new); found = true; }
                    prev_vram[a] = new;
                }
            }
            for a in 0..prev_iwram.len() {
                let new = gba.read8(0x03000000 + a as u32);
                if new != prev_iwram[a] {
                    if !found { eprintln!("first IWRAM write step={} pc={:08x} IWRAM[{:03x}] {:02x}->{:02x}", step, pc, a, prev_iwram[a], new); found = true; }
                    prev_iwram[a] = new;
                }
            }
            for a in 0..prev_ewram.len() {
                let new = gba.read8(0x02000000 + a as u32);
                if new != prev_ewram[a] {
                    if !found { eprintln!("first EWRAM write step={} pc={:08x} EWRAM[{:03x}] {:02x}->{:02x}", step, pc, a, prev_ewram[a], new); found = true; }
                    prev_ewram[a] = new;
                }
            }
            if found { break; }
        }
        if !found { eprintln!("no writes found in 50M steps, pc={:08x}", gba.pc()); }
    }
}
