use gba_emu::*;
use std::collections::BTreeMap;
use std::fs;

#[test]
#[ignore]
fn trace_anguna_regions() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut counts: BTreeMap<u32, u64> = BTreeMap::new();
        let mut step = 0u64;
        loop {
            let pc = gba.pc();
            let region = pc & 0xFF000000;
            let sub = if region == 0x08000000 || region == 0x03000000 { (pc >> 16) & 0xFF } else { 0xFF };
            let key = region | (sub << 16);
            *counts.entry(key).or_insert(0) += 1;
            gba.step_cpu();
            step += 1;
            if step % 100_000 == 0 {
                let current_pc = gba.pc();
                eprintln!("step {}M pc={:08x} thumb={} dispcnt={:04x}",
                    step/1_000_000, current_pc, gba.is_thumb(), gba.read16(0x04000000));
            }
            if step >= 5_000_000 {
                break;
            }
        }
        eprintln!("Region counts after {} steps:", step);
        for (k, v) in counts.iter() {
            eprintln!("  region {:08x}: {}", k, v);
        }
    }
}
