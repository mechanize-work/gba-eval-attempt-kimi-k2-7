use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn dump_irq_handler() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run up to frame 100 to let ROM install handler
        for _ in 0..100 { gba.run_frame(); }
        eprintln!("handler addr at 03FFFFFC: {:08x}", gba.read32(0x03fffffc));
        eprintln!("IE  = {:04x}", gba.read16(0x04000200));
        eprintln!("IF  = {:04x}", gba.read16(0x04000202));
        eprintln!("IME = {:04x}", gba.read16(0x04000208));
        eprintln!("HALTCNT = {:02x}", gba.read8(0x04000301));
        // dump IWRAM around handler and SP
        for a in (0x03000ef0..=0x03000f40).step_by(4) {
            eprintln!("{:08x}: {:08x}", a, gba.read32(a));
        }
        // dump top of stack
        eprintln!("SP={:08x}", gba.reg(13));
        let sp = gba.reg(13);
        for a in (sp..sp+64).step_by(4) {
            eprintln!("stack {:08x}: {:08x}", a, gba.read32(a));
        }
        // dump ROM entry area
        eprintln!("ROM entry first words:");
        for a in (0x08000000..=0x08000040).step_by(4) {
            eprintln!("{:08x}: {:08x}", a, gba.read32(a));
        }
    }
}
