use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_immediate_test() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800849c { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("at 0800849c dispcnt={:04x} pal[0]={:04x}", gba.read16(0x04000000), gba.read16(0x05000000));
        // Run until CNT_H write completes (a few steps)
        for _ in 0..30 { gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1); }
        eprintln!("after DMA setup DMA3 CNT={:08x} pal[0..8]={:04x?}",
            gba.read32(0x040000DC),
            (0..8).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
    }
}
