use gba_emu::*;
use std::fs;

#[test]
#[ignore]
fn trace_anguna_boot() {
    unsafe {
        emu_init();
        let rom_bytes = fs::read("dev-roms/anguna.gba").unwrap();
        let buf = emu_rom_buffer();
        std::ptr::copy_nonoverlapping(rom_bytes.as_ptr(), buf, rom_bytes.len());
        emu_load_rom(rom_bytes.len() as i32);
        let gba = GBA.as_mut().unwrap();
        eprintln!("reset pc={:08x} mode={:02x} thumb={}", gba.pc(), gba.mode(), gba.is_thumb());
        // dump IWRAM code once we reach it
        let mut dumped = false;
        for i in 0..5_000_000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            let sp = gba.reg(13);
            gba.step_cpu();
            let npc = gba.pc();
            let in_range = i < 150 || (0x180 <= pc && pc <= 0x1b0) || (0x5a0 <= pc && pc <= 0x5c0) || (0x410 <= pc && pc <= 0x460) || (0x03001100 <= pc && pc <= 0x030011c0) || (0x030046b0 <= pc && pc <= 0x030046d0);
            if !dumped && (pc >> 24) == 0x03 && pc >= 0x03001000 {
                dumped = true;
                eprintln!("IWRAM code at 0x03001170:");
                for a in (0x03001170..=0x03001190).step_by(4) {
                    eprintln!("  {:08x}: {:08x} (before execution)", a, gba.read32(a));
                }
            }
            if in_range {
                let r0=gba.reg(0); let r1=gba.reg(1); let r2=gba.reg(2); let r3=gba.reg(3); let r4=gba.reg(4); let r5=gba.reg(5); let r6=gba.reg(6); let r7=gba.reg(7); let r8=gba.reg(8); let r9=gba.reg(9); let r10=gba.reg(10); let r11=gba.reg(11); let r12=gba.reg(12);
                eprintln!("{:4} {:08x} {} lr={:08x} sp={:08x} r0={:08x} r1={:08x} r2={:08x} r3={:08x} r4={:08x} r5={:08x} r6={:08x} r7={:08x} r8={:08x} r9={:08x} r10={:08x} r11={:08x} r12={:08x} -> {:08x}",
                    i, pc, if thumb{"T"}else{"A"}, lr, sp, r0,r1,r2,r3,r4,r5,r6,r7,r8,r9,r10,r11,r12, npc);
            }
        }
    }
}
