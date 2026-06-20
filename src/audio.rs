use crate::*;

pub struct AudioState {
    fifo_a: [i8; 32],
    fifo_b: [i8; 32],
    count_a: usize,
    count_b: usize,
    read_a: usize,
    read_b: usize,
    pub sample_accum: u64,
}

impl Default for AudioState {
    fn default() -> Self {
        AudioState {
            fifo_a: [0; 32],
            fifo_b: [0; 32],
            count_a: 0,
            count_b: 0,
            read_a: 0,
            read_b: 0,
            sample_accum: 0,
        }
    }
}

impl Gba {
    pub fn fifo_push(&mut self, channel: usize, sample: i8) {
        let state = &mut self.audio_state;
        let (fifo, count, read) = if channel == 0 {
            (&mut state.fifo_a, &mut state.count_a, &mut state.read_a)
        } else {
            (&mut state.fifo_b, &mut state.count_b, &mut state.read_b)
        };
        if *count < 32 {
            let write = (*read + *count) % 32;
            fifo[write] = sample;
            *count += 1;
        } else {
            fifo[*read] = sample;
            *read = (*read + 1) % 32;
        }
    }

    pub fn fifo_pop(&mut self, channel: usize) -> i8 {
        let state = &mut self.audio_state;
        let (fifo, count, read) = if channel == 0 {
            (&mut state.fifo_a, &mut state.count_a, &mut state.read_a)
        } else {
            (&mut state.fifo_b, &mut state.count_b, &mut state.read_b)
        };
        if *count == 0 { return 0; }
        let s = fifo[*read];
        *read = (*read + 1) % 32;
        *count -= 1;
        s
    }
}
