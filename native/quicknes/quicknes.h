/* The C boundary over QuickNES, for gh0st-famidash. */
#ifndef GH0ST_QUICKNES_H
#define GH0ST_QUICKNES_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct qn_emu qn_emu;

typedef struct {
    const unsigned char *pixels; /* 256x240, the active image's top left */
    int width;
    int height;
    int pitch;
    int top;
    int left;
    const short *palette; /* palette_size NES colour indices */
    int palette_size;
} qn_frame;

qn_emu *qn_new(const unsigned char *rom, size_t len, int sample_rate,
               char *err, int errlen);
void qn_free(qn_emu *emu);

/* NULL when the last call was fine, otherwise a message that lives until
   the next call. */
const char *qn_error(qn_emu *emu);

/* One video frame with the pad bit mask: A 1, B 2, Select 4, Start 8,
   Up 16, Down 32, Left 64, Right 128. */
int qn_run(qn_emu *emu, int pad, qn_frame *out);

/* The frame's mono 16-bit samples, at the rate given to qn_new. */
int qn_audio(qn_emu *emu, short *out, int max);

/* The console's 2 KB of low RAM. */
int qn_ram(qn_emu *emu, unsigned char *out, int max);
int qn_ram_byte(qn_emu *emu, int addr);

/* The battery-backed save, or zero bytes when the cart has none. */
int qn_save_size(qn_emu *emu);
int qn_save(qn_emu *emu, unsigned char *out, int max);
int qn_load_save(qn_emu *emu, const unsigned char *data, int len);

#ifdef __cplusplus
}
#endif

#endif
