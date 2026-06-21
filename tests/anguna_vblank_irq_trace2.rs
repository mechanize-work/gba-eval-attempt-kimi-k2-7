use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_vblank_irq_trace2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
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
        // run 10 VBlank IRQ cycles and see if game makes progress
        let mut irq_count = 0usize;
        let mut last_pc = 0u32;
        let mut stuck = 0u32;
        for i in 0..2_000_000 {
            let pc = gba.pc();
            if pc == 0x00000018 {
                irq_count += 1;
                if irq_count <= 5 {
                    eprintln!("IRQ {} at step+{} pc after={:08x} lr={:08x}", irq_count, i, gba.reg(15), gba.reg(14));
                }
            }
            if pc == last_pc { stuck += 1; if stuck > 10000 { eprintln!("stuck at pc={:08x} irq_count={}", pc, irq_count); break; } }
            else { stuck = 0; last_pc = pc; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
        eprintln!("irq_count={} final pc={:08x} dispcnt={:04x} pal0={:04x}", irq_count, gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
    }
}
