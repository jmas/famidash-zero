//! QuickNES behind a C boundary, and the picture and sound it makes.
//!
//! The core is the game's own 6502 code, run by Shay Green's scanline
//! emulator: the menu, levels, portals, physics and music are Famidash's,
//! not a reconstruction. One frame costs well under a millisecond on the
//! CM0, so the app clocks it at the NES rate in its own loop.

use std::ffi::{CStr, c_char, c_int, c_short};
use std::ptr;

use crate::palette::NES;

const SAMPLE_RATE: c_int = 48_000;
pub const WIDTH: usize = 256;
pub const HEIGHT: usize = 240;

/// NES pad bits, the core's own order.
pub const A: u8 = 1;
pub const B: u8 = 2;
pub const SELECT: u8 = 4;
pub const START: u8 = 8;
pub const UP: u8 = 16;
pub const DOWN: u8 = 32;
pub const LEFT: u8 = 64;
pub const RIGHT: u8 = 128;

#[repr(C)]
struct QnFrame {
    pixels: *const u8,
    width: c_int,
    height: c_int,
    pitch: c_int,
    top: c_int,
    left: c_int,
    palette: *const c_short,
    palette_size: c_int,
}

enum Qn {}

unsafe extern "C" {
    fn qn_new(rom: *const u8, len: usize, rate: c_int, err: *mut c_char, errlen: c_int) -> *mut Qn;
    fn qn_free(emu: *mut Qn);
    fn qn_error(emu: *mut Qn) -> *const c_char;
    fn qn_run(emu: *mut Qn, pad: c_int, out: *mut QnFrame) -> c_int;
    fn qn_audio(emu: *mut Qn, out: *mut c_short, max: c_int) -> c_int;
    fn qn_ram(emu: *mut Qn, out: *mut u8, max: c_int) -> c_int;
    fn qn_ram_byte(emu: *mut Qn, addr: c_int) -> c_int;
    fn qn_save_size(emu: *mut Qn) -> c_int;
    fn qn_save(emu: *mut Qn, out: *mut u8, max: c_int) -> c_int;
    fn qn_load_save(emu: *mut Qn, data: *const u8, len: c_int) -> c_int;
}

/// The console and the latest frame, in the app's own memory.
pub struct Core {
    raw: *mut Qn,
    frame: Vec<u8>,
    palette: [u8; 64],
    audio: Vec<i16>,
}

impl Core {
    pub fn new(rom: &[u8]) -> Result<Core, String> {
        let mut err = [0 as c_char; 160];
        let raw = unsafe {
            qn_new(
                rom.as_ptr(),
                rom.len(),
                SAMPLE_RATE,
                err.as_mut_ptr(),
                err.len() as c_int,
            )
        };
        if raw.is_null() {
            let text = unsafe { CStr::from_ptr(err.as_ptr()) }
                .to_string_lossy()
                .into_owned();
            return Err(if text.is_empty() {
                "the ROM would not load".into()
            } else {
                text
            });
        }
        Ok(Core {
            raw,
            frame: vec![0; WIDTH * HEIGHT],
            palette: [0; 64],
            audio: vec![0; 4096],
        })
    }

    /// Runs one NES frame with the pad held. The picture and sound are
    /// ready after it returns.
    pub fn run(&mut self, pad: u8) -> Result<(), String> {
        let mut f = QnFrame {
            pixels: ptr::null(),
            width: 0,
            height: 0,
            pitch: 0,
            top: 0,
            left: 0,
            palette: ptr::null(),
            palette_size: 0,
        };
        if unsafe { qn_run(self.raw, c_int::from(pad), &mut f) } != 0 {
            return Err(self.error());
        }
        let (w, h) = (f.width as usize, f.height as usize);
        let pitch = f.pitch as usize;
        if w != WIDTH || h != HEIGHT || f.pixels.is_null() || f.palette.is_null() {
            return Err("the core returned a frame of the wrong shape".into());
        }
        let start = f.top as usize * pitch + f.left as usize;
        let src = unsafe { std::slice::from_raw_parts(f.pixels.add(start), pitch * h) };
        for y in 0..h {
            let row = &src[y * pitch..y * pitch + w];
            self.frame[y * w..(y + 1) * w].copy_from_slice(row);
        }
        let count = (f.palette_size as usize).min(64);
        let pal = unsafe { std::slice::from_raw_parts(f.palette, count) };
        for (slot, &code) in pal.iter().enumerate() {
            self.palette[slot] = code as u8 & 0x3F;
        }
        Ok(())
    }

    /// The NES colour at a pixel of the last frame.
    pub fn pixel(&self, x: usize, y: usize) -> usize {
        let slot = self.frame[y * WIDTH + x] as usize;
        self.palette[slot.min(63)] as usize
    }

    /// Famidash's `gameState`, from the ROM's own low RAM. The byte is 0x02
    /// while a level runs, 0x06 in the level select and 0x01 in the menu.
    pub const STATE_ADDR: usize = 0x49E;
    pub const STATE_GAME: u8 = 0x02;

    pub fn state(&self) -> u8 {
        let v = unsafe { qn_ram_byte(self.raw, Self::STATE_ADDR as c_int) };
        if v < 0 { 0 } else { v as u8 }
    }

    /// The console's 2 KB low RAM, for the game's own state.
    pub fn ram(&self) -> Vec<u8> {
        let mut out = vec![0; 2048];
        let n = unsafe { qn_ram(self.raw, out.as_mut_ptr(), out.len() as c_int) };
        out.truncate(n.max(0) as usize);
        out
    }

    /// The last frame's mono samples, as 16-bit PCM.
    pub fn audio(&mut self) -> &[i16] {
        let n = unsafe { qn_audio(self.raw, self.audio.as_mut_ptr(), self.audio.len() as c_int) };
        &self.audio[..n.max(0) as usize]
    }

    pub fn save(&self) -> Option<Vec<u8>> {
        let n = unsafe { qn_save_size(self.raw) };
        if n <= 0 {
            return None;
        }
        let mut out = vec![0; n as usize];
        let got = unsafe { qn_save(self.raw, out.as_mut_ptr(), n) };
        out.truncate(got.max(0) as usize);
        Some(out)
    }

    pub fn load_save(&mut self, data: &[u8]) {
        unsafe {
            qn_load_save(self.raw, data.as_ptr(), data.len() as c_int);
        }
    }

    fn error(&mut self) -> String {
        let p = unsafe { qn_error(self.raw) };
        if p.is_null() {
            "the core stopped".into()
        } else {
            unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
        }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        unsafe { qn_free(self.raw) };
    }
}

/// The palette as RGB565, ready for the canvas.
pub fn colors() -> [u16; 64] {
    let mut out = [0u16; 64];
    for (i, &(r, g, b)) in NES.iter().enumerate() {
        out[i] = ((r as u16 >> 3) << 11) | ((g as u16 >> 2) << 5) | (b as u16 >> 3);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_bits_are_the_cores() {
        assert_eq!(A, 1);
        assert_eq!(START, 8);
        assert_eq!(RIGHT, 128);
    }

    #[test]
    fn palette_keeps_the_nes_shape() {
        let c = colors();
        assert_eq!(c.len(), 64);
        assert_ne!(c[0x12], c[0x16]);
    }
}
