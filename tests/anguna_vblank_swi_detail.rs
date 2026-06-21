use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblank_swi_detail() {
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
        eprintln!("first SWI 05 at step {} pc={:08x} dispstat={:04x} ie={:04x} if={:04x} IME={:04x}",
            step, gba.pc(), gba.read16(0x04000004), gba.read16(0x04000200), gba.read16(0x04000202), gba.read16(0x04000208));
        // single step SWI 05 and observe what happens
        for i in 0..20 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            eprintln!("{}: pc={:08x} op={:04x} halted? (not visible) dispstat={:04x} vcount={} if={:04x}",
                i, pc, op, gba.read16(0x04000004), gba.read16(0x04000006), gba.read16(0x04000202));
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
    }
}
