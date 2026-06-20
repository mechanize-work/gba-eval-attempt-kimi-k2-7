use gba_emu::*;
use std::collections::BTreeMap;
use std::fs;

#[test]
#[ignore]
fn trace_anguna_pcs() {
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
            *counts.entry(pc).or_insert(0) += 1;
            gba.step_cpu();
            step += 1;
            if step % 10_000_000 == 0 {
                eprintln!("step {}M pc={:08x} dispcnt={:04x}", step/1_000_000, gba.pc(), gba.read16(0x04000000));
            }
            if step >= 50_000_000 {
                break;
            }
        }
        let mut v: Vec<_> = counts.iter().collect();
        v.sort_by(|a,b| b.1.cmp(a.1));
        eprintln!("Top PCs after {} steps:", step);
        for (pc, c) in v.iter().take(30) {
            eprintln!("  pc={:08x}: {}", pc, c);
        }
    }
}
