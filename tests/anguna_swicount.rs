use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_swicount() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut swis = [0u32; 256];
        let mut step = 0u64;
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        for _ in 0..4_000_000 {
            let pc = gba.pc();
            if pc == last_pc { stuck += 1; if stuck > 10000 { eprintln!("stuck at pc={:08x}", pc); break; } }
            else { stuck = 0; last_pc = pc; }
            if gba.is_thumb() {
                let op = gba.read16(pc);
                if (op & 0xff00) == 0xdf00 { swis[(op & 0xff) as usize] += 1; }
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
        }
        for (i, c) in swis.iter().enumerate() { if *c > 0 { eprintln!("SWI 0x{:02x}: {}", i, c); } }
    }
}
