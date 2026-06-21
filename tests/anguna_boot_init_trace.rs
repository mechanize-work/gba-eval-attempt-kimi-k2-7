use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_boot_init_trace() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // step from reset to 08000186 then trace first init function call
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x08000186 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        eprintln!("at 08000186 step={} r0={:08x} r1={:08x} r2={:08x}", step, gba.reg(0), gba.reg(1), gba.reg(2));
        // run until after first BL returns
        let mut depth = 0i32;
        for i in 0..200 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            let thumb = gba.is_thumb();
            if thumb {
                if (op & 0xf000) == 0xf000 {
                    let h = (op >> 11) & 1;
                    if h == 0 { depth += 1; }
                } else if (op & 0xff00) == 0xbd00 && ((op >> 8) & 1) != 0 {
                    depth -= 1;
                }
            }
            eprintln!("{}: pc={:08x} op={:04x} depth={} r0={:08x} r1={:08x} r2={:08x}",
                i, pc, op, depth, gba.reg(0), gba.reg(1), gba.reg(2));
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            if i > 5 && depth == 0 { eprintln!("returned"); break; }
        }
    }
}
