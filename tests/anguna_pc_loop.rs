use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn anguna_pc_loop() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        // run until first SWI or 2M steps
        let mut hist: Vec<(u64,u32,bool,u32,u32,u32)> = Vec::new();
        let mut step = 0u64;
        for _ in 0..2_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let cpsr = 0;
            hist.push((step, pc, thumb, sp, lr, cpsr));
            if hist.len() > 30 { hist.remove(0); }
            if pc == 0x080133bc {
                eprintln!("SWI 0c at step {}: sp={:08x} lr={:08x}", step, sp, lr);
                for i in 0..16 { eprint!(" r{}={:08x}", i, gba.reg(i)); }
                eprintln!();
                // dump stack
                for a in (sp..sp+0x40).step_by(4) {
                    eprintln!("  [{:08x}] = {:08x}", a, gba.read32(a));
                }
                break;
            }
            gba.step_cpu();
            step += 1;
        }
        eprintln!("final step {}", step);
    }
}
