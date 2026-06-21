use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_manual_vblank4() {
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
        for _ in 0..20 { gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1); }
        eprintln!("before DMA pal[0..16]={:04x?}", (0..16).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
        gba.run_dma(2);
        eprintln!("after DMA pal[0..16]={:04x?}", (0..16).map(|a| gba.read16(0x05000000 + a*2)).collect::<Vec<_>>());
        eprintln!("ROM src[0..16]={:02x?}", (0..32).map(|a| gba.read8(0x0802ec10 + a)).collect::<Vec<_>>());
    }
}
