// The C boundary over QuickNES: one console, one frame at a time.
//
// QuickNES is Shay Green's scanline emulator (LGPL, see LICENSE). Its C++
// API is small, but it is not C, so this file owns the objects and hands the
// app plain memory. No C++ runtime is linked: `new` and `delete` are malloc.

#include "quicknes.h"

#include "Data_Reader.h"
#include "Nes_Emu.h"

#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void *operator new(size_t n) { return malloc(n ? n : 1); }
void *operator new[](size_t n) { return malloc(n ? n : 1); }
void operator delete(void *p) noexcept { free(p); }
void operator delete[](void *p) noexcept { free(p); }
void operator delete(void *p, size_t) noexcept { free(p); }
void operator delete[](void *p, size_t) noexcept { free(p); }
extern "C" void __cxa_pure_virtual() { abort(); }

struct qn_emu {
    unsigned char *rom;
    long rom_len;
    Mem_File_Reader *reader;
    Nes_Emu emu;
    unsigned char *pixels;
    char error[160];
};

static void set_error(qn_emu *q, const char *text) {
    if (!text) {
        q->error[0] = 0;
        return;
    }
    snprintf(q->error, sizeof q->error, "%s", text);
}

extern "C" qn_emu *qn_new(const unsigned char *rom, size_t len, int sample_rate,
                           char *err, int errlen) {
    if (err && errlen > 0)
        err[0] = 0;
    if (!rom || len < 16) {
        if (err && errlen > 0)
            snprintf(err, (size_t)errlen, "a ROM is empty");
        return NULL;
    }
    qn_emu *q = new qn_emu();
    q->rom = NULL;
    q->reader = NULL;
    q->pixels = NULL;
    q->error[0] = 0;
    q->rom_len = (long)len;
    q->rom = (unsigned char *)malloc(len);
    q->pixels = (unsigned char *)malloc(512 * 512);
    if (!q->rom || !q->pixels) {
        if (err && errlen > 0)
            snprintf(err, (size_t)errlen, "not enough memory for the ROM");
        qn_free(q);
        return NULL;
    }
    memcpy(q->rom, rom, len);
    q->reader = new Mem_File_Reader(q->rom, q->rom_len);
    q->emu.set_sample_rate(sample_rate);
    Auto_File_Reader in(*q->reader);
    if (const char *e = q->emu.load_ines(in)) {
        if (err && errlen > 0)
            snprintf(err, (size_t)errlen, "%s", e);
        qn_free(q);
        return NULL;
    }
    q->emu.set_pixels(q->pixels, 512);
    return q;
}

extern "C" void qn_free(qn_emu *q) {
    if (!q)
        return;
    unsigned char *rom = q->rom;
    Mem_File_Reader *reader = q->reader;
    free(q->pixels);
    q->pixels = NULL;
    q->rom = NULL;
    q->reader = NULL;
    delete q;
    delete reader;
    free(rom);
}

extern "C" const char *qn_error(qn_emu *q) {
    return q && q->error[0] ? q->error : NULL;
}

extern "C" int qn_run(qn_emu *q, int pad, qn_frame *out) {
    if (!q || !out)
        return -1;
    if (const char *e = q->emu.emulate_frame(pad, 0)) {
        set_error(q, e);
        return -1;
    }
    Nes_Emu::frame_t const &f = q->emu.frame();
    out->pixels = f.pixels;
    out->width = Nes_Emu::image_width;
    out->height = Nes_Emu::image_height;
    out->pitch = (int)f.pitch;
    out->top = f.top;
    out->left = Nes_Emu::frame_t::left;
    out->palette = f.palette;
    out->palette_size = f.palette_size;
    return 0;
}

extern "C" int qn_audio(qn_emu *q, short *out, int max) {
    if (!q || !out || max <= 0)
        return 0;
    return (int)q->emu.read_samples(out, max);
}

extern "C" int qn_ram(qn_emu *q, unsigned char *out, int max) {
    if (!q || !out || max <= 0)
        return 0;
    int n = Nes_Emu::low_mem_size;
    if (n > max)
        n = max;
    memcpy(out, q->emu.low_mem(), (size_t)n);
    return n;
}

extern "C" int qn_ram_byte(qn_emu *q, int addr) {
    if (!q || addr < 0 || addr >= Nes_Emu::low_mem_size)
        return -1;
    return q->emu.low_mem()[addr];
}

extern "C" int qn_save_size(qn_emu *q) {
    if (!q || !q->emu.has_battery_ram())
        return 0;
    return (int)Nes_Emu::high_mem_size;
}

extern "C" int qn_save(qn_emu *q, unsigned char *out, int max) {
    int n = qn_save_size(q);
    if (!out || n <= 0 || max <= 0)
        return 0;
    if (n > max)
        n = max;
    memcpy(out, q->emu.high_mem(), (size_t)n);
    return n;
}

extern "C" int qn_load_save(qn_emu *q, const unsigned char *data, int len) {
    if (!q || !data || len <= 0)
        return -1;
    int n = qn_save_size(q);
    if (n <= 0)
        return -1;
    if (len > n)
        len = n;
    memcpy(q->emu.high_mem(), data, (size_t)len);
    return 0;
}
