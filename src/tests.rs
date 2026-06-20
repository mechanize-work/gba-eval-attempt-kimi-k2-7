#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_trace_to_bx() {
        unsafe {
            emu_init();
            let rom = include_bytes!("../dev-roms/anguna.gba");
            let len = rom.len();
            ROM_BUF.resize(len, 0);
            ROM_BUF.copy_from_slice(rom);
            ROM_LEN = len;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            for i in 0..35 {
                let old = gba.regs[15];
                let mode = gba.cpsr & 0x1f;
                let spsr = if mode == 0x11 { gba.spsr_fiq } else if mode == 0x12 { gba.spsr_irq } else if mode == 0x13 { gba.spsr_svc } else if mode == 0x17 { gba.spsr_abt } else if mode == 0x1b { gba.spsr_und } else { 0 };
                gba.step_cpu();
                println!("{:03} {:08x} -> {:08x} r0={:08x} cpsr={:08x} spsr_svc={:08x} thumb={}", i, old, gba.regs[15], gba.regs[0], gba.cpsr, gba.spsr_svc, gba.thumb);
            }
        }
    }
}
