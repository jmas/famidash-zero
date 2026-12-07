# QuickNES

Shay Green's scanline NES emulator, the core behind Famidash.

From <https://github.com/libretro/QuickNES_Core>, commit
`26bb785c9deddb66a17717b21bb4e328f03ade32`, LGPL 2.1 (see LICENSE).

Changes from upstream, all mechanical:

- `<cstdio>`, `<cstring>` and `<cmath>` became their C headers, and the two
  `std::memset` calls became `memset`, so the core compiles without a C++
  standard library.
- `quicknes.cpp` is ours: the C boundary, allocation, the frame, the sound
  and the battery save.

`build.rs` compiles the core for the host with the system C++ compiler, and
for `aarch64-unknown-linux-musl` with `aarch64-unknown-linux-musl-g++`, or
with `musl-gcc` wrapped for C++. No C++ runtime is linked.

It runs Famidash's huge ROM, whose 2 MB MMC3 build is outside the original
MMC3's 512 KB; QuickNES's 8-bit bank registers cover it.
