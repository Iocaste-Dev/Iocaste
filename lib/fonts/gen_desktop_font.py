#!/usr/bin/env python3
"""Regenerates src/runtime/desktop_font.h: 8x16 antialiased ASCII glyphs rendered from DejaVu Sans Mono
(Bitstream Vera licence, free to embed; see LICENSE-DejaVu.txt in the DejaVu distribution).
Needs Pillow. Usage: python3 lib/fonts/gen_desktop_font.py [path/to/DejaVuSansMono.ttf]"""
import sys
from PIL import Image, ImageDraw, ImageFont

ttf = sys.argv[1] if len(sys.argv) > 1 else "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
font = ImageFont.truetype(ttf, 13)
W, H = 8, 16
out = ["/* 8x16 antialiased glyphs for ASCII 32..126, rendered from DejaVu Sans Mono (Bitstream Vera licence: free to embed). */",
       "static const unsigned char ioc_font[95][128] = {"]
for code in range(32, 127):
    im = Image.new("L", (W, H), 0)
    ImageDraw.Draw(im).text((0, 1), chr(code), font=font, fill=255)
    px = im.tobytes()
    out.append("{" + ",".join(str(v) for v in px) + "},")
out.append("};")
open("src/runtime/desktop_font.h", "w").write("\n".join(out) + "\n")
print("wrote src/runtime/desktop_font.h")
