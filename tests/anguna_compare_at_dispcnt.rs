use gba_emu::*;
use std::fs;
use std::process::Command;

#[test]
#[ignore]
fn anguna_compare_at_dispcnt() {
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
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("Our DISPCNT set at step {} pc={:08x} dispcnt={:04x}", step, gba.pc(), gba.read16(0x04000000));
        // run oracle until frame 4 (when it has content) and compare our state
        let out = Command::new("oracle")
            .args(&["session", "start", "dev-roms/anguna.gba"])
            .output()
            .unwrap();
        let id = String::from_utf8_lossy(&out.stdout);
        let sid = id.split("\"").nth(3).unwrap_or(id.trim());
        Command::new("oracle").args(&["session", "run-frame", sid, "4"]).output().unwrap();
        let info = Command::new("oracle").args(&["session", "info", sid]).output().unwrap();
        eprintln!("oracle info: {}", String::from_utf8_lossy(&info.stdout));
        Command::new("oracle").args(&["session", "end", sid]).output().unwrap();
    }
}
