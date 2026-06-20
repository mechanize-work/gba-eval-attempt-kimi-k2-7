// GBA emulator wasm cdylib
#![allow(non_snake_case)]
#![allow(static_mut_refs)]

mod cpu;
mod ppu;
mod dma;
mod timers;
mod audio;

#[cfg(test)]
mod tests;



const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const FRAME_PIXELS: usize = WIDTH * HEIGHT;
const ROM_MAX: usize = 32 * 1024 * 1024;
const BIOS_SIZE: usize = 16 * 1024;

// Memory region sizes
const EWRAM_SIZE: usize = 256 * 1024;
const IWRAM_SIZE: usize = 32 * 1024;
const PAL_SIZE: usize = 1024;
const VRAM_SIZE: usize = 96 * 1024;
const OAM_SIZE: usize = 1024;
const IO_SIZE: usize = 1024; // mirrored region
const SRAM_SIZE: usize = 64 * 1024;

pub(crate) unsafe fn fb() -> &'static mut [u32] { &mut FB }
pub(crate) unsafe fn audio_buf() -> &'static mut Vec<i16> { &mut AUDIO_BUF }

pub static mut ROM_BUF: Vec<u8> = Vec::new();
pub static mut ROM_LEN: usize = 0;
pub static mut FB: Vec<u32> = Vec::new();
pub static mut AUDIO_BUF: Vec<i16> = Vec::new();
pub static mut KEY_STATE: u32 = 0;

// internal static GBA hidden (pub so tests/integration can inspect)
pub static mut GBA: Option<Box<Gba>> = None;

pub struct Gba {
    ewram: Box<[u8]>,
    iwram: Box<[u8]>,
    sram: Box<[u8]>,
    pal: Box<[u8]>,
    vram: Box<[u8]>,
    oam: Box<[u8]>,
    io: Box<[u8]>,
    bios: Box<[u8]>,
    // CPU state
    regs: [u32; 16],
    cpsr: u32,
    spsr_fiq: u32,
    spsr_irq: u32,
    spsr_svc: u32,
    spsr_abt: u32,
    spsr_und: u32,
    // banked registers: [fiq, irq, svc, abt, und]; each [r8,r9,r10,r11,r12,r13,r14]
    banked: [[u32; 7]; 5],
    usr_r13: u32,
    usr_r14: u32,
    thumb: bool,
    // system
    cycles: u64,
    frame_cycles: u32,
    prev_cycles: u64,
    halted: bool,
    first_frame_force_blank: bool,
    bios_state: u8, // 0=executing stub, 1=logo hold, 2=running
    bios_logo_frames: u32,
    // audio
    sample_cycles: u64,
    audio_state: audio::AudioState,
    // interrupt cache
    ie: u16,
    if_: u16,
}

fn with_gba<F, R>(f: F) -> R
where F: FnOnce(&mut Gba) -> R {
    unsafe { f(GBA.as_mut().expect("gba not initialized")) }
}

// ---- helpers ----
fn bios_bytes() -> &'static [u8; BIOS_SIZE] {
    include_bytes!("../spec/gba_bios_stub.bin")
}

fn read_u32_le(p: &[u8], addr: usize) -> u32 {
    u32::from_le_bytes([p[addr], p[addr+1], p[addr+2], p[addr+3]])
}
fn write_u32_le(p: &mut [u8], addr: usize, v: u32) {
    let b = v.to_le_bytes();
    p[addr..addr+4].copy_from_slice(&b);
}
fn read_u16_le(p: &[u8], addr: usize) -> u16 {
    u16::from_le_bytes([p[addr], p[addr+1]])
}
fn write_u16_le(p: &mut [u8], addr: usize, v: u16) {
    let b = v.to_le_bytes();
    p[addr..addr+2].copy_from_slice(&b);
}

const KEYINPUT: usize = 0x130;
const KEYCNT: usize = 0x132;

fn read_io8(gba: &Gba, addr: usize) -> u8 {
    if (addr & !1) == 0x202 {
        return (gba.if_ >> ((addr & 1) * 8)) as u8;
    }
    gba.io[addr]
}
fn read_io16(gba: &Gba, addr: usize) -> u16 {
    if (addr & !1) == KEYINPUT {
        // keys active-low; KEY_STATE is active-high
        return !(unsafe { KEY_STATE } as u16) & 0x3FF;
    }
    if (addr & !1) == 0x202 {
        return gba.if_;
    }
    read_u16_le(&gba.io, addr)
}
fn read_io32(gba: &Gba, addr: usize) -> u32 {
    if (addr & !3) == KEYINPUT {
        return (!(unsafe { KEY_STATE } as u32) & 0x3FF) | ((read_u16_le(&gba.io, KEYCNT) as u32) << 16);
    }
    if (addr & !3) == 0x200 {
        // Reading IE as a word returns IE in lower 16 bits and IF in upper 16 bits.
        return (gba.ie as u32) | ((gba.if_ as u32) << 16);
    }
    read_u32_le(&gba.io, addr)
}
fn write_io8(gba: &mut Gba, addr: usize, v: u8) {
    gba.io[addr] = v;
}
fn write_io16(gba: &mut Gba, addr: usize, v: u16) {
    write_u16_le(&mut gba.io, addr, v);
    if (addr & !1) == 0x200 { gba.ie = v; }
    if (addr & !1) == 0x202 { gba.if_ &= !v; }
    // DMA trigger on control register enable
    if (addr & !1) == 0x0BA || (addr & !1) == 0x0C6 || (addr & !1) == 0x0D2 || (addr & !1) == 0x0DE {
        gba.run_dma(0);
    }
}
fn write_io32(gba: &mut Gba, addr: usize, v: u32) {
    write_u32_le(&mut gba.io, addr, v);
    if (addr & !3) == 0x200 {
        gba.ie = v as u16;
        gba.if_ &= !(v >> 16) as u16;
    }
    // DMA trigger on control register enable (32-bit write covers control halfword)
    if (addr & !1) == 0x0BA || (addr & !1) == 0x0C6 || (addr & !1) == 0x0D2 || (addr & !1) == 0x0DE {
        gba.run_dma(0);
    }
}

// ---- memory bus ----
impl Gba {
    pub fn new() -> Gba {
        unsafe {
            ROM_BUF = Vec::with_capacity(ROM_MAX);
            ROM_BUF.set_len(0);
        }
        let mut gba = Gba {
            ewram: vec![0u8; EWRAM_SIZE].into_boxed_slice(),
            iwram: vec![0u8; IWRAM_SIZE].into_boxed_slice(),
            sram: vec![0u8; SRAM_SIZE].into_boxed_slice(),
            pal: vec![0u8; PAL_SIZE].into_boxed_slice(),
            vram: vec![0u8; VRAM_SIZE].into_boxed_slice(),
            oam: vec![0u8; OAM_SIZE].into_boxed_slice(),
            io: vec![0u8; IO_SIZE].into_boxed_slice(),
            bios: bios_bytes().to_vec().into_boxed_slice(),
            regs: [0; 16],
            cpsr: 0,
            spsr_fiq: 0,
            spsr_irq: 0,
            spsr_svc: 0,
            spsr_abt: 0,
            spsr_und: 0,
            banked: [[0; 7]; 5],
            usr_r13: 0,
            usr_r14: 0,
            thumb: false,
            cycles: 0,
            frame_cycles: 0,
            prev_cycles: 0,
            halted: false,
            sample_cycles: 0,
            audio_state: audio::AudioState::default(),
            ie: 0,
            if_: 0,
            first_frame_force_blank: true,
            bios_state: 0,
            bios_logo_frames: 20,
        };
        unsafe {
            FB = vec![0xFFFFFFFF; FRAME_PIXELS];
        }
        gba.reset();
        gba
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        unsafe {
            if ROM_BUF.capacity() < ROM_MAX {
                ROM_BUF.reserve(ROM_MAX - ROM_BUF.capacity());
            }
            let len = rom.len().min(ROM_MAX);
            ROM_BUF.set_len(len);
            ROM_BUF[..len].copy_from_slice(rom);
            ROM_LEN = len;
        }
        self.reset();
    }

    pub fn framebuffer(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(FB.as_ptr() as *const u8, FB.len() * 4)
        }
    }

    pub fn reset(&mut self) {
        unsafe {
            FB.fill(0xFFFFFFFF);
            AUDIO_BUF.clear();
            KEY_STATE = 0;
        }
        self.ewram.fill(0);
        self.iwram.fill(0);
        self.sram.fill(0);
        self.pal.fill(0);
        write_u16_le(&mut self.pal, 0, 0x7FFF); // white backdrop before game sets palette
        self.vram.fill(0);
        self.oam.fill(0);
        self.io.fill(0);
        write_u16_le(&mut self.io, 0x004, 0x0008); // VBlank IRQ enable like real BIOS
        self.regs = [0; 16];
        self.cpsr = 0;
        // Default stack pointers and IRQ handler for tests/code that run before BIOS.
        self.set_mode(MODE_SVC);
        self.regs[13] = 0x03007FE0;
        self.set_mode(MODE_IRQ);
        self.regs[13] = 0x03007FA0;
        self.set_mode(MODE_SYS);
        self.regs[13] = 0x03007F00;
        write_u32_le(&mut self.iwram, 0x7F00, 0xe25ef004);
        write_u32_le(&mut self.iwram, 0x7FFC, 0x03007F00);
        self.spsr_fiq = 0;
        self.spsr_irq = 0;
        self.spsr_svc = 0;
        self.spsr_abt = 0;
        self.spsr_und = 0;
        self.banked = [[0; 7]; 5];
        self.usr_r13 = 0;
        self.usr_r14 = 0;
        self.thumb = false;
        self.cycles = 0;
        self.frame_cycles = 0;
        self.prev_cycles = 0;
        self.halted = false;
        self.audio_state = audio::AudioState::default();
        self.sample_cycles = 0;
        self.ie = 0;
        self.if_ = 0;
        self.first_frame_force_blank = true;
        self.bios_state = 0;
        self.bios_logo_frames = 20;
        self.set_mode(MODE_SVC);
        self.regs[13] = 0x03007FE0;
        self.set_mode(MODE_IRQ);
        self.regs[13] = 0x03007FA0;
        self.set_mode(MODE_SYS);
        self.regs[13] = 0x03007F00;
        write_u32_le(&mut self.iwram, 0x7F00, 0xe25ef004);
        write_u32_le(&mut self.iwram, 0x7FFC, 0x03007F00);
        self.set_flag(FLAG_I, false);
        self.set_flag(FLAG_F, false);
        self.set_flag(FLAG_T, false);
        self.thumb = false;
        self.regs[15] = 0x00000000; // boot from BIOS stub
    }

    pub fn run_frame(&mut self) {
        let target_cycles: u64 = 280_896;
        let mut cpu_cycles_acc = 0u64;
        let mut timer_cycles_acc = 0u32;
        let mut prev_pc = self.pc();
        while cpu_cycles_acc < target_cycles {
            let c = self.step_cpu();
            let new_pc = self.pc();
            // Detect BIOS stub handing over to ROM; enter logo hold.
            if self.bios_state == 0 && prev_pc < BIOS_SIZE as u32 && new_pc >= 0x08000000 {
                self.bios_state = 1;
                self.halted = true;
                // Keep IRQs enabled but halt the CPU so ROM waits while the logo is shown.
                self.set_flag(FLAG_I, false);
            }
            prev_pc = new_pc;
            self.cycles += c as u64;
            cpu_cycles_acc += c as u64;
            self.ppu_advance(c);
            timer_cycles_acc += c;
            if timer_cycles_acc >= 64 {
                self.tick_timers(timer_cycles_acc);
                timer_cycles_acc = 0;
            }
            self.audio_state.sample_accum += c as u64;
            while self.audio_state.sample_accum >= 512 {
                self.audio_state.sample_accum -= 512;
                let (l, r) = self.audio_sample();
                unsafe {
                    if AUDIO_BUF.len() < 8192 {
                        AUDIO_BUF.push(l);
                        AUDIO_BUF.push(r);
                    }
                }
            }
        }
        if timer_cycles_acc > 0 {
            self.tick_timers(timer_cycles_acc);
        }
        if self.bios_state == 1 {
            self.render_bios_logo();
            if self.bios_logo_frames > 0 {
                self.bios_logo_frames -= 1;
            }
            if self.bios_logo_frames == 0 {
                self.bios_state = 2;
                self.halted = false;
                // Match the real BIOS handover: IRQs enabled, system mode, Thumb off, PC at ROM entry.
                self.set_flag(FLAG_I, false);
                self.set_flag(FLAG_T, false);
                self.thumb = false;
                self.regs[15] = 0x08000000;
                self.frame_cycles = 0;
                self.if_ = 0;
                write_u16_le(&mut self.io, 0x202, 0);
            }
        }
        self.first_frame_force_blank = false;
    }

    fn render_bios_logo(&mut self) {
        let frames = self.bios_logo_frames;
        unsafe {
            if frames >= 20 {
                // First frame: white screen like real BIOS before logo appears.
                FB.fill(0xFFFFFFFF);
                return;
            }
            // Black background for the logo/content frames.
            FB.fill(0xFF000000);
        }
        if frames <= 17 {
            // Draw the Nintendo logo using the tile data in the BIOS stub.
            let logo_offset = 0x88C;
            if logo_offset + 96 > BIOS_SIZE { return; }
            let logo_y = 152usize;
            let logo_x = 72usize;
            let logo_w = 96usize;
            let logo_h = 8usize;
            for row in 0..logo_h {
                for byte in 0..(logo_w / 8) {
                    let b = self.bios[logo_offset + row * 12 + byte];
                    for bit in 0..8 {
                        if (b >> (7 - bit)) & 1 != 0 {
                            let x = logo_x + byte * 8 + bit;
                            let y = logo_y + row;
                            if x < WIDTH && y < HEIGHT {
                                unsafe { FB[y * WIDTH + x] = 0xFF0000FF; }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn request_interrupt(&mut self, bit: u32) {
        self.if_ |= 1 << bit;
        write_u16_le(&mut self.io, 0x202, self.if_);
    }

    #[inline(always)]
    fn read8_internal(&mut self, addr: u32) -> u8 {
        let addr = addr & 0x0FFFFFFF;
        match addr >> 24 {
            0x00 => { // BIOS
                if addr < BIOS_SIZE as u32 { self.bios[addr as usize] } else { 0 }
            }
            0x02 => self.ewram[(addr & (EWRAM_SIZE as u32 - 1)) as usize],
            0x03 => self.iwram[(addr & (IWRAM_SIZE as u32 - 1)) as usize],
            0x04 => read_io8(self, (addr & 0x3FF) as usize),
            0x0E => self.sram[(addr & (SRAM_SIZE as u32 - 1)) as usize],
            0x05 => self.pal[(addr & 0x3FF) as usize],
            0x06 => self.vram[(addr & (VRAM_SIZE as u32 - 1)) as usize],
            0x07 => self.oam[(addr & 0x3FF) as usize],
            0x08..=0x0D => {
                let off = (addr - 0x08000000) as usize;
                unsafe { if off < ROM_LEN { ROM_BUF[off] } else { 0 } }
            }
            _ => 0,
        }
    }
    #[inline(always)]
    fn read16_internal(&mut self, addr: u32) -> u16 {
        let a = addr & !1;
        match a >> 24 {
            0x00 => {
                if a + 1 < BIOS_SIZE as u32 {
                    read_u16_le(&self.bios, a as usize)
                } else { 0 }
            }
            0x02 => read_u16_le(&self.ewram, (a & (EWRAM_SIZE as u32 - 1)) as usize),
            0x03 => read_u16_le(&self.iwram, (a & (IWRAM_SIZE as u32 - 1)) as usize),
            0x04 => read_io16(self, (a & 0x3FF) as usize),
            0x0E => read_u16_le(&self.sram, (a & (SRAM_SIZE as u32 - 1)) as usize),
            0x05 => read_u16_le(&self.pal, (a & 0x3FF) as usize),
            0x06 => read_u16_le(&self.vram, (a & (VRAM_SIZE as u32 - 1)) as usize),
            0x07 => read_u16_le(&self.oam, (a & 0x3FF) as usize),
            0x08..=0x0D => {
                let off = (a - 0x08000000) as usize;
                unsafe { if off + 1 < ROM_LEN { read_u16_le(&ROM_BUF, off) } else { 0 } }
            }
            _ => 0,
        }
    }
    #[inline(always)]
    fn read32_internal(&mut self, addr: u32) -> u32 {
        let a = addr & !3;
        match a >> 24 {
            0x00 => {
                if a + 3 < BIOS_SIZE as u32 {
                    read_u32_le(&self.bios, a as usize)
                } else { 0 }
            }
            0x02 => read_u32_le(&self.ewram, (a & (EWRAM_SIZE as u32 - 1)) as usize),
            0x03 => read_u32_le(&self.iwram, (a & (IWRAM_SIZE as u32 - 1)) as usize),
            0x04 => read_io32(self, (a & 0x3FF) as usize),
            0x0E => read_u32_le(&self.sram, (a & (SRAM_SIZE as u32 - 1)) as usize),
            0x05 => read_u32_le(&self.pal, (a & 0x3FF) as usize),
            0x06 => read_u32_le(&self.vram, (a & (VRAM_SIZE as u32 - 1)) as usize),
            0x07 => read_u32_le(&self.oam, (a & 0x3FF) as usize),
            0x08..=0x0D => {
                let off = (a - 0x08000000) as usize;
                unsafe { if off + 3 < ROM_LEN { read_u32_le(&ROM_BUF, off) } else { 0 } }
            }
            _ => 0,
        }
    }
    #[inline(always)]
    fn write8(&mut self, addr: u32, v: u8) {
        let addr = addr & 0x0FFFFFFF;
        match addr >> 24 {
            0x02 => self.ewram[(addr & (EWRAM_SIZE as u32 - 1)) as usize] = v,
            0x03 => self.iwram[(addr & (IWRAM_SIZE as u32 - 1)) as usize] = v,
            0x04 => write_io8(self, (addr & 0x3FF) as usize, v),
            0x0E => self.sram[(addr & (SRAM_SIZE as u32 - 1)) as usize] = v,
            0x05 => {
                let a = (addr & 0x3FF) as usize;
                self.pal[a] = v;
                // 16-bit writes expected by games; mirror byte to neighbor for odd writes
                if a & 1 == 0 { self.pal[a+1] = v; }
            }
            0x06 => {
                let a = (addr & (VRAM_SIZE as u32 - 1)) as usize;
                self.vram[a] = v;
                if a & 1 == 0 { self.vram[a+1] = v; }
            }
            0x07 => {
                let a = (addr & 0x3FF) as usize;
                self.oam[a] = v;
                if a & 1 == 0 { self.oam[a+1] = v; }
            }
            _ => {}
        }
    }
    #[inline(always)]
    fn write16(&mut self, addr: u32, v: u16) {
        let a = addr & !1;
        match a >> 24 {
            0x02 => write_u16_le(&mut self.ewram, (a & (EWRAM_SIZE as u32 - 1)) as usize, v),
            0x03 => write_u16_le(&mut self.iwram, (a & (IWRAM_SIZE as u32 - 1)) as usize, v),
            0x04 => write_io16(self, (a & 0x3FF) as usize, v),
            0x0E => write_u16_le(&mut self.sram, (a & (SRAM_SIZE as u32 - 1)) as usize, v),
            0x05 => write_u16_le(&mut self.pal, (a & 0x3FF) as usize, v),
            0x06 => write_u16_le(&mut self.vram, (a & (VRAM_SIZE as u32 - 1)) as usize, v),
            0x07 => write_u16_le(&mut self.oam, (a & 0x3FF) as usize, v),
            _ => {}
        }
    }
    #[inline(always)]
    fn write32(&mut self, addr: u32, v: u32) {
        let a = addr & !3;
        match a >> 24 {
            0x02 => write_u32_le(&mut self.ewram, (a & (EWRAM_SIZE as u32 - 1)) as usize, v),
            0x03 => write_u32_le(&mut self.iwram, (a & (IWRAM_SIZE as u32 - 1)) as usize, v),
            0x04 => write_io32(self, (a & 0x3FF) as usize, v),
            0x0E => write_u32_le(&mut self.sram, (a & (SRAM_SIZE as u32 - 1)) as usize, v),
            0x05 => {
                let o = (a & 0x3FF) as usize;
                write_u32_le(&mut self.pal, o, v);
            }
            0x06 => {
                let o = (a & (VRAM_SIZE as u32 - 1)) as usize;
                write_u32_le(&mut self.vram, o, v);
            }
            0x07 => {
                let o = (a & 0x3FF) as usize;
                write_u32_le(&mut self.oam, o, v);
            }
            _ => {}
        }
    }
}

// ---- CPU constants ----
const MODE_USR: u32 = 0b10000;
const MODE_FIQ: u32 = 0b10001;
const MODE_IRQ: u32 = 0b10010;
const MODE_SVC: u32 = 0b10011;
const MODE_ABT: u32 = 0b10111;
const MODE_UND: u32 = 0b11011;
const MODE_SYS: u32 = 0b11111;

const FLAG_N: u32 = 1 << 31;
const FLAG_Z: u32 = 1 << 30;
const FLAG_C: u32 = 1 << 29;
const FLAG_V: u32 = 1 << 28;
const FLAG_I: u32 = 1 << 7;
const FLAG_F: u32 = 1 << 6;
const FLAG_T: u32 = 1 << 5;

impl Gba {
    pub fn pc(&self) -> u32 { self.regs[15] }
    pub fn set_pc(&mut self, v: u32) { self.regs[15] = v }
    pub fn reg(&self, n: usize) -> u32 { self.regs[n] }
    pub fn is_thumb(&self) -> bool { self.thumb }
    pub fn cycles(&self) -> u64 { self.cycles }
    pub fn frame_cycles(&self) -> u32 { self.frame_cycles }
    pub fn read32(&mut self, addr: u32) -> u32 { self.read32_internal(addr) }
    pub fn read16(&mut self, addr: u32) -> u16 { self.read16_internal(addr) }
    pub fn read8(&mut self, addr: u32) -> u8 { self.read8_internal(addr) }

    pub fn mode(&self) -> u32 { self.cpsr & 0x1F }
    fn bank_index(mode: u32) -> usize {
        match mode {
            MODE_FIQ => 0,
            MODE_IRQ => 1,
            MODE_SVC => 2,
            MODE_ABT => 3,
            MODE_UND => 4,
            _ => 2, // shouldn't happen for banked modes
        }
    }
    fn set_mode(&mut self, new_mode: u32) {
        let old_mode = self.mode();
        if old_mode == new_mode { return; }
        // Save banked regs of old mode
        if old_mode == MODE_FIQ {
            let b = &mut self.banked[0];
            for i in 0..5 { b[i] = self.regs[8 + i]; }
        }
        if old_mode == MODE_USR || old_mode == MODE_SYS {
            self.usr_r13 = self.regs[13];
            self.usr_r14 = self.regs[14];
        } else if old_mode != MODE_FIQ {
            let idx = Self::bank_index(old_mode);
            self.banked[idx][5] = self.regs[13];
            self.banked[idx][6] = self.regs[14];
        }
        // Load banked regs of new mode
        if new_mode == MODE_FIQ {
            let b = self.banked[0];
            for i in 0..5 { self.regs[8 + i] = b[i]; }
            self.regs[13] = b[5];
            self.regs[14] = b[6];
        } else if new_mode == MODE_USR || new_mode == MODE_SYS {
            self.regs[13] = self.usr_r13;
            self.regs[14] = self.usr_r14;
        } else {
            let idx = Self::bank_index(new_mode);
            self.regs[13] = self.banked[idx][5];
            self.regs[14] = self.banked[idx][6];
        }
        self.cpsr = (self.cpsr & !0x1F) | (new_mode & 0x1F);
    }
    fn spsr_current(&self) -> u32 {
        match self.mode() {
            MODE_FIQ => self.spsr_fiq,
            MODE_IRQ => self.spsr_irq,
            MODE_SVC => self.spsr_svc,
            MODE_ABT => self.spsr_abt,
            MODE_UND => self.spsr_und,
            _ => self.cpsr,
        }
    }
    fn spsr_current_mut(&mut self) -> &mut u32 {
        match self.mode() {
            MODE_FIQ => &mut self.spsr_fiq,
            MODE_IRQ => &mut self.spsr_irq,
            MODE_SVC => &mut self.spsr_svc,
            MODE_ABT => &mut self.spsr_abt,
            MODE_UND => &mut self.spsr_und,
            _ => &mut self.cpsr,
        }
    }
    fn msr(&mut self, use_spsr: bool, mask: u32, value: u32) {
        let target = if use_spsr { self.spsr_current_mut() } else { &mut self.cpsr };
        for byte in 0..4 {
            if (mask >> byte) & 1 != 0 {
                let shift = byte * 8;
                *target = (*target & !(0xFF << shift)) | (((value >> shift) & 0xFF) << shift);
            }
        }
        if !use_spsr {
            self.thumb = (self.cpsr & FLAG_T) != 0;
        }
    }
    pub fn flag(&self, f: u32) -> bool { (self.cpsr & f) != 0 }
    fn set_flag(&mut self, f: u32, v: bool) {
        if v { self.cpsr |= f; } else { self.cpsr &= !f; }
    }
    fn condition(&self, cond: u32) -> bool {
        let n = self.flag(FLAG_N);
        let z = self.flag(FLAG_Z);
        let c = self.flag(FLAG_C);
        let v = self.flag(FLAG_V);
        match cond {
            0x0 => z,
            0x1 => !z,
            0x2 => c,
            0x3 => !c,
            0x4 => n,
            0x5 => !n,
            0x6 => v,
            0x7 => !v,
            0x8 => c && !z,
            0x9 => !c || z,
            0xA => n == v,
            0xB => n != v,
            0xC => !z && (n == v),
            0xD => z || (n != v),
            0xE => true,
            _ => false,
        }
    }
}

// ---- ABI ----
#[no_mangle]
pub extern "C" fn emu_init() -> i32 {
    unsafe {
        ROM_BUF = Vec::with_capacity(ROM_MAX);
        ROM_BUF.set_len(0);
        FB = vec![0xFFFFFFFF; FRAME_PIXELS];
        AUDIO_BUF = Vec::with_capacity(4096);
        AUDIO_BUF.clear();
        KEY_STATE = 0;
        let mut gba = Box::new(Gba {
            ewram: vec![0u8; EWRAM_SIZE].into_boxed_slice(),
            iwram: vec![0u8; IWRAM_SIZE].into_boxed_slice(),
            sram: vec![0u8; SRAM_SIZE].into_boxed_slice(),
            pal: vec![0u8; PAL_SIZE].into_boxed_slice(),
            vram: vec![0u8; VRAM_SIZE].into_boxed_slice(),
            oam: vec![0u8; OAM_SIZE].into_boxed_slice(),
            io: vec![0u8; IO_SIZE].into_boxed_slice(),
            bios: bios_bytes().to_vec().into_boxed_slice(),
            regs: [0; 16],
            cpsr: 0,
            spsr_fiq: 0,
            spsr_irq: 0,
            spsr_svc: 0,
            spsr_abt: 0,
            spsr_und: 0,
            banked: [[0; 7]; 5],
            usr_r13: 0,
            usr_r14: 0,
            thumb: false,
            cycles: 0,
            frame_cycles: 0,
            prev_cycles: 0,
            halted: false,
            sample_cycles: 0,
            audio_state: audio::AudioState::default(),
            ie: 0,
            if_: 0,
            first_frame_force_blank: true,
            bios_state: 0,
            bios_logo_frames: 20,
        });
        // Initialize banked stack pointers as the real BIOS does.
        gba.set_mode(MODE_SVC);
        gba.regs[13] = 0x03007FE0;
        gba.set_mode(MODE_IRQ);
        gba.regs[13] = 0x03007FA0;
        gba.set_mode(MODE_SYS);
        gba.regs[13] = 0x03007F00;
        // Default IRQ return handler (SUBS PC, LR, #4) at 0x03007F00,
        // pointed to by 0x03FFFFFC (mirrored IWRAM 0x7FFC).
        write_u32_le(&mut gba.iwram, 0x7F00, 0xe25ef004);
        write_u32_le(&mut gba.iwram, 0x7FFC, 0x03007F00);
        // Boot from the provided BIOS stub (resets to PC=0x00000000).
        gba.set_flag(FLAG_I, false);
        gba.set_flag(FLAG_F, false);
        gba.set_flag(FLAG_T, false);
        gba.thumb = false;
        gba.regs[15] = 0x00000000;
        GBA = Some(gba);
        1
    }
}

#[no_mangle]
pub extern "C" fn emu_rom_buffer() -> *mut u8 {
    unsafe {
        if ROM_BUF.capacity() < ROM_MAX {
            ROM_BUF.reserve(ROM_MAX - ROM_BUF.capacity());
        }
        ROM_BUF.as_mut_ptr()
    }
}

#[no_mangle]
pub extern "C" fn emu_load_rom(len: i32) -> i32 {
    unsafe {
        let len = len.max(0) as usize;
        if len > ROM_BUF.capacity() { return 0; }
        ROM_LEN = len;
        ROM_BUF.set_len(len);
        emu_reset()
    }
}

#[no_mangle]
pub extern "C" fn emu_reset() -> i32 {
    unsafe {
        FB.fill(0xFFFFFFFF);
        AUDIO_BUF.clear();
        KEY_STATE = 0;
        if let Some(ref mut gba) = GBA {
            gba.ewram.fill(0);
            gba.iwram.fill(0);
            gba.sram.fill(0);
            gba.pal.fill(0);
            gba.vram.fill(0);
            gba.oam.fill(0);
            gba.io.fill(0);
            write_u16_le(&mut gba.io, 0x004, 0x0008); // VBlank IRQ enable like real BIOS
            gba.regs = [0; 16];
            gba.cpsr = 0;
            // Default stack pointers and IRQ handler (BIOS stub overwrites if run).
            gba.set_mode(MODE_SVC);
            gba.regs[13] = 0x03007FE0;
            gba.set_mode(MODE_IRQ);
            gba.regs[13] = 0x03007FA0;
            gba.set_mode(MODE_SYS);
            gba.regs[13] = 0x03007F00;
            write_u32_le(&mut gba.iwram, 0x7F00, 0xe25ef004);
            write_u32_le(&mut gba.iwram, 0x7FFC, 0x03007F00);
            gba.spsr_fiq = 0;
            gba.spsr_irq = 0;
            gba.spsr_svc = 0;
            gba.spsr_abt = 0;
            gba.spsr_und = 0;
            gba.banked = [[0; 7]; 5];
            gba.usr_r13 = 0;
            gba.usr_r14 = 0;
            gba.thumb = false;
            gba.cycles = 0;
            gba.frame_cycles = 0;
            gba.prev_cycles = 0;
            gba.halted = false;
            gba.audio_state = audio::AudioState::default();
            gba.sample_cycles = 0;
            gba.ie = 0;
            gba.if_ = 0;
            gba.first_frame_force_blank = true;
            gba.bios_state = 0;
            gba.bios_logo_frames = 20;
            // Boot from the provided BIOS stub; after it hands over we render logo.
            gba.set_flag(FLAG_I, false);
            gba.set_flag(FLAG_F, false);
            gba.set_flag(FLAG_T, false);
            gba.thumb = false;
            gba.regs[15] = 0x00000000;
        }
        1
    }
}

#[no_mangle]
pub extern "C" fn emu_set_keys(k: u32) {
    unsafe { KEY_STATE = k; }
}

#[no_mangle]
pub extern "C" fn emu_run_frame() {
    unsafe {
        let gba = GBA.as_mut().expect("emu_init not called");
        gba.run_frame();
    }
}

#[no_mangle]
pub extern "C" fn emu_framebuffer() -> *mut u32 {
    unsafe { FB.as_mut_ptr() }
}

#[no_mangle]
pub extern "C" fn emu_audio_buffer() -> *mut i16 {
    unsafe { AUDIO_BUF.as_mut_ptr() }
}

#[no_mangle]
pub extern "C" fn emu_audio_samples() -> i32 {
    unsafe {
        let n = AUDIO_BUF.len() as i32;
        AUDIO_BUF.clear();
        n / 2
    }
}

#[no_mangle]
pub extern "C" fn emu_audio_rate() -> i32 {
    32768
}
