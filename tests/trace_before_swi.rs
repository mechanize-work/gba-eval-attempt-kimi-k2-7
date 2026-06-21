use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_before_swi() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for i in 0..226_200 {
            let pc = gba.pc();
            let op = gba.read16(pc);
            if (op & 0xFF00) == 0xdf00 {
                eprintln!("SWI at step {} pc={:08x} op={:04x}", i, pc, op);
                eprintln!("context: r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
                for j in 0..20 {
                    let pc = gba.pc();
                    gba.step_cpu();
                    eprintln!("  +{} pc={:08x} -> {:08x}", j, pc, gba.pc());
                }
                return;
            }
            gba.step_cpu();
        }
    }
}
