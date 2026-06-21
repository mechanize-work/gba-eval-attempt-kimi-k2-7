use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_boot5() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", step, gba.pc(), gba.read16(0x04000000));
        // snapshot palette
        let mut prev_pal = [0u8; 0x400];
        for a in 0..prev_pal.len() { prev_pal[a] = gba.read8(0x05000000 + a as u32); }
        let mut found = false;
        for _ in 0..1_000_000 {
            let pc = gba.pc();
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            for a in 0..prev_pal.len() {
                let new = gba.read8(0x05000000 + a as u32);
                if new != prev_pal[a] {
                    if !found { eprintln!("first PAL change at pc={:08x} vc={}", pc, gba.read16(0x04000006)); found = true; }
                    eprintln!("  PAL[{:03x}] {:02x}->{:02x}", a, prev_pal[a], new);
                    prev_pal[a] = new;
                    if a > 16 { return; }
                }
            }
        }
        eprintln!("no pal change");
    }
}
