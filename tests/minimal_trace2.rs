use gba_emu::*;

#[test]
#[ignore]
fn minimal_mode3_trace2() {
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
        write(code_addr+20,  0xE1C230B0);
        write(code_addr+24,  0xEAFFFFFE);
        write(code_addr+28,  0x04000000);
        write(code_addr+32,  0x00000403);
        write(code_addr+36,  0x06000000);
        write(code_addr+40,  0x0000001F);
        std::ptr::copy_nonoverlapping(rom.as_ptr(), buf, rom.len());
        emu_load_rom(rom.len() as i32);
        let gba = GBA.as_mut().unwrap();
        for _ in 0..21 { gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1); }
        eprintln!("BEFORE step 21");
        let regs: [u32;16] = std::array::from_fn(|i| gba.reg(i));
        eprintln!("regs={:08x?}", regs);
        for s in 21..=25 {
            eprintln!("--- step {} ---", s);
            let pc = gba.pc();
            let opcode = gba.read32(pc);
            eprintln!("pc={:08x} opcode={:08x} thumb={}", pc, opcode, gba.is_thumb());
            let old_io = (0..16).map(|a| gba.read16(0x04000000 + a*2)).collect::<Vec<_>>();
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            let new_io = (0..16).map(|a| gba.read16(0x04000000 + a*2)).collect::<Vec<_>>();
            for a in 0..16 {
                if old_io[a] != new_io[a] {
                    eprintln!("IO {:03x}: {:04x} -> {:04x}", a*2, old_io[a], new_io[a]);
                }
            }
            eprintln!("vram[0]={:04x} pc_after={:08x}", gba.read16(0x06000000), gba.pc());
        }
    }
}
