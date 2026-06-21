use gba_emu::*;
use std::fs;
use std::process::Command;

#[test]
#[ignore]
fn anguna_compare_swi() {
    // Run oracle and dump state at SWI 0x0c
    let out = Command::new("oracle")
        .args(&["trace", "dev-roms/anguna.gba", "--until", "0x080133bc", "--dump-state", "/tmp/oracle_state.json"])
        .output()
        .expect("oracle failed");
    eprintln!("oracle: {}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() {
        panic!("oracle trace failed: {}", String::from_utf8_lossy(&out.stdout));
    }
    let state_bytes = fs::read("/tmp/oracle_state.json").unwrap_or_default();
    let state = String::from_utf8_lossy(&state_bytes);
    eprintln!("oracle state: {}", state);
}
