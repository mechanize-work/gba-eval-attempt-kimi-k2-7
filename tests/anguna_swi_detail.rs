use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_swi_detail() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x080133bc { break; }
            gba.step_cpu();
            step += 1;
            if step > 2_000_000 { panic!("never reached SWI"); }
        }
        eprintln!("before SWI step={} pc={:08x} sp={:08x} lr={:08x}", step, gba.pc(), gba.reg(13), gba.reg(14));
        for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
        eprintln!();
        // dump src/dst/len from registers
        let src = gba.reg(0);
        let dst = gba.reg(1);
        let len_mode = gba.reg(2);
        eprintln!("swi r0={:08x} r1={:08x} r2={:08x}", src, dst, len_mode);
        eprintln!("src bytes: {:08x} {:08x} {:08x} {:08x}", gba.read32(src), gba.read32(src+4), gba.read32(src+8), gba.read32(src+12));
        eprintln!("dst before: {:08x} {:08x} {:08x} {:08x}", gba.read32(dst), gba.read32(dst+4), gba.read32(dst+8), gba.read32(dst+12));
    }
}
