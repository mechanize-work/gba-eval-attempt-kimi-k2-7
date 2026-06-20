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
        for i in 0..2000 {
            let pc = gba.pc();
            let thumb = gba.is_thumb();
            let sp = gba.reg(13);
            let lr = gba.reg(14);
            gba.step_cpu();
            let npc = gba.pc();
            if i < 100 || (0x440 <= pc && pc <= 0x47c) {
                let r0=gba.reg(0); let r1=gba.reg(1); let r2=gba.reg(2); let r3=gba.reg(3); let r4=gba.reg(4); let r5=gba.reg(5); let r6=gba.reg(6); let r7=gba.reg(7);
                eprintln!("{:4} {:08x} {} r0={:08x} r1={:08x} r2={:08x} r3={:08x} r4={:08x} r5={:08x} r6={:08x} r7={:08x} -> {:08x}",
                    i, pc, if thumb{"T"}else{"A"}, r0,r1,r2,r3,r4,r5,r6,r7, npc);
            }
        }
    }
}
