use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_dma_manual_vblank6() {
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
        // Read source halfword directly via bus
        eprintln!("src halfword at 0x0802ec10 = {:04x}", gba.read16(0x0802ec10));
        eprintln!("src halfword at 0x0802ec12 = {:04x}", gba.read16(0x0802ec12));
        // Directly write to palette via read16/write16? write16 private. Use read16 of pal after manual write via DMA internal fields? No.
        // Let's modify run_dma in src to print each transfer.
    }
}
