use gba_emu::*;
use std::fs;
use std::process::Command;

#[test]
#[ignore]
fn anguna_compare_steps_oracle() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run 4 frames with step-by-step
        let mut steps = 0u64;
        let mut frames = 0usize;
        let mut last_vcount = 0u16;
        while frames < 4 {
            let vcount = gba.read16(0x04000006);
            if vcount == 0 && last_vcount == 227 { frames += 1; }
            last_vcount = vcount;
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            steps += 1;
        }
        eprintln!("our steps to frame 4: {}", steps);
        // run oracle and get audio pairs count (each pair ~2 samples = 1 step?)
        let out = Command::new("oracle")
            .args(&["run", "dev-roms/anguna.gba", "4"])
            .output()
            .unwrap();
        eprintln!("oracle: {}", String::from_utf8_lossy(&out.stdout));
    }
}
