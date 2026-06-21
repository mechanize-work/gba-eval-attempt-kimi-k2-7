use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_run_until_dma() {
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
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 5_000_000 { panic!("timeout"); }
        }
        eprintln!("DISPCNT set at step {} pc={:08x}", step, gba.pc());
        // run using emu_run_frame for 4 frames and dump DMA/PAL/VRAM state
        for f in 0..4 {
            emu_run_frame();
            eprintln!("frame {} pc={:08x} dispcnt={:04x} DMA3CNT={:08x}", f+1, gba.pc(), gba.read16(0x04000000), gba.read32(0x040000B8));
        }
        eprintln!("DMA3 SAD={:08x} DAD={:08x}", gba.read32(0x040000B0), gba.read32(0x040000B4));
        let mut nz = 0;
        for a in (0x05000000..0x05000200).step_by(2) {
            if gba.read16(a) != 0 { nz += 1; if nz <= 20 { eprintln!("PAL[{:04x}]={:04x}", a, gba.read16(a)); } }
        }
        eprintln!("nonzero palette: {}", nz);
        let mut nzv = 0;
        for a in (0x06000000..0x06010000).step_by(4) {
            if gba.read32(a) != 0 { nzv += 1; if nzv <= 20 { eprintln!("VRAM[{:04x}]={:08x}", a, gba.read32(a)); } }
        }
        eprintln!("nonzero VRAM: {}", nzv);
    }
}
