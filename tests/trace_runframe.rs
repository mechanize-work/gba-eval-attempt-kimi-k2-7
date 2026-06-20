use gba_emu::*;
use std::fs;

fn valid(pc: u32) -> bool {
    pc < 0x4000 || (0x02000000 <= pc && pc < 0x02040000) || (0x03000000 <= pc && pc < 0x03008000) || (0x08000000 <= pc && pc < 0x0A000000) || (0x0A000000 <= pc && pc < 0x0C000000)
}

#[test]
#[ignore]
fn trace_runframe() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut hist = Vec::new();
        let mut total = 0usize;
        'outer: for f in 0..100 {
            for _ in 0..(280_896*2) {
                let pc = gba.pc();
                let thumb = gba.is_thumb();
                let sp = gba.reg(13);
                let lr = gba.reg(14);
                let mode = gba.mode();
                hist.push((total, pc, thumb, sp, lr, mode));
                if hist.len() > 50 { hist.remove(0); }
                if !valid(pc) {
                    eprintln!("Invalid at frame {} step {} pc={:08x} thumb={}", f, total, pc, thumb);
                    for (s,p,t,sp,lr,mode) in &hist {
                        eprintln!("  {}: pc={:08x} thumb={} sp={:08x} lr={:08x} mode={}", s, p, t, sp, lr, mode);
                    }
                    break 'outer;
                }
                gba.step_cpu();
                let c = 1; // not used
                gba.ppu_advance(1);
                gba.tick_timers(1);
                total += 1;
            }
        }
    }
}
