//! The page: the NES frame, the pad and the sound.
//!
//! QuickNES owns the console. The page clocks it at the NES rate, maps the
//! keyboard to port one and shows the frame. It does not draw a menu of its
//! own: the game's menu is inside the ROM.

use std::cell::RefCell;
use std::path::PathBuf;
use std::time::Instant;

use gh0st_app::gfx::{Canvas, Rect};
use gh0st_app::prelude::*;
use gh0st_app::{KeyState, Nav, RawKey, codes};

use crate::audio::Audio;
use crate::core::{self, Core, HEIGHT, WIDTH};

const TIMER_MS: u64 = 5;
const FRAME_MS: f32 = 16.639;
const ROM: &str = "famidash.nes";
const SAVE: &str = "famidash-zero.sav";
const SAVE_TICKS: u32 = 3_600;

/// The crop: 170 of the 240 rows, the ones a player watches. The top loses
/// sky, the bottom loses dirt; neither loses the cube, the ship or the ground.
const CROP_Y: usize = 32;
const CROP_H: usize = 170;

/// The square view: 136 source rows, scaled 1.25 on both axes, so pixels are
/// square and the image still fills the panel. The top loses more sky.
const SQUARE_Y: usize = 70;
const SQUARE_H: usize = 136;

/// The panel is 320 wide. The NES's 256 pixels were stretched to 4:3 on a
/// television, a 1.25 pixel aspect, so 256 to 320 is the console's own shape,
/// not an arbitrary stretch.
const OUT_W: usize = 320;

#[derive(Clone, Copy)]
enum View {
    Auto,
    Fill,
    Square,
    Crop,
    Fit,
}

/// Esc in a level: Start pauses, then Select leaves for the level select.
const MACRO: [(u8, u8); 4] = [(core::START, 3), (0, 12), (core::SELECT, 4), (0, 2)];

pub struct FamidashZero {
    core: Option<Core>,
    colors: [u16; 64],
    pixels: RefCell<Vec<u16>>,
    xmap: [u16; OUT_W],
    audio: Audio,
    timer: Option<Timer>,
    save_path: Option<PathBuf>,
    error: Option<String>,
    acc: f32,
    last: Option<Instant>,
    paused: bool,
    view: View,
    state: u8,
    game_frames: u16,
    macro_step: usize,
    macro_left: u8,
    macro_check: bool,
    macro_grace: u8,
    tick: u32,
    pad: u8,
    held: [u8; 256],
}

impl FamidashZero {
    pub fn new() -> FamidashZero {
        FamidashZero {
            core: None,
            colors: core::colors(),
            pixels: RefCell::new(vec![0; OUT_W * CROP_H]),
            xmap: xmap(),
            audio: Audio::new(),
            timer: None,
            save_path: None,
            error: None,
            acc: 0.0,
            last: None,
            paused: false,
            view: View::Auto,
            state: 0,
            game_frames: 0,
            macro_step: 0,
            macro_left: 0,
            macro_check: false,
            macro_grace: 0,
            tick: 0,
            pad: 0,
            held: [0; 256],
        }
    }

    fn rom_paths(&self, cx: &Cx) -> Vec<PathBuf> {
        vec![
            cx.data_dir().join(ROM),
            PathBuf::from("/usr/share/gh0st/famidash").join(ROM),
        ]
    }

    fn load(&mut self, cx: &mut Cx) {
        let paths = self.rom_paths(cx);
        let Some(rom) = paths.iter().find(|p| p.is_file()) else {
            self.error = Some(format!(
                "Famidash Zero's ROM is not here. Put famidash.nes in {}.",
                paths[0].display()
            ));
            return;
        };
        let bytes = match std::fs::read(rom) {
            Ok(b) => b,
            Err(e) => {
                self.error = Some(format!("Could not read {}: {e}", rom.display()));
                return;
            }
        };
        let mut core = match Core::new(&bytes) {
            Ok(c) => c,
            Err(e) => {
                self.error = Some(format!("Could not start {}: {e}", rom.display()));
                return;
            }
        };
        let save = cx.data_dir().join(SAVE);
        if let Ok(data) = std::fs::read(&save) {
            core.load_save(&data);
        }
        self.save_path = Some(save);
        self.core = Some(core);
    }

    fn save(&mut self) {
        let (Some(core), Some(path)) = (&self.core, &self.save_path) else {
            return;
        };
        if let Some(data) = core.save() {
            let _ = std::fs::write(path, data);
        }
    }

    fn clear_pad(&mut self) {
        self.pad = 0;
        self.held = [0; 256];
        self.macro_step = 0;
        self.macro_left = 0;
        self.macro_check = false;
        self.macro_grace = 0;
    }

    fn start_macro(&mut self) {
        if self.macro_step == 0 {
            self.macro_step = 1;
            self.macro_left = MACRO[0].1;
            self.macro_check = true;
            self.macro_grace = 60;
        }
    }

    fn advance_macro(&mut self) {
        if self.macro_step == 0 {
            return;
        }
        self.macro_left = self.macro_left.saturating_sub(1);
        if self.macro_left > 0 {
            return;
        }
        self.macro_step += 1;
        if self.macro_step > MACRO.len() {
            self.macro_step = 0;
            self.macro_left = 0;
        } else {
            self.macro_left = MACRO[self.macro_step - 1].1;
        }
    }

    fn tick_on(&mut self, cx: &mut Cx) {
        if self.timer.is_none() {
            self.timer = Some(cx.every(TIMER_MS));
        }
        self.last = Some(Instant::now());
        self.acc = 0.0;
    }

    fn tick_off(&mut self, cx: &mut Cx) {
        if let Some(t) = self.timer.take() {
            cx.cancel(t);
        }
        self.last = None;
    }

    fn clock(&mut self) {
        let mut pad = self.pad;
        if self.macro_step > 0 {
            pad |= MACRO[self.macro_step - 1].0;
        }
        let (state, failed) = {
            let Some(core) = &mut self.core else {
                return;
            };
            let failed = core.run(pad).is_err();
            if !failed {
                let pcm = core.audio();
                self.audio.write(pcm);
            }
            (core.state(), failed)
        };
        if failed {
            self.error = Some("The console stopped.".into());
            return;
        }
        self.state = state;
        if state == Core::STATE_GAME {
            self.game_frames = self.game_frames.saturating_add(1);
        } else {
            self.game_frames = 0;
        }
        self.advance_macro();
    }

    fn macro_failed(&mut self, cx: &mut Cx) -> bool {
        if !self.macro_check || self.macro_step > 0 {
            return false;
        }
        if self.macro_grace > 0 {
            self.macro_grace -= 1;
            return false;
        }
        self.macro_check = false;
        if self.state == Core::STATE_GAME {
            cx.back();
            return true;
        }
        false
    }

    fn draw_fill(&self, area: Rect, c: &mut Canvas) {
        let Some(core) = &self.core else {
            return;
        };
        let colors = &self.colors;
        let mut pixels = self.pixels.borrow_mut();
        for y in 0..CROP_H {
            let sy = CROP_Y + y;
            let row = &mut pixels[y * OUT_W..(y + 1) * OUT_W];
            for (dx, out) in row.iter_mut().enumerate() {
                *out = colors[core.pixel(self.xmap[dx] as usize, sy)];
            }
        }
        let ox = area.x + (area.w - OUT_W as i32).max(0) / 2;
        let oy = area.y + (area.h - CROP_H as i32).max(0) / 2;
        c.blit565(ox, oy, OUT_W as i32, CROP_H as i32, OUT_W, &pixels);
    }

    fn draw_square(&self, area: Rect, c: &mut Canvas) {
        let Some(core) = &self.core else {
            return;
        };
        let colors = &self.colors;
        let mut pixels = self.pixels.borrow_mut();
        for dy in 0..CROP_H {
            let sy = SQUARE_Y + (dy * SQUARE_H) / CROP_H;
            let row = &mut pixels[dy * OUT_W..(dy + 1) * OUT_W];
            for (dx, out) in row.iter_mut().enumerate() {
                *out = colors[core.pixel(self.xmap[dx] as usize, sy)];
            }
        }
        let ox = area.x + (area.w - OUT_W as i32).max(0) / 2;
        let oy = area.y + (area.h - CROP_H as i32).max(0) / 2;
        c.blit565(ox, oy, OUT_W as i32, CROP_H as i32, OUT_W, &pixels);
    }

    fn draw_crop(&self, area: Rect, c: &mut Canvas) {
        let Some(core) = &self.core else {
            return;
        };
        let colors = &self.colors;
        let mut pixels = self.pixels.borrow_mut();
        for y in 0..CROP_H {
            let sy = CROP_Y + y;
            let row = &mut pixels[y * OUT_W..y * OUT_W + WIDTH];
            for (x, out) in row.iter_mut().enumerate() {
                *out = colors[core.pixel(x, sy)];
            }
        }
        let ox = area.x + (area.w - WIDTH as i32).max(0) / 2;
        let oy = area.y + (area.h - CROP_H as i32).max(0) / 2;
        c.blit565(ox, oy, WIDTH as i32, CROP_H as i32, OUT_W, &pixels);
    }

    fn draw_fit(&self, area: Rect, c: &mut Canvas) {
        let Some(core) = &self.core else {
            return;
        };
        let s = (area.w as f32 / WIDTH as f32).min(area.h as f32 / HEIGHT as f32);
        let dw = (WIDTH as f32 * s).round() as i32;
        let dh = (HEIGHT as f32 * s).round() as i32;
        let ox = area.x + (area.w - dw) / 2;
        let oy = area.y + (area.h - dh) / 2;
        for dy in 0..dh {
            let sy = (dy as usize * HEIGHT) / dh.max(1) as usize;
            for dx in 0..dw {
                let sx = (dx as usize * WIDTH) / dw.max(1) as usize;
                c.set(ox + dx, oy + dy, self.colors[core.pixel(sx, sy)]);
            }
        }
    }
}

impl Default for FamidashZero {
    fn default() -> FamidashZero {
        FamidashZero::new()
    }
}

impl Page for FamidashZero {
    fn title(&self) -> &str {
        "Famidash Zero"
    }

    fn bars(&self) -> Bars {
        Bars::none()
    }

    fn raw_keys(&self) -> bool {
        true
    }

    fn frame_ms(&self) -> u64 {
        0
    }

    fn start(&mut self, cx: &mut Cx) {
        self.load(cx);
        if self.error.is_none() {
            self.audio.start();
            self.tick_on(cx);
            cx.keep_awake(true);
        }
    }

    fn stop(&mut self, cx: &mut Cx) {
        self.clear_pad();
        self.save();
        self.audio.stop();
        self.tick_off(cx);
        cx.keep_awake(false);
    }

    fn raw(&mut self, key: &RawKey, cx: &mut Cx) {
        if key.state == KeyState::Press && key.code == codes::ESC && !key.fn_ {
            if self
                .core
                .as_ref()
                .is_some_and(|c| c.state() == Core::STATE_GAME)
            {
                self.start_macro();
            } else {
                cx.back();
            }
            return;
        }
        if key.state == KeyState::Press && key.code == codes::F && !key.fn_ {
            self.view = match self.view {
                View::Auto => View::Fill,
                View::Fill => View::Square,
                View::Square => View::Crop,
                View::Crop => View::Fit,
                View::Fit => View::Auto,
            };
            cx.redraw();
            return;
        }
        if key.state != KeyState::Press && key.state != KeyState::Release {
            return;
        }
        let bit = pad_bit(key);
        let pressed = key.state == KeyState::Press;
        let slot = key.code as usize & 0xFF;
        if pressed {
            if bit == 0 {
                return;
            }
            self.held[slot] = bit;
            self.pad |= bit;
        } else {
            let was = std::mem::take(&mut self.held[slot]);
            self.pad &= !was;
        }
        cx.redraw();
    }

    fn back(&mut self, cx: &mut Cx) -> bool {
        let _ = cx;
        self.save();
        true
    }

    fn front(&mut self, front: bool, cx: &mut Cx) {
        self.paused = !front;
        if front {
            self.audio.start();
            self.tick_on(cx);
        } else {
            self.save();
            self.clear_pad();
            self.audio.stop();
            self.tick_off(cx);
        }
    }

    fn covered(&mut self, cx: &mut Cx) {
        self.paused = true;
        self.save();
        self.clear_pad();
        self.audio.stop();
        self.tick_off(cx);
    }

    fn timer(&mut self, _: Timer, cx: &mut Cx) {
        if self.paused || self.core.is_none() {
            return;
        }
        let now = Instant::now();
        let dt = self.last.map(|t| now.duration_since(t)).unwrap_or_default();
        self.last = Some(now);
        self.acc = (self.acc + dt.as_secs_f32() * 1000.0).min(FRAME_MS * 4.0);
        let mut ran = false;
        while self.acc >= FRAME_MS {
            self.clock();
            self.acc -= FRAME_MS;
            ran = true;
            if self.error.is_some() {
                break;
            }
        }
        if self.error.is_some() {
            self.audio.stop();
            self.tick_off(cx);
            return;
        }
        if self.macro_failed(cx) {
            return;
        }
        if !ran {
            return;
        }
        self.tick = self.tick.wrapping_add(1);
        if self.tick >= SAVE_TICKS {
            self.tick = 0;
            self.save();
        }
        cx.redraw();
    }

    fn draw(&self, ui: &mut Ui) {
        if let Some(e) = &self.error {
            ui.heading("Famidash Zero");
            ui.text(e);
            return;
        }
        let area = ui.area();
        let c = ui.canvas();
        c.fill(area, gh0st_app::gfx::color::rgb(0, 0, 0));
        if self.core.is_none() {
            return;
        }
        let view = match self.view {
            View::Auto if self.state == Core::STATE_GAME && self.game_frames > 40 => View::Square,
            View::Auto => View::Fill,
            v => v,
        };
        match view {
            View::Fill | View::Auto => self.draw_fill(area, c),
            View::Square => self.draw_square(area, c),
            View::Crop => self.draw_crop(area, c),
            View::Fit => self.draw_fit(area, c),
        }
    }
}

/// The 320 columns to the 256 source columns, once.
fn xmap() -> [u16; OUT_W] {
    let mut map = [0u16; OUT_W];
    for (x, out) in map.iter_mut().enumerate() {
        *out = ((x * WIDTH) / OUT_W) as u16;
    }
    map
}

fn pad_bit(key: &RawKey) -> u8 {
    if let Some(nav) = dpad(key) {
        return match nav {
            Nav::Up => core::UP,
            Nav::Down => core::DOWN,
            Nav::Left => core::LEFT,
            Nav::Right => core::RIGHT,
        };
    }
    if key.text.is_some_and(|c| c.eq_ignore_ascii_case(&'s')) {
        return core::SELECT;
    }
    match key.code {
        codes::SPACE | codes::ENTER => core::A,
        codes::Z | codes::BACKSPACE => core::B,
        codes::TAB => core::START,
        _ => 0,
    }
}

fn dpad(key: &RawKey) -> Option<Nav> {
    match key.code {
        codes::UP => Some(Nav::Up),
        codes::DOWN => Some(Nav::Down),
        codes::LEFT => Some(Nav::Left),
        codes::RIGHT => Some(Nav::Right),
        _ if key.fn_ => match key.code {
            codes::F => Some(Nav::Up),
            codes::X => Some(Nav::Down),
            codes::Z => Some(Nav::Left),
            codes::C => Some(Nav::Right),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: u16, text: Option<char>, fn_: bool) -> RawKey {
        RawKey {
            code,
            state: KeyState::Press,
            ch: text,
            text,
            shift: false,
            ctrl: false,
            alt: false,
            fn_,
        }
    }

    #[test]
    fn a_jumps_and_start_starts() {
        assert_eq!(pad_bit(&key(codes::SPACE, Some(' '), false)), core::A);
        assert_eq!(pad_bit(&key(codes::TAB, None, false)), core::START);
        assert_eq!(pad_bit(&key(codes::Z, Some('z'), false)), core::B);
    }

    #[test]
    fn fn_makes_the_arrows() {
        assert_eq!(pad_bit(&key(codes::F, Some('f'), true)), core::UP);
        assert_eq!(pad_bit(&key(codes::C, Some('c'), true)), core::RIGHT);
        assert_eq!(pad_bit(&key(codes::X, Some('x'), true)), core::DOWN);
    }
}
