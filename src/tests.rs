#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_thumb_lsl() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(64,0);
            rom[8..12].copy_from_slice(&[0x01,0x00,0x8f,0xe2]); // E28F0001
            rom[12..16].copy_from_slice(&[0x10,0xff,0x2f,0xe1]);
            rom[0x10..0x12].copy_from_slice(&[0x02,0x48]); // LDR R0,[PC,#8]
            rom[0x12..0x14].copy_from_slice(&[0x40,0x01]); // LSLS R0,R0,#5
            rom[0x1c..0x20].copy_from_slice(&[0x09,0x01,0x00,0x00]);
            ROM_LEN = 64;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            gba.regs[15] = 0x08000008;
            gba.step_cpu();
            gba.step_cpu();
            let pc = gba.regs[15];
            let op = gba.read16(pc);
            println!("opcode at pc=0x{:08x}: {:04x}", pc, op);
            gba.step_cpu();
            println!("after ldr r0={:08x}", gba.regs[0]);
        }
    }
}
