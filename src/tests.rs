#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_bios_branch_and_rom_load() {
        unsafe {
            emu_init();
            let rom = &mut ROM_BUF;
            rom.resize(4,0);
            rom[0..4].copy_from_slice(&[0x2e,0x00,0x00,0xea]);
            ROM_LEN = 4;
            emu_reset();
            let gba = GBA.as_mut().unwrap();
            println!("start pc={:08x} cpsr={:08x} mode={}", gba.regs[15], gba.cpsr, gba.mode());
            for i in 0..80 {
                let old_pc = gba.regs[15];
                gba.step_cpu();
                println!("{:02} pc={:08x} -> pc={:08x} lr={:08x} cpsr={:08x} thumb={}", i, old_pc, gba.regs[15], gba.regs[14], gba.cpsr, gba.thumb);
            }
        }
    }
}
