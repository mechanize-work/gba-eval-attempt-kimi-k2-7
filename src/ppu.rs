use crate::*;

fn fb_line(line: usize) -> &'static mut [u32] {
    unsafe { &mut FB[line * WIDTH..(line + 1) * WIDTH] }
}

const CYCLES_PER_SCANLINE: u32 = 1232;
const CYCLES_HDRAW: u32 = 960;
const SCANLINES_PER_FRAME: u32 = 228;
const VISIBLE_SCANLINES: u32 = 160;

const DISPCNT: usize = 0x000;
const DISPSTAT: usize = 0x004;
const VCOUNT: usize = 0x006;
const BG0CNT: usize = 0x008;
const BG1CNT: usize = 0x00A;
const BG2CNT: usize = 0x00C;
const BG3CNT: usize = 0x00E;
const BG0HOFS: usize = 0x010;
const BG0VOFS: usize = 0x012;
const BG1HOFS: usize = 0x014;
const BG1VOFS: usize = 0x016;
const BG2HOFS: usize = 0x018;
const BG2VOFS: usize = 0x01A;
const BG3HOFS: usize = 0x01C;
const BG3VOFS: usize = 0x01E;
const WIN0H: usize = 0x040;
const WIN1H: usize = 0x042;
const WIN0V: usize = 0x044;
const WIN1V: usize = 0x046;
const WININ: usize = 0x048;
const WINOUT: usize = 0x04A;
const BLDCNT: usize = 0x050;
const BLDALPHA: usize = 0x052;
const BLDY: usize = 0x054;

#[derive(Clone, Copy, Default)]
struct Obj {
    y: i32,
    x: i32,
    tile: u32,
    priority: u32,
    pal: u32,
    hflip: bool,
    vflip: bool,
    affine: bool,
    double_size: bool,
    disabled: bool,
    mode: u32,
    mosaic: bool,
    colors_256: bool,
    shape: u32,
    size: u32,
}

impl Gba {
    fn read_io16u(&self, addr: usize) -> u16 {
        read_u16_le(&self.io, addr)
    }

    fn disp_cnt(&self) -> u16 { self.read_io16u(DISPCNT) }
    fn disp_stat(&self) -> u16 { self.read_io16u(DISPSTAT) }
    fn vcount(&self) -> u16 { self.read_io16u(VCOUNT) }

    fn set_vcount(&mut self, v: u16) {
        write_u16_le(&mut self.io, VCOUNT, v);
    }
    fn set_disp_stat(&mut self, v: u16) {
        write_u16_le(&mut self.io, DISPSTAT, v);
    }

    pub fn ppu_advance(&mut self, cycles: u32) {
        let mut remaining = cycles;
        while remaining > 0 {
            let line = self.frame_cycles / CYCLES_PER_SCANLINE;
            let line_cycle = self.frame_cycles % CYCLES_PER_SCANLINE;
            let to_next_event = if line_cycle < CYCLES_HDRAW {
                CYCLES_HDRAW - line_cycle
            } else {
                CYCLES_PER_SCANLINE - line_cycle
            };
            let step = remaining.min(to_next_event).max(1);
            self.frame_cycles += step;
            remaining -= step;

            let new_line = self.frame_cycles / CYCLES_PER_SCANLINE;
            let new_line_cycle = self.frame_cycles % CYCLES_PER_SCANLINE;

            if line != new_line || (line_cycle < CYCLES_HDRAW && new_line_cycle >= CYCLES_HDRAW) {
                // HBlank transition
                if new_line_cycle >= CYCLES_HDRAW && new_line < VISIBLE_SCANLINES {
                    self.render_scanline(new_line);
                    self.run_dma(1); // HBlank DMA
                }
                self.set_vcount((new_line % SCANLINES_PER_FRAME) as u16);
                self.update_dispstat(new_line, new_line_cycle);
                if line < VISIBLE_SCANLINES && new_line >= VISIBLE_SCANLINES {
                    self.run_dma(2); // VBlank DMA start
                }
            }
            if self.frame_cycles >= CYCLES_PER_SCANLINE * SCANLINES_PER_FRAME {
                self.frame_cycles = 0;
                self.set_vcount(0);
                self.update_dispstat(0, 0);
            }
        }
    }

    fn update_dispstat(&mut self, line: u32, line_cycle: u32) {
        let mut stat = self.disp_stat() & 0xFF;
        let vblank = line >= VISIBLE_SCANLINES;
        let hblank = line_cycle >= CYCLES_HDRAW;
        let vcount_flag = line == (self.disp_stat() >> 8) as u32;
        let old_hblank = (stat >> 1) & 1 != 0;
        let old_vblank = (stat >> 0) & 1 != 0;
        stat = (stat & !0x7) | (if vblank { 1 } else { 0 }) | (if hblank { 2 } else { 0 }) | (if vcount_flag { 4 } else { 0 });
        self.set_disp_stat(stat);
        // trigger IRQ on rising edge
        if hblank && !old_hblank && (stat & 0x10) != 0 { self.request_interrupt(1); }
        if vblank && !old_vblank && (stat & 0x08) != 0 { self.request_interrupt(0); }
        if vcount_flag && (stat & 0x20) != 0 { self.request_interrupt(2); }
    }



    fn render_scanline(&mut self, line: u32) {
        let dispcnt = self.disp_cnt();
        let mode = dispcnt & 0x7;
        // If the display is forced blank, the screen is white.
        if (dispcnt & 0x80) != 0 {
            let out = fb_line(line as usize);
            for x in 0..WIDTH { out[x] = 0xFFFFFFFF; }
            return;
        }
        // If DISPCNT is completely zero (uninitialized / not yet configured),
        // render white on the first rendered frame and black thereafter to match
        // the BIOS boot sequence observed in the reference emulator.
        if dispcnt == 0 {
            let out = fb_line(line as usize);
            let color = if self.boot_frame { 0xFFFFFFFF } else { 0xFF000000 };
            for x in 0..WIDTH { out[x] = color; }
            return;
        }
        let _fb_offset = (line as usize) * WIDTH;
        // backdrop color from palette
        let backdrop = self.pal_color(0);
        let mut bg_buf = [backdrop; WIDTH];
        let mut bg_priority = [4u32; WIDTH];
        let mut obj_buf = [0u32; WIDTH];
        let mut obj_priority = [4u32; WIDTH];

        // Render OBJ first into separate buffer (index 0 is transparent)
        if (dispcnt >> 12) & 1 != 0 {
            self.render_objs(line, &mut obj_buf, &mut obj_priority);
        }

        // Render backgrounds with per-pixel priority
        if mode < 3 {
            self.render_text_mode(line, mode, &mut bg_buf, &mut bg_priority);
        } else if mode == 3 {
            self.render_mode3(line, &mut bg_buf, &mut bg_priority);
        } else if mode == 4 {
            self.render_mode4(line, &mut bg_buf, &mut bg_priority);
        } else if mode == 5 {
            self.render_mode5(line, &mut bg_buf, &mut bg_priority);
        }

        // Compose OBJ over BG using per-pixel priority
        let out = fb_line(line as usize);
        for x in 0..WIDTH {
            if obj_priority[x] < bg_priority[x] && obj_buf[x] != 0 {
                out[x] = obj_buf[x];
            } else {
                out[x] = bg_buf[x];
            }
        }
    }

    fn render_text_mode(&mut self, line: u32, mode: u16, buf: &mut [u32; WIDTH], prio: &mut [u32; WIDTH]) {
        let dispcnt = self.disp_cnt();
        let bg_enable: [bool; 4] = [
            (dispcnt >> 8) & 1 != 0,
            (dispcnt >> 9) & 1 != 0,
            (dispcnt >> 10) & 1 != 0,
            (dispcnt >> 11) & 1 != 0,
        ];
        let backgrounds: [usize; 4] = [BG0CNT, BG1CNT, BG2CNT, BG3CNT];
        let hofs: [usize; 4] = [BG0HOFS, BG1HOFS, BG2HOFS, BG3HOFS];
        let vofs: [usize; 4] = [BG0VOFS, BG1VOFS, BG2VOFS, BG3VOFS];

        for priority in (0..4).rev() {
            for bg in 0..4 {
                if mode == 0 || (mode == 1 && bg < 3) || (mode == 2 && bg >= 2) {
                    if !bg_enable[bg] { continue; }
                    let cnt = self.read_io16u(backgrounds[bg]);
                    if (cnt & 0x3) as usize != priority { continue; }
                    let char_base = ((cnt >> 2) & 0x3) as usize * 0x4000;
                    let colors_256 = (cnt >> 7) & 1 != 0;
                    let screen_base = ((cnt >> 8) & 0x1F) as usize * 0x800;

                    let ho = self.read_io16u(hofs[bg]) as i32 & 0x1FF;
                    let vo = self.read_io16u(vofs[bg]) as i32 & 0x1FF;
                    let bg_y = ((line as i32) + vo) & 0x1FF;
                    let screen_row = (bg_y / 8) as usize;
                    let tile_row = (bg_y % 8) as usize;
                    let screen_row_offset = screen_row * 64;

                    for x in 0..WIDTH {
                        let bg_x = ((x as i32) + ho) & 0x1FF;
                        let screen_col = (bg_x / 8) as usize;
                        let tile_col = (bg_x % 8) as usize;

                        let screen_entry_addr = screen_base + screen_row_offset + screen_col * 2;
                        let entry = read_u16_le(&self.vram, screen_entry_addr);
                        let tile_index = (entry & 0x3FF) as usize;
                        let hflip = (entry >> 10) & 1 != 0;
                        let vflip = (entry >> 11) & 1 != 0;
                        let pal_bank = (entry >> 12) & 0xF;

                        let ty = if vflip { 7 - tile_row } else { tile_row };
                        let tx = if hflip { 7 - tile_col } else { tile_col };

                        let color;
                        let idx: u8;
                        if colors_256 {
                            let addr = char_base + tile_index * 64 + ty * 8 + tx;
                            idx = self.vram[addr & (VRAM_SIZE - 1)];
                            color = self.pal_color(idx as usize);
                        } else {
                            let addr = char_base + tile_index * 32 + ty * 4 + (tx / 2);
                            let byte = self.vram[addr & (VRAM_SIZE - 1)];
                            idx = if tx & 1 == 0 { byte & 0xF } else { byte >> 4 };
                            let pal_idx = (pal_bank as usize) * 16 + idx as usize;
                            color = self.pal_color(pal_idx);
                        }
                        // Palette index 0 is transparent; lower priority wins.
                        if idx != 0 && (priority as u32) < prio[x] {
                            buf[x] = color;
                            prio[x] = priority as u32;
                        }
                    }
                }
            }
        }
    }

    fn render_mode3(&mut self, line: u32, buf: &mut [u32; WIDTH], prio: &mut [u32; WIDTH]) {
        let base = (line as usize) * WIDTH * 2;
        let p = (self.read_io16u(BG2CNT) & 0x3) as u32;
        for x in 0..WIDTH {
            let c = read_u16_le(&self.vram, base + x * 2);
            if p < prio[x] {
                buf[x] = self.rgb555_to_rgba(c);
                prio[x] = p;
            }
        }
    }

    fn render_mode4(&mut self, line: u32, buf: &mut [u32; WIDTH], prio: &mut [u32; WIDTH]) {
        let dispcnt = self.disp_cnt();
        let page = ((dispcnt >> 4) & 1) as usize * 0xA000;
        let base = page + (line as usize) * WIDTH;
        let p = (self.read_io16u(BG2CNT) & 0x3) as u32;
        for x in 0..WIDTH {
            let idx = self.vram[base + x] as usize;
            if idx != 0 && p < prio[x] {
                buf[x] = self.pal_color(idx);
                prio[x] = p;
            }
        }
    }

    fn render_mode5(&mut self, line: u32, buf: &mut [u32; WIDTH], prio: &mut [u32; WIDTH]) {
        let dispcnt = self.disp_cnt();
        let page = ((dispcnt >> 4) & 1) as usize * 0xA000;
        let base = page + (line as usize) * 160 * 2;
        if line >= 128 { return; }
        let p = (self.read_io16u(BG2CNT) & 0x3) as u32;
        for x in 0..WIDTH {
            let xx = if x < 160 { x } else { 0 };
            let c = read_u16_le(&self.vram, base + xx * 2);
            if p < prio[x] {
                buf[x] = self.rgb555_to_rgba(c);
                prio[x] = p;
            }
        }
    }

    fn render_objs(&mut self, line: u32, buf: &mut [u32; WIDTH], prio: &mut [u32; WIDTH]) {
        let objs = self.parse_oam();
        for obj in objs.iter() {
            if obj.disabled { continue; }
            let dims = obj_dimensions(obj.shape, obj.size);
            if dims.0 == 0 { continue; }
            let (w, h) = (dims.0 as i32, dims.1 as i32);
            let y0 = obj.y;
            let y1 = y0 + h;
            let ly = line as i32;
            if ly < y0 || ly >= y1 { continue; }
            let mut ty = ly - y0;
            if obj.vflip { ty = h - 1 - ty; }
            for dx in 0..w {
                let mut tx = dx;
                if obj.hflip { tx = w - 1 - tx; }
                let x = obj.x + dx;
                if x < 0 || x >= WIDTH as i32 { continue; }
                let color = if obj.colors_256 {
                    let addr = (0x10000u32 + obj.tile * 0x20 * 4 + ((ty * w + tx) as u32)) as usize;
                    let idx = self.vram[addr & (VRAM_SIZE - 1)];
                    if idx == 0 { continue; }
                    self.pal_color(idx as usize + 256)
                } else {
                    let addr = (0x10000u32 + obj.tile * 0x20 + ((ty * w + tx) as u32) / 2) as usize;
                    let byte = self.vram[addr & (VRAM_SIZE - 1)];
                    let idx = if (tx & 1) == 0 { byte & 0xF } else { byte >> 4 };
                    if idx == 0 { continue; }
                    let pal_idx = obj.pal as usize * 16 + idx as usize + 256;
                    self.pal_color(pal_idx)
                };
                let xi = x as usize;
                if obj.priority < prio[xi] {
                    buf[xi] = color;
                    prio[xi] = obj.priority;
                }
            }
        }
    }

    fn parse_oam(&self) -> [Obj; 128] {
        let mut objs = [Obj::default(); 128];
        for i in 0..128 {
            let base = i * 8;
            let a = read_u16_le(&self.oam, base);
            let b = read_u16_le(&self.oam, base + 2);
            let c = read_u16_le(&self.oam, base + 4);
            let mut y = (a & 0xFF) as i32;
            if y > 160 { y -= 256; }
            let mut x = ((a >> 8) & 0x1FF) as i32;
            if x > 240 { x -= 512; }
            let affine = (a >> 8) & 1 != 0;
            let double_size = (a >> 9) & 1 != 0;
            let disabled = (a >> 9) & 1 != 0 && !affine;
            let mode = ((a >> 10) & 0b11) as u32;
            let mosaic = (a >> 12) & 1 != 0;
            let colors_256 = (a >> 13) & 1 != 0;
            let shape = ((a >> 14) & 0b11) as u32;
            let tile = (c & 0x3FF) as u32;
            let priority = ((c >> 10) & 0b11) as u32;
            let pal = ((c >> 12) & 0xF) as u32;
            let size = ((b >> 14) & 0b11) as u32;
            let hflip = (b >> 12) & 1 != 0;
            let vflip = (b >> 13) & 1 != 0;
            objs[i] = Obj { y, x, tile, priority, pal, hflip, vflip, affine, double_size, disabled, mode, mosaic, colors_256, shape, size };
        }
        objs
    }

    fn pal_color(&self, idx: usize) -> u32 {
        let c = read_u16_le(&self.pal, (idx * 2) & (PAL_SIZE - 1));
        self.rgb555_to_rgba(c)
    }

    fn rgb555_to_rgba(&self, c: u16) -> u32 {
        let r = (c & 0x1F) as u32;
        let g = ((c >> 5) & 0x1F) as u32;
        let b = ((c >> 10) & 0x1F) as u32;
        let r8 = (r << 3) | (r >> 2);
        let g8 = (g << 3) | (g >> 2);
        let b8 = (b << 3) | (b >> 2);
        0xFF000000 | (b8 << 16) | (g8 << 8) | r8
    }
}

fn obj_dimensions(shape: u32, size: u32) -> (u32, u32) {
    match shape {
        0 => match size { 0 => (8, 8), 1 => (16, 16), 2 => (32, 32), 3 => (64, 64), _ => (0, 0) },
        1 => match size { 0 => (16, 8), 1 => (32, 8), 2 => (32, 16), 3 => (64, 32), _ => (0, 0) },
        2 => match size { 0 => (8, 16), 1 => (8, 32), 2 => (16, 32), 3 => (32, 64), _ => (0, 0) },
        _ => (0, 0),
    }
}
