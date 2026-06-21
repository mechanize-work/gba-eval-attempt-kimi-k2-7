use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_effect6() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.read16(0x04000000) != 0 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("DISPCNT set at step {} pc={:08x} dispcnt={:04x}", step, gba.pc(), gba.read16(0x04000000));
        // Step until VBlank DMA channel enabled and run_dma(2) is called by ppu. Let's instrument by adding prints? Instead trace DMA regs around enable.
        // Run until we see DMA3 CNT enable with VBlank timing (bits 12-13 = 01)
        loop {
            let cnt = gba.read32(0x040000B8+8); // DMA3 CNT at B8? Wait DMA3 base = B0 + 3*12 = 0x0B0+0x24=0x0D4. CNT at 0x0DE (32-bit read gives CNT_L and CNT_H).
            let cnt_hi = (cnt >> 16) & 0xffff;
            if (cnt_hi & 0x8000) != 0 && ((cnt_hi >> 12) & 3) == 1 { break; }
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
        }
        eprintln!("DMA3 VBlank enabled: SAD={:08x} DAD={:08x} CNT={:08x}",
            gba.read32(0x040000D4), gba.read32(0x040000D8), gba.read32(0x040000DC));
        // Now step until next VBlank (vcount transitions 159->160) and check if palette changed
        let mut last_vc = gba.read16(0x04000006);
        let mut steps = 0;
        loop {
            let vc = gba.read16(0x04000006);
            if vc == 160 && last_vc == 159 {
                eprintln!("vblank reached after {} steps pal[0..4]={:02x?}", steps,
                    (0..4).map(|a| gba.read8(0x05000000+a)).collect::<Vec<_>>());
                break;
            }
            last_vc = vc;
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            steps += 1;
            if steps > 500_000 { eprintln!("timeout vc={}", vc); break; }
        }
    }
}
