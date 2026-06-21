use crate::*;

const DMA0SAD: usize = 0x0B0;
const DMA0DAD: usize = 0x0B4;
const DMA0CNT_L: usize = 0x0B8;
const DMA0CNT_H: usize = 0x0BA;

#[derive(Clone, Copy, Default)]
struct DmaChannel {
    sad: u32,
    dad: u32,
    count: u16,
    control: u16,
    enabled: bool,
}

impl Gba {
    fn dma_channels(&mut self) -> [DmaChannel; 4] {
        let mut ch = [DmaChannel::default(); 4];
        for i in 0..4 {
            let base = DMA0SAD + i * 12;
            ch[i] = DmaChannel {
                sad: read_u32_le(&self.io, base),
                dad: read_u32_le(&self.io, base + 4),
                count: read_u16_le(&self.io, base + 8),
                control: read_u16_le(&self.io, base + 10),
                enabled: (read_u16_le(&self.io, base + 10) >> 15) & 1 != 0,
            };
        }
        ch
    }

    fn write_dma_channels(&mut self, ch: &[DmaChannel; 4]) {
        for i in 0..4 {
            let base = DMA0SAD + i * 12;
            write_u32_le(&mut self.io, base, ch[i].sad);
            write_u32_le(&mut self.io, base + 4, ch[i].dad);
            write_u16_le(&mut self.io, base + 8, ch[i].count);
            write_u16_le(&mut self.io, base + 10, ch[i].control);
        }
    }

    pub fn run_dma(&mut self, timing: u16) {
        let mut ch = self.dma_channels();
        // DEBUG
        if timing == 2 {
            eprintln!("run_dma(2) called: ch3 enabled={} ctrl={:04x} sad={:08x} dad={:08x} count={:04x}",
                ch[3].enabled, ch[3].control, ch[3].sad, ch[3].dad, ch[3].count);
        }
        for i in 0..4 {
            if !ch[i].enabled { continue; }
            let ctrl = ch[i].control;
            let start_timing = (ctrl >> 12) & 0b11;
            if start_timing != timing { continue; }
            if i == 0 && timing == 3 { continue; } // DMA0 no video capture
            let unit_size = if (ctrl >> 10) & 1 != 0 { 4 } else { 2 };
            let src_adj = match (ctrl >> 7) & 0b11 {
                0 => unit_size,
                1 => 0u32.wrapping_sub(unit_size),
                2 => 0u32,
                _ => continue,
            };
            let dst_adj = match (ctrl >> 5) & 0b11 {
                0 => unit_size,
                1 => 0u32.wrapping_sub(unit_size),
                2 => 0u32,
                3 => if i == 3 { unit_size } else { 0u32 },
                _ => unit_size,
            };
            let mut count = ch[i].count as u32;
            if count == 0 { count = if i == 3 { 0x10000 } else { 0x4000 }; }
            let mut src = ch[i].sad & 0x0FFFFFFF;
            let mut dst = ch[i].dad & 0x0FFFFFFF;
            if timing == 2 {
                eprintln!("  DMA{} start src={:08x} dst={:08x} count={} unit={} sadj={} dadj={}",
                    i, src, dst, count, unit_size, src_adj, dst_adj);
            }
            for n in 0..count {
                if unit_size == 4 {
                    let v = self.read32(src);
                    if timing == 2 && n < 4 { eprintln!("    read32 {:08x} = {:08x} write to {:08x}", src, v, dst); }
                    self.write32(dst, v);
                } else {
                    let v = self.read16(src);
                    if timing == 2 && n < 4 { eprintln!("    read16 {:08x} = {:04x} write to {:08x}", src, v, dst); }
                    self.write16(dst, v);
                }
                src = src.wrapping_add(src_adj);
                dst = dst.wrapping_add(dst_adj);
            }
            if (ctrl >> 9) & 1 != 0 {
                ch[i].enabled = false;
                ch[i].control &= !0x8000;
            }
            if timing == 0 {
                // immediate: re-arm? immediate runs once when enabled.
            }
            ch[i].sad = src;
            ch[i].dad = dst;
            ch[i].count = 0;
        }
        self.write_dma_channels(&ch);
    }
}
