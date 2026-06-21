use gba_emu::*;
use std::fs;
use std::collections::HashMap;

#[test]
#[ignore]
fn top_pcs_after_bl() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..225_026 { gba.step_cpu(); }
        let mut map: HashMap<u32,u64> = HashMap::new();
        for _ in 0..1_000_000 {
            let pc = gba.pc();
            gba.step_cpu();
            *map.entry(pc).or_insert(0) += 1;
        }
        let mut v: Vec<_> = map.iter().collect();
        v.sort_by(|a,b| b.1.cmp(a.1));
        for (pc,c) in v.iter().take(20) {
            eprintln!("{:08x}: {}", pc, c);
        }
    }
}
