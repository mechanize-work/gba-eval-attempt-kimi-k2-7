use crate::*;

const TM0CNT_L: usize = 0x100;
const TM0CNT_H: usize = 0x102;

#[derive(Clone, Copy, Default)]
struct Timer {
    reload: u16,
    control: u16,
    counter: u16,
}

impl Gba {
    fn timers(&self) -> [Timer; 4] {
        let mut t = [Timer::default(); 4];
        for i in 0..4 {
            t[i] = Timer {
                reload: read_u16_le(&self.io, TM0CNT_L + i * 4),
                control: read_u16_le(&self.io, TM0CNT_H + i * 4),
                counter: 0, // internal state not visible in IO
            };
        }
        t
    }

    fn write_timers(&mut self, t: &[Timer; 4]) {
        for i in 0..4 {
            write_u16_le(&mut self.io, TM0CNT_L + i * 4, t[i].reload);
            write_u16_le(&mut self.io, TM0CNT_H + i * 4, t[i].control);
        }
    }

    pub fn tick_timers(&mut self, cycles: u32) {
        let mut t = self.timers();
        let mut carry = [0u32; 4];
        for i in 0..4 {
            if (t[i].control & 0x80) == 0 { continue; }
            let prescale_shift = match t[i].control & 0b11 {
                0 => 0u32,
                1 => 2,
                2 => 4,
                3 => 6,
                _ => 0,
            };
            let cascade = (t[i].control & 0b100) != 0;
            let inc = if cascade { carry[i - 1] } else { cycles >> prescale_shift };
            if inc == 0 { continue; }
            let mut c = t[i].counter as u32 + inc;
            while c >= 0x10000 {
                c -= 0x10000;
                t[i].counter = (t[i].reload as u32 + c) as u16;
                c = 0;
                carry[i] = 1;
                if (t[i].control & 0x40) != 0 {
                    self.request_interrupt(3 + i as u32);
                }
                if i < 2 {
                    // Direct Sound FIFO timer request: each timer overflow clocks its FIFO.
                    self.audio_state.sample_accum += 1;
                    if i == 0 {
                        // FIFO A pop
                        let _ = self.fifo_pop(0);
                    } else {
                        // FIFO B pop
                        let _ = self.fifo_pop(1);
                    }
                }
            }
        }
        self.write_timers(&t);
    }
}
