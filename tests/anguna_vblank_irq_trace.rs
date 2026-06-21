use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblank_irq_trace() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        // run until first SWI 05
        loop {
            let pc = gba.pc();
            let op = gba.read16(pc);
            if gba.is_thumb() && (op & 0xff00) == 0xdf00 && (op & 0xff) == 0x05 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("no swi 05"); }
        }
        // run until VBlank IRQ fires (pc becomes 0x18) or timeout
        for i in 0..500_000 {
            let pc = gba.pc();
            if pc == 0x00000018 {
                eprintln!("IRQ at step+{} lr={:08x} cpsr={:08x}", i, gba.reg(14), gba.read32(0) /* not cpsr */);
                for r in 0..16 { eprint!(" r{}={:08x}", r, gba.reg(r)); }
                eprintln!();
                break;
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            if i == 499_999 { eprintln!("no IRQ, pc={:08x}", gba.pc()); }
        }
    }
}
