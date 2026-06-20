use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_bios_irq() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..50 { gba.run_frame(); }
        eprintln!("Before step: IF={:04x} 03007FF8={:08x} 03FFFFFC={:08x}",
            gba.read16(0x04000202), gba.read32(0x03007ff8), gba.read32(0x03fffffc));
        // Step through one interrupt manually and print when PC is in BIOS handler
        for i in 0..100 {
            let pc = gba.pc();
            if pc >= 0x128 && pc <= 0x150 {
                eprintln!("bios step {} pc={:08x} r0={:08x} r1={:08x} r2={:08x} ip={:08x} sp={:08x} 03007FF8={:08x}",
                    i, pc, gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(12), gba.reg(13), gba.read32(0x03007ff8));
            }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
        eprintln!("After step: IF={:04x} 03007FF8={:08x}", gba.read16(0x04000202), gba.read32(0x03007ff8));
    }
}
