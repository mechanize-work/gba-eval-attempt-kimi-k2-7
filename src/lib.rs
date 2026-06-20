// GBA emulator wasm cdylib
#![allow(non_snake_case)]

use std::alloc::{alloc, Layout};
use std::mem::MaybeUninit;
use std::slice;
use std::sync::atomic::{AtomicPtr, Ordering};

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const FRAME_PIXELS: usize = WIDTH * HEIGHT;
const ROM_MAX: usize = 32 * 1024 * 1024;
const BIOS_SIZE: usize = 16 * 1024;

static mut ROM_BUF: Vec<u8> = Vec::new();
static mut ROM_LEN: usize = 0;
static mut FB: Vec<u32> = Vec::new();
static mut AUDIO_BUF: Vec<i16> = Vec::new();
static mut KEY_STATE: u32 = 0;

#[no_mangle]
pub extern "C" fn emu_init() -> i32 {
    unsafe {
        ROM_BUF = Vec::with_capacity(ROM_MAX);
        ROM_BUF.set_len(0);
        FB = vec![0xFFFF00FF; FRAME_PIXELS];
        AUDIO_BUF = Vec::with_capacity(4096);
        KEY_STATE = 0;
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
        FB.fill(0xFFFF00FF);
        AUDIO_BUF.clear();
        KEY_STATE = 0;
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
        // Placeholder: produce a color pattern shifting over time
        static mut C: u32 = 0;
        C = C.wrapping_add(1);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let r = ((x as u32).wrapping_add(C) & 0xFF) as u8;
                let g = ((y as u32).wrapping_add(C >> 1) & 0xFF) as u8;
                let b = (C & 0xFF) as u8;
                FB[y * WIDTH + x] = 0xFF000000 | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32);
            }
        }
        // 32768Hz -> ~512 samples per frame (60fps)
        AUDIO_BUF.resize(1024, 0);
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
