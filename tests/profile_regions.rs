use gba_emu::*;
use std::fs;
use std::collections::HashMap;

#[test]
#[ignore]
fn profile_one_frame() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // skip to where memset loop is active
        for _ in 0..225_915 { gba.step_cpu(); }
        let mut cycles = 0u64;
        let mut map: HashMap<u32,u64> = HashMap::new();
        let start = gba.cycles();
        let target = start + 280_896;
        while gba.cycles() < target {
            let pc = gba.pc();
            let c = gba.step_cpu();
            *map.entry(pc & 0xFF000000).or_insert(0) += c as u64;
            cycles += c as u64;
        }
        for (k,v) in map.iter() { eprintln!("region {:08x}: {} cycles ({:.1}%)", k, v, *v as f64/cycles as f64*100.0); }
    }
}
