use gba_emu::*;
use std::fs;
use std::process::Command;

#[test]
#[ignore]
fn oracle_session_check() {
    unsafe {
        // Start oracle session, run a few frames, dump state
        let out = Command::new("oracle")
            .args(&["session", "start", "dev-roms/anguna.gba"])
            .output()
            .expect("oracle failed");
        let id = String::from_utf8_lossy(&out.stdout);
        let id = id.trim();
        eprintln!("oracle session id: {}", id);
        // run 5 frames
        Command::new("oracle").args(&["session", "run-frame", id, "5"]).output().unwrap();
        let info = Command::new("oracle").args(&["session", "info", id]).output().unwrap();
        eprintln!("oracle info: {}", String::from_utf8_lossy(&info.stdout));
    }
}
