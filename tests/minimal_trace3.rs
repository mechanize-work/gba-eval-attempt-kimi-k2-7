use gba_emu::*;

#[test]
#[ignore]
fn minimal_mode3_trace3() {
    unsafe {
        emu_init();
        let buf = emu_rom_buffer();
        let mut rom = vec![0u8; 0x1000];
        rom[0..4].copy_from_slice(&0xEA00002Eu32.to_le_bytes());
        let code_addr = 0xC0usize;
        let mut write = |a: usize, v: u32| rom[a..a+4].copy_from_slice(&v.to_le_bytes());
        write(code_addr,     0xE59F0014);
        write(code_addr+4,   0xE59F1014);
        write(code_addr+8,   0xE5801000);
        write(code_addr+12,  0xE59F2010);
        write(code_addr+16,  0xE59F3010);
        write(code_addr+20, 0xE1C230B0);
        write(code_addr+24, 0xEAFFFFFE);
        write(code_addr+28, 0x04000000);
        write(code_addr+32, 0x00000403);
        write(code_addr+36, 0x06000000);
        write(code_addr+40, 0x0000001F);
        std::ptr::copy_nonoverlapping(rom.as_ptr(), buf, rom.len());
        emu_load_rom(rom.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..23 { gba.step_cpu(); }
        let pc = gba.pc();
        let opcode = gba.read32(pc);
        eprintln!("step at pc={:08x} opcode={:08x}", pc, opcode);
        eprintln!("r2={:08x} r3={:08x}", gba.reg(2), gba.reg(3));
        let before_io0 = gba.read16(0x04000000);
        let before_vram0 = gba.read16(0x06000000);
        eprintln!("before io0={:04x} vram0={:04x}", before_io0, before_vram0);
        gba.step_cpu();
        let after_io0 = gba.read16(0x04000000);
        let after_vram0 = gba.read16(0x06000000);
        eprintln!("after step_cpu io0={:04x} vram0={:04x}", after_io0, after_vram0);
        eprintln!("pc_after={:08x}", gba.pc());
    }
}
