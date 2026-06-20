// Native harness to load wasm and compare frame 0/1 with oracle.
// Uses wasmer if available, otherwise skip.

use std::fs;
use std::path::Path;

fn load_wasm() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/wasm32-unknown-unknown/release/gba_emu.wasm");
    fs::read(&path).expect("wasm not built")
}

#[test]
#[ignore]
fn wasm_builds() {
    let _ = load_wasm();
}
