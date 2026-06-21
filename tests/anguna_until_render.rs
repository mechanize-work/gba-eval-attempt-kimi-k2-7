use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_until_render() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until DISPCNT non-zero
        let mut step = 0u64;
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("DISPCNT={:04x} at step {} pc={:08x}", gba.read16(0x04000000), step, gba.pc());
        // now run 500k steps and dump palette/VRAM state
        for _ in 0..500_000 {
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
        eprintln!("after 500k pc={:08x} dispcnt={:04x} pal0={:04x}", gba.pc(), gba.read16(0x04000000), gba.read16(0x05000000));
        // dump first palette entries
        for a in (0x05000000..0x05000020).step_by(2) {
            eprintln!("PAL[{:04x}]={:04x}", a, gba.read16(a));
        }
        // dump some VRAM
        for a in (0x06000000..0x06000040).step_by(4) {
            eprintln!("VRAM[{:04x}]={:08x}", a, gba.read32(a));
        }
    }
}
