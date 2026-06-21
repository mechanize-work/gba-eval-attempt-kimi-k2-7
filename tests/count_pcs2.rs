use gba_emu::*;
use std::fs;
use std::collections::HashMap;

#[test]
#[ignore]
fn count_pcs2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut counts: HashMap<u32,u64> = HashMap::new();
        for _ in 0..1_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            if pc >= 0x08000000 && pc < 0x08001000 {
                *counts.entry(pc).or_insert(0) += 1;
            }
        }
        let mut v: Vec<_> = counts.iter().collect();
        v.sort_by(|a,b| b.1.cmp(a.1));
        for (pc,c) in v.iter().take(20) {
            eprintln!("{:08x}: {}", pc, c);
        }
    }
}
