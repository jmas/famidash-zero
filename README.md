# Famidash Zero

Famidash, the real NES game, running in QuickNES on the Cardputer Zero's
320x170 panel.

![The home screen tile](packaging/famidash-zero/famidash-zero.png)

The menu, all 195 huge-ROM levels, the portals, the physics and the music
are Famidash's own 6502 code. The app is the wrapper: the frame, the keys,
the sound and the panel.

## The ROM

The ROM is not included. Put `famidash.nes` in
`~/.local/share/famidash-zero/`, or run:

```sh
famidash-zero-rom            # the official huge nightly, every level
famidash-zero-rom ROM.nes    # a ROM you already have
```

The huge build carries every level and song. A save sits beside it as
`famidash-zero.sav`.

## Install

From the Store, or:

```sh
sudo apt install ./famidash-zero_1.0.0_arm64.deb
```

Then copy the ROM as above and start **Famidash Zero**.

## Controls

| Key | Action |
| --- | --- |
| Space or Enter | A, jump |
| Tab | Start. In a level this pauses. |
| S | Select. While paused it leaves for the level select. |
| Z or Backspace | B |
| Fn+F, Fn+X, Fn+Z, Fn+C | Up, Down, Left, Right |
| Esc | in a level, pause then leave; in a menu, close |
| F | auto, fill, square, 1:1 or whole frame |

The default view uses the width: menus fill the 320 pixels, a level uses
square pixels and 136 of the 240 rows. F changes it.

## Build

The host build needs a C++ compiler:

```sh
cargo test -p famidash-zero
```

The device build needs a C++ compiler for musl. On macOS:

```sh
brew install messense/macos-cross-toolchains/aarch64-unknown-linux-musl
CXX_aarch64_unknown_linux_musl=aarch64-unknown-linux-musl-g++ \
  cargo build --release --target aarch64-unknown-linux-musl -p famidash-zero
packaging/famidash-zero/make-deb.sh
```

The package installs the binary, the desktop entry and the icon. The ROM
helper needs `curl` and `unzip`.

## Licence

The port is MIT. QuickNES is LGPL 2.1 or later, and the binary links it;
its source is in `native/quicknes`. The Famidash ROM and art are TFDSoft's
and are not part of this repository.
