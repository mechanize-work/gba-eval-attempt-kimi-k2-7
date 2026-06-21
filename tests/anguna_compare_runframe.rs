use gba_emu::*;
use std::fs;
use std::process::Command;

#[test]
#[ignore]
fn anguna_compare_runframe() {
    unsafe {
        // Run oracle for 4 frames and dump state info
        let out = Command::new("oracle")
            .args(&["run", "dev-roms/anguna.gba", "4", "--dump-frames", "/tmp/oracle_frames"])
            .output()
            .unwrap();
        eprintln!("oracle run: {}", String::from_utf8_lossy(&out.stdout));
        eprintln!("oracle err: {}", String::from_utf8_lossy(&out.stderr));
    }
}
