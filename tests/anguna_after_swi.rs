use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_after_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        // run until SWI
        loop {
            if gba.pc() == 0x080133bc { break; }
            gba.step_cpu();
            step += 1;
            if step > 2_000_000 { panic!("never reached SWI"); }
        }
        eprintln!("before SWI step={} pc={:08x} sp={:08x} lr={:08x}", step, gba.pc(), gba.reg(13), gba.reg(14));
        // single step through SWI and next function
        for i in 0..200 {
            let pc = gba.pc();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let opcode = if gba.is_thumb() { gba.read16(pc) as u32 } else { gba.read32(pc) };
            eprintln!("{}: pc={:08x} thumb={} sp={:08x} lr={:08x} opcode={:08x}", i, pc, gba.is_thumb(), sp, lr, opcode);
            if i > 80 && (pc == 0 || pc == 0x080000c0 || pc == 0x08000190) { break; }
            gba.step_cpu();
            step += 1;
        }
    }
}
