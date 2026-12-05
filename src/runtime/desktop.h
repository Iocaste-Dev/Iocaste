/* ---- Ioc.Desktop: software renderer (only added to programs that use Canvas) ---- */
typedef struct { int ioc_cls; int32_t w; int32_t h; uint32_t *px; } ioc_cv;

static void ioc_cv_init(ioc_cv *c, int32_t w, int32_t h) {
    if (w < 1) w = 1;
    if (h < 1) h = 1;
    if (w > 16384 || h > 16384) ioc_panic("canvas too large");
    c->w = w;
    c->h = h;
    c->px = (uint32_t *)ioc_zalloc(sizeof(uint32_t) * (size_t)w * (size_t)h);
    for (int64_t i = 0; i < (int64_t)w * h; i++) c->px[i] = 0xFF000000u;
}
static int64_t ioc_clamp255(int64_t v) { return v < 0 ? 0 : (v > 255 ? 255 : v); }
static uint32_t ioc_cv_rgb(int64_t r, int64_t g, int64_t b) {
    return ((uint32_t)ioc_clamp255(r) << 16) | ((uint32_t)ioc_clamp255(g) << 8) | (uint32_t)ioc_clamp255(b);
}
static void ioc_cv_clear(ioc_cv *c, uint32_t col) {
    for (int64_t i = 0; i < (int64_t)c->w * c->h; i++) c->px[i] = 0xFF000000u | col;
}
static void ioc_cv_set_pixel(ioc_cv *c, int32_t x, int32_t y, uint32_t col) {
    if (x < 0 || y < 0 || x >= c->w || y >= c->h) return;
    c->px[(int64_t)y * c->w + x] = 0xFF000000u | col;
}
static uint32_t ioc_cv_get_pixel(ioc_cv *c, int32_t x, int32_t y) {
    if (x < 0 || y < 0 || x >= c->w || y >= c->h) return 0;
    return c->px[(int64_t)y * c->w + x] & 0xFFFFFFu;
}
static void ioc_cv_fill_rect(ioc_cv *c, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t col) {
    int64_t x0 = x, y0 = y, x1 = (int64_t)x + w, y1 = (int64_t)y + h;
    if (x0 < 0) x0 = 0;
    if (y0 < 0) y0 = 0;
    if (x1 > c->w) x1 = c->w;
    if (y1 > c->h) y1 = c->h;
    for (int64_t yy = y0; yy < y1; yy++)
        for (int64_t xx = x0; xx < x1; xx++) c->px[yy * c->w + xx] = 0xFF000000u | col;
}
static void ioc_cv_draw_rect(ioc_cv *c, int32_t x, int32_t y, int32_t w, int32_t h, uint32_t col) {
    if (w <= 0 || h <= 0) return;
    ioc_cv_fill_rect(c, x, y, w, 1, col);
    ioc_cv_fill_rect(c, x, y + h - 1, w, 1, col);
    ioc_cv_fill_rect(c, x, y, 1, h, col);
    ioc_cv_fill_rect(c, x + w - 1, y, 1, h, col);
}
static void ioc_cv_draw_line(ioc_cv *c, int32_t x0, int32_t y0, int32_t x1, int32_t y1, uint32_t col) {
    int64_t dx = x1 > x0 ? x1 - x0 : x0 - x1, dy = y1 > y0 ? y1 - y0 : y0 - y1;
    int64_t sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1, err = dx - dy;
    int64_t x = x0, y = y0;
    for (;;) {
        ioc_cv_set_pixel(c, (int32_t)x, (int32_t)y, col);
        if (x == x1 && y == y1) break;
        int64_t e2 = 2 * err;
        if (e2 > -dy) { err -= dy; x += sx; }
        if (e2 < dx) { err += dx; y += sy; }
    }
}
static void ioc_cv_fill_circle(ioc_cv *c, int32_t cx, int32_t cy, int32_t r, uint32_t col) {
    if (r < 0) return;
    for (int64_t dy = -(int64_t)r; dy <= r; dy++) {
        int64_t span = 0;
        while ((span + 1) * (span + 1) + dy * dy <= (int64_t)r * r) span++;
        ioc_cv_fill_rect(c, (int32_t)(cx - span), (int32_t)(cy + dy), (int32_t)(2 * span + 1), 1, col);
    }
}
static void ioc_cv_draw_circle(ioc_cv *c, int32_t cx, int32_t cy, int32_t r, uint32_t col) {
    if (r < 0) return;
    int64_t x = r, y = 0, err = 1 - r;
    while (x >= y) {
        ioc_cv_set_pixel(c, (int32_t)(cx + x), (int32_t)(cy + y), col); ioc_cv_set_pixel(c, (int32_t)(cx - x), (int32_t)(cy + y), col);
        ioc_cv_set_pixel(c, (int32_t)(cx + x), (int32_t)(cy - y), col); ioc_cv_set_pixel(c, (int32_t)(cx - x), (int32_t)(cy - y), col);
        ioc_cv_set_pixel(c, (int32_t)(cx + y), (int32_t)(cy + x), col); ioc_cv_set_pixel(c, (int32_t)(cx - y), (int32_t)(cy + x), col);
        ioc_cv_set_pixel(c, (int32_t)(cx + y), (int32_t)(cy - x), col); ioc_cv_set_pixel(c, (int32_t)(cx - y), (int32_t)(cy - x), col);
        y++;
        if (err < 0) err += 2 * y + 1; else { x--; err += 2 * (y - x) + 1; }
    }
}
static int32_t ioc_cv_text_width(ioc_cv *c, ioc_string s, int32_t scale) {
    (void)c;
    if (scale < 1) scale = 1;
    return ioc_strlen(s) * 8 * scale;
}
static void ioc_cv_draw_text(ioc_cv *c, int32_t x, int32_t y, ioc_string s, uint32_t col, int32_t scale) {
    if (scale < 1) scale = 1;
    int64_t pen = x;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) {
        if ((*p & 0xC0) == 0x80) continue; /* continuation byte of a multi-byte character */
        int g = (*p >= 32 && *p < 127) ? *p - 32 : '?' - 32;
        for (int gy = 0; gy < 16; gy++)
            for (int gx = 0; gx < 8; gx++) {
                unsigned a = ioc_font[g][gy * 8 + gx];
                if (!a) continue;
                for (int sy = 0; sy < scale; sy++)
                    for (int sx = 0; sx < scale; sx++) {
                        int64_t px = pen + (int64_t)gx * scale + sx, py = (int64_t)y + (int64_t)gy * scale + sy;
                        if (px < 0 || py < 0 || px >= c->w || py >= c->h) continue;
                        uint32_t d = c->px[py * c->w + px];
                        uint32_t o = 0xFF000000u;
                        for (int sh = 0; sh <= 16; sh += 8) {
                            unsigned dc = (d >> sh) & 255, sc = (col >> sh) & 255;
                            o |= (uint32_t)((dc * (255 - a) + sc * a + 127) / 255) << sh;
                        }
                        c->px[py * c->w + px] = o;
                    }
            }
        pen += 8 * scale;
    }
}

/* ---- PNG output (stored deflate blocks: big files, but no compression code and always valid) */
static uint32_t ioc_crc_table[256];
static void ioc_crc_init(void) {
    for (uint32_t n = 0; n < 256; n++) {
        uint32_t c = n;
        for (int k = 0; k < 8; k++) c = (c & 1) ? 0xEDB88320u ^ (c >> 1) : c >> 1;
        ioc_crc_table[n] = c;
    }
}
static uint32_t ioc_crc(uint32_t crc, const unsigned char *b, size_t n) {
    crc = ~crc;
    for (size_t i = 0; i < n; i++) crc = ioc_crc_table[(crc ^ b[i]) & 255] ^ (crc >> 8);
    return ~crc;
}
static void ioc_be32(unsigned char *o, uint32_t v) { o[0] = (unsigned char)(v >> 24); o[1] = (unsigned char)(v >> 16); o[2] = (unsigned char)(v >> 8); o[3] = (unsigned char)v; }
static void ioc_png_chunk(FILE *f, const char *type, const unsigned char *data, uint32_t n) {
    unsigned char hdr[8], tail[4];
    ioc_be32(hdr, n);
    memcpy(hdr + 4, type, 4);
    fwrite(hdr, 1, 8, f);
    if (n) fwrite(data, 1, n, f);
    uint32_t crc = ioc_crc(0, (const unsigned char *)type, 4);
    if (n) crc = ioc_crc(crc, data, n);
    ioc_be32(tail, crc);
    fwrite(tail, 1, 4, f);
}
static bool ioc_cv_save(ioc_cv *c, ioc_string path) {
    FILE *f = fopen(path, "wb");
    if (!f) return false;
    ioc_crc_init();
    size_t rowlen = (size_t)c->w * 3 + 1, rawlen = rowlen * (size_t)c->h;
    unsigned char *raw = (unsigned char *)ioc_alloc(rawlen);
    for (int32_t y = 0; y < c->h; y++) {
        unsigned char *r = raw + rowlen * (size_t)y;
        *r++ = 0;
        for (int32_t x = 0; x < c->w; x++) {
            uint32_t p = c->px[(int64_t)y * c->w + x];
            *r++ = (unsigned char)(p >> 16); *r++ = (unsigned char)(p >> 8); *r++ = (unsigned char)p;
        }
    }
    size_t blocks = (rawlen + 65534) / 65535;
    size_t zlen = 2 + rawlen + blocks * 5 + 4;
    unsigned char *z = (unsigned char *)ioc_alloc(zlen);
    size_t at = 0;
    z[at++] = 0x78; z[at++] = 0x01;
    uint32_t s1 = 1, s2 = 0;
    for (size_t i = 0; i < rawlen; i++) { s1 = (s1 + raw[i]) % 65521u; s2 = (s2 + s1) % 65521u; }
    for (size_t off = 0; off < rawlen; off += 65535) {
        size_t n = rawlen - off < 65535 ? rawlen - off : 65535;
        z[at++] = (off + n >= rawlen) ? 1 : 0;
        z[at++] = (unsigned char)(n & 255); z[at++] = (unsigned char)(n >> 8);
        z[at++] = (unsigned char)(~n & 255); z[at++] = (unsigned char)((~n >> 8) & 255);
        memcpy(z + at, raw + off, n);
        at += n;
    }
    ioc_be32(z + at, (s2 << 16) | s1);
    at += 4;
    static const unsigned char sig[8] = { 137, 80, 78, 71, 13, 10, 26, 10 };
    unsigned char ihdr[13];
    ioc_be32(ihdr, (uint32_t)c->w); ioc_be32(ihdr + 4, (uint32_t)c->h);
    ihdr[8] = 8; ihdr[9] = 2; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
    fwrite(sig, 1, 8, f);
    ioc_png_chunk(f, "IHDR", ihdr, 13);
    ioc_png_chunk(f, "IDAT", z, (uint32_t)at);
    ioc_png_chunk(f, "IEND", NULL, 0);
    free(raw);
    free(z);
    return fclose(f) == 0;
}
