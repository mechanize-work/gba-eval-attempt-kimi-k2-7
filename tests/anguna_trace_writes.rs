use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_trace_writes() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut step = 0u64;
        let mut writes = 0usize;
        for _ in 0..20_000_000 {
            let pc = gba.pc();
            let opcode = if gba.is_thumb() { gba.read16(pc) as u32 } else { gba.read32(pc) };
            gba.step_cpu();
            gba.ppu_advance(1);
            gba.tick_timers(1);
            // Detect any write to 0x04000000-0x04000080 by checking if memory changed (slow)
            // Instead, look at PC regions and dump when DISPCNT set
            let dispcnt = gba.read16(0x04000000);
            let dispstat = gba.read16(0x04000004);
            let vcount = gba.read16(0x04000006);
            if step % 100000 == 0 { eprintln!("step {} pc={:08x} dispcnt={:04x} dispstat={:04x} vcount={}", step, pc, dispcnt, dispstat, vcount); }
            if dispcnt != 0 {
                eprintln!("DISPCNT non-zero at step {} pc={:08x} opcode={:08x} -> {:04x}", step, pc, opcode, dispcnt);
                writes += 1;
                if writes >= 5 { break; }
            }
            step += 1;
        }
    }
}
