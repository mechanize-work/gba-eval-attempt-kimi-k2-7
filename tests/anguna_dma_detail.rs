use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_detail() {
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
        // Step until first DMA3 enable with DAD in PAL/VRAM
        let mut found = false;
        for _ in 0..2_000_000 {
            let pc = gba.pc();
            gba.step_cpu(); gba.ppu_advance(1); gba.tick_timers(1);
            for ch in 0..4 {
                let base = 0x040000B0 + ch*12;
                let cnt = gba.read32(base+8);
                if (cnt >> 16) & 0x8000 != 0 {
                    let sad = gba.read32(base);
                    let dad = gba.read32(base+4);
                    if (dad & 0x0f000000) == 0x05000000 || (dad & 0x0f000000) == 0x06000000 {
                        if !found {
                            eprintln!("first video DMA{} pc={:08x} SAD={:08x} DAD={:08x} CNT={:08x}",
                                ch, pc, sad, dad, cnt);
                            found = true;
                        }
                    }
                }
            }
            if found { break; }
        }
        if !found { eprintln!("no video DMA found"); }
    }
}
