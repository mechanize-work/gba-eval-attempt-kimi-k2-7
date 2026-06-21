use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_check() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until first VBlank
        let mut vblank = 0usize;
        let mut last_vcount = 0u16;
        loop {
            let vcount = gba.read16(0x04000006);
            if vcount == 160 && last_vcount == 159 { vblank += 1; }
            last_vcount = vcount;
            if vblank >= 2 { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
        }
        // dump DMA regs
        for ch in 0..4 {
            let base = 0x040000B0 + ch*12;
            eprintln!("DMA{} SAD={:08x} DAD={:08x} CNT={:08x}", ch,
                gba.read32(base), gba.read32(base+4), gba.read32(base+8));
        }
    }
}
