use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_init_deep() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("never reached"); }
        }
        let mut last_pc = 0u32;
        for i in 0..5000 {
            let pc = gba.pc();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let op = gba.read16(pc);
            let region = if pc < 0x08000000 { pc & 0x1f } else { pc };
            if pc < 0x08000000 || pc > 0x09000000 || (i < 300) {
                eprintln!("{}: pc={:08x} sp={:08x} lr={:08x} op={:04x}", i, region, sp, lr, op);
            }
            if pc == 0x08000186 { eprintln!("returned to crt0 at {}", i); break; }
            if pc == last_pc && i > 1000 { eprintln!("stuck at pc={:08x}", pc); break; }
            last_pc = pc;
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("final pc={:08x} sp={:08x} lr={:08x}", gba.pc(), gba.reg(13), gba.reg(14));
    }
}
