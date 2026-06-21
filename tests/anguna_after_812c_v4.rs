use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_after_812c_v4() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        loop {
            if gba.pc() == 0x0800812c { break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            step += 1;
            if step > 2_000_000 { panic!("never reached"); }
        }
        let mut count = 0usize;
        let mut prev_ewram = [0u8; 0x40000];
        let mut prev_iwram = [0u8; 0x8000];
        // snapshot once
        for a in 0..prev_ewram.len() { prev_ewram[a] = gba.read8(0x02000000 + a as u32); }
        for a in 0..prev_iwram.len() { prev_iwram[a] = gba.read8(0x03000000 + a as u32); }
        loop {
            let pc = gba.pc();
            if pc == 0x08000186 { eprintln!("returned at count={}", count); break; }
            if count > 2000 { eprintln!("timeout pc={:08x}", pc); break; }
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            count += 1;
        }
        eprintln!("after function r0={:08x} r1={:08x} r2={:08x} r3={:08x}", gba.reg(0), gba.reg(1), gba.reg(2), gba.reg(3));
        // compare ranges
        let mut diffs = 0;
        for a in 0..prev_ewram.len() {
            let new = gba.read8(0x02000000 + a as u32);
            if new != prev_ewram[a] {
                if diffs < 20 { eprintln!("  EWRAM[{:08x}] {:02x} -> {:02x}", 0x02000000 + a as u32, prev_ewram[a], new); }
                diffs += 1;
            }
        }
        for a in 0..prev_iwram.len() {
            let new = gba.read8(0x03000000 + a as u32);
            if new != prev_iwram[a] {
                if diffs < 20 { eprintln!("  IWRAM[{:08x}] {:02x} -> {:02x}", 0x03000000 + a as u32, prev_iwram[a], new); }
                diffs += 1;
            }
        }
        eprintln!("total diffs={}", diffs);
    }
}
