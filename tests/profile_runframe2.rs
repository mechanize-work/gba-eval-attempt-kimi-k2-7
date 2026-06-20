use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn profile_runframe2() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        // run 10 frames to let interrupts/ROM stabilize
        for _ in 0..10 { emu_run_frame(); }
        let gba = GBA.as_mut().unwrap();
        let mut rom=0u64; let mut iwram=0u64; let mut bios=0u64; let mut ewram=0u64; let mut total=0u64;
        let mut timer_acc=0u32;
        while total < 280_896 {
            let pc=gba.pc();
            let c=gba.step_cpu();
            gba.ppu_advance(c);
            timer_acc += c;
            if timer_acc >= 64 { gba.tick_timers(timer_acc); timer_acc=0; }
            total += c as u64;
            match pc & 0xFF000000 {
                0x08000000 => rom += c as u64,
                0x03000000 => iwram += c as u64,
                0x00000000 => bios += c as u64,
                0x02000000 => ewram += c as u64,
                _ => {}
            }
        }
        eprintln!("total={} rom={} iwram={} bios={} ewram={} pc={:08x}", total, rom, iwram, bios, ewram, gba.pc());
    }
}
