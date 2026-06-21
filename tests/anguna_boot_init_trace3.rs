use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_init_trace3() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        // Run 200 instructions, print all PCs and ops
        for i in 0..200 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            let thumb = gba.is_thumb();
            if i < 50 || (pc >= 0x080137c0 && pc < 0x08013800) || (pc >= 0x08008000 && pc < 0x08009000) {
                eprintln!("{}: pc={:08x} op={:04x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} sp={:08x} lr={:08x}",
                    i, pc, op, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3), gba.reg(13), gba.reg(14));
            }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
    }
}
