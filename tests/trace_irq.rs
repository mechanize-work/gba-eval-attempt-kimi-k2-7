use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_irq() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..50 { gba.run_frame(); }
        // now step CPU while logging every IRQ entry/exit and any writes to IF/IME/IE
        for i in 0..200 {
            let pc = gba.pc();
            let mode = gba.mode();
            let lr = gba.reg(14);
            let ie = gba.read16(0x04000200);
            let if_ = gba.read16(0x04000202);
            let ime = gba.read16(0x04000208);
            gba.step_cpu();
            let npc = gba.pc();
            if pc == 0x18 || npc == 0x18 || (pc < 0x20 && pc != npc) || (pc >= 0x03000ef8 && pc <= 0x03000fc0) {
                eprintln!("{:4} pc={:08x} mode={} lr={:08x} ie={:04x} if={:04x} ime={:04x} -> npc={:08x}",
                    i, pc, mode, lr, ie, if_, ime, npc);
            }
        }
    }
}
