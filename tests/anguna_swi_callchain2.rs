use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_swi_callchain2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08013260 { break; }
            gba.step_cpu();
            step += 1;
            if step > 2_000_000 { panic!("never reached 08013260"); }
        }
        // step 2000 times but only print unique PCs and SP/LR changes
        let mut last_pc = 0u32;
        let mut repeats = 0u32;
        for i in 0..1200 {
            let pc = gba.pc();
            if pc == last_pc { repeats += 1; } else {
                if repeats > 0 { eprintln!("  ... repeated {} times", repeats); }
                repeats = 0;
                let sp = gba.reg(13);
                let lr = gba.reg(14);
                let opcode = if gba.is_thumb() { gba.read16(pc) as u32 } else { gba.read32(pc) };
                eprintln!("{}: pc={:08x} thumb={} sp={:08x} lr={:08x} op={:08x}", i, pc, gba.is_thumb(), sp, lr, opcode);
            }
            last_pc = pc;
            gba.step_cpu();
            step += 1;
            if pc == 0x080133bc { eprintln!("SWI reached"); break; }
        }
    }
}
