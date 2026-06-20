use gba_emu::*;
use std::fs;

fn valid(pc: u32) -> bool {
    pc < 0x4000 || (0x02000000 <= pc && pc < 0x02040000) || (0x03000000 <= pc && pc < 0x03008000) || (0x08000000 <= pc && pc < 0x0A000000) || (0x0A000000 <= pc && pc < 0x0C000000)
}

#[test]
#[ignore]
fn trace_from_reset() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        let mut history = Vec::new();
        for i in 0..200_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let mode = gba.mode();
            history.push((i, pc, thumb, sp, lr, mode));
            if history.len() > 40 { history.remove(0); }
            if !valid(pc) {
                eprintln!("Invalid at step {} pc={:08x} thumb={}", i, pc, thumb);
                for (step,p,t,sp,lr,mode) in &history {
                    eprintln!("  {}: pc={:08x} thumb={} sp={:08x} lr={:08x} mode={}", step, p, t, sp, lr, mode);
                }
                break;
            }
            gba.step_cpu();
        }
        if history.len() == 40 {
            eprintln!("No invalid within 200k steps. Last:");
            for (step,p,t,sp,lr,mode) in &history[history.len()-10..] {
                eprintln!("  {}: pc={:08x} thumb={} sp={:08x} lr={:08x} mode={}", step, p, t, sp, lr, mode);
            }
        }
    }
}
