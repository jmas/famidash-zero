# Famidash Zero

The real game, not a reconstruction. Its 6502 code runs in QuickNES, a
scanline NES emulator, so the menu, the levels, the portals, the physics and
the music are Famidash's own.

The app is `crates/famidash-zero`; the core is `native/quicknes`, Shay
Green's emulator, LGPL 2.1 (see its LICENSE).

## The ROM

The ROM is not in this repository. The huge build carries every level and
song. Put it at `~/.local/share/famidash-zero/famidash.nes`, or run:

```sh
scripts/dash-rom.sh                  # the huge nightly
scripts/dash-rom.sh /path/to/rom.nes # one you already have
```

On an image built from this tree the app also reads
`/usr/share/gh0st/famidash/famidash.nes`. A save file sits beside the ROM
as `famidash-zero.sav`: 8 KB of the cart's battery RAM.

## The screen

The NES picture is 256x240. The panel is 320x170, so the app shows 170 of
the 240 rows, rows 32 to 202, and uses all 320 columns. The 256 to 320
horizontal scale is 1.25, which is the NES's own pixel aspect on a 4:3
television, not an arbitrary stretch; the 170 rows keep one pixel per row.
That keeps the cube, the ship, the ground and the spikes, and drops sky
above and dirt below.

The default view is auto: menus use fill, and a level uses square, where the
136 source rows are scaled 1.25 on both axes, so pixels stay square and the
image is a little taller on screen. F cycles auto, fill, square, the 1:1
256x170 crop with black sides, and the whole 240 rows at 181x170.

## Keys

| Key | Pad |
| --- | --- |
| Space or Enter | A, jump |
| Z or Backspace | B |
| Tab | Start. In a level this pauses. |
| S | Select. While paused it leaves for the level select. |
| Fn+F, Fn+X, Fn+Z, Fn+C | Up, Down, Left, Right |
| Esc | in a level, pause then leave for the level select; in a menu, close the app |
| F | cycle the view: auto, fill, square, 1:1, whole frame |

Tab is also the shell's lock key when held for 3 s; a tap goes to the game.

Esc in a level is the game's own pause then Select: Start pauses, Select
leaves for the level select. If the level is still loading, or in a death
screen where that pause cannot run, the app closes itself after trying.

## Sound

QuickNES makes mono 16-bit PCM at 48 kHz. The app writes it to `pacat`
(PipeWire's PulseAudio front end) with 40 ms of latency. No audio is played
on a host without `/usr/bin/pacat`.

## Build

The host build uses the system C++ compiler:

```sh
cargo test -p famidash-zero
cargo run -p famidash-zero --example frames -- /path/to/famidash.nes /tmp/frames
```

The device build needs a C++ compiler for musl. On macOS:

```sh
brew install messense/macos-cross-toolchains/aarch64-unknown-linux-musl
CXX_aarch64_unknown_linux_musl=aarch64-unknown-linux-musl-g++ \
  cargo build --release --target aarch64-unknown-linux-musl -p famidash-zero
```

The image container and CI install `musl-tools`, and `build.rs` wraps
`musl-gcc` for C++ when no `musl-g++` exists. No C++ runtime is linked: the
core uses only C headers, and its allocation is the app's `malloc`.

## Limits

QuickNES is a scanline emulator, not a cycle-accurate one. It runs this
ROM's 2 MB MMC3 build at about 0.3 ms a frame on the CM0, which leaves the
panel and the audio plenty of room. Save states and rewinding are not
exposed; the battery save and the game's own menus are.

The panel refreshes at 50.6 Hz. The game and its music run at the NES rate,
60.1 Hz, so the shell shows the latest frame at each refresh and a few
frames are never shown. Game time and music stay correct; the picture is
not slowed to the panel.
