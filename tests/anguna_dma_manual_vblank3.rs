use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_manual_vblank3() {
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
        eprintln!("at 0800849c pc={:08x} dispcnt={:04x} DMA3 regs SAD={:08x} DAD={:08x} CNT={:08x}",
            gba.pc(), gba.read16(0x04000000), gba.read32(0x040000D4), gba.read32(0x040000D8), gba.read32(0x040000DC));
        // step a few to let it write DMA regs
        for _ in 0..20 { gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1); }
        eprintln!("after 20 steps DMA3 regs SAD={:08x} DAD={:08x} CNT={:08x}",
            gba.read32(0x040000D4), gba.read32(0x040000D8), gba.read32(0x040000DC));
        gba.run_dma(2);
        eprintln!("after run_dma(2): pal[0]={:04x} vram[0]={:04x}", gba.read16(0x05000000), gba.read16(0x06000000));
    }
}
