use gba_emu::*;
use std::fs;
use std::process::Command;
use std::io::Read;

#[test]
#[ignore]
fn anguna_session_compare() {
    unsafe {
        // Start oracle session
        let out = Command::new("oracle")
            .args(&["session", "start", "dev-roms/anguna.gba"])
            .output().unwrap();
        let id = String::from_utf8_lossy(&out.stdout);
        let id = id.trim();
        // crude parse: {"id": "...", ...}
        let id_field = id.split("\"id\":\"").nth(1).unwrap();
        let id = id_field.split("\"").next().unwrap();
        eprintln!("session id={}", id);
        // Run 4 frames
        Command::new("oracle").args(&["session", "run-frame", id, "4"]).output().unwrap();
        // Get framebuffer (binary stdout, not captured by output? use spawn)
        let mut fb_proc = Command::new("oracle")
            .args(&["session", "framebuffer", id])
            .stdout(std::process::Stdio::piped())
            .spawn().unwrap();
        let mut oracle_fb = Vec::new();
        fb_proc.stdout.take().unwrap().read_to_end(&mut oracle_fb).unwrap();
        fb_proc.wait().unwrap();
        // Run our emulator 4 frames
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        for _ in 0..4 { emu_run_frame(); }
        let my_fb = std::slice::from_raw_parts(emu_framebuffer() as *const u8, 240*160*4);
        // Compare
        let mut diff = 0usize;
        for i in 0..oracle_fb.len() {
            if oracle_fb[i] != my_fb[i] { diff += 1; if diff <= 10 { eprintln!("byte {} oracle={:02x} mine={:02x}", i, oracle_fb[i], my_fb[i]); } }
        }
        eprintln!("diff bytes {} / {}", diff, oracle_fb.len());
    }
}
