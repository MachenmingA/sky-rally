"""Build modern sans-serif text bitmaps (HD 32x32/16x24 & Lite 12x12) plus the logo."""
from pathlib import Path
from struct import pack
from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT = Path(__file__).resolve().parent / 'src'
source = ''.join(
    p.read_text(encoding='utf-8')
    for p in OUT.glob('*.rs')
    if p.name not in ('chars.rs', 'logo.rs')
)
used = ''.join(sorted(set(c for c in source if '\u4e00' <= c <= '\u9fff')))


def render_centered(font, ch, w, h, thresh, baseline_offset=0):
    img = Image.new('L', (w, h), 0)
    draw = ImageDraw.Draw(img)
    bbox = draw.textbbox((0, 0), ch, font=font)
    gw, gh = bbox[2] - bbox[0], bbox[3] - bbox[1]
    if gw > 0 and gh > 0:
        x = (w - gw) // 2 - bbox[0]
        y = (h - gh) // 2 - bbox[1] + baseline_offset
        draw.text((x, y), ch, font=font, fill=255)
    return img.point(lambda v: 1 if v >= thresh else 0, mode='1')


# Lite CJK: 12x12 Microsoft YaHei (clean sans-serif strokes instead of Songti).
font_lite = ImageFont.truetype('C:/Windows/Fonts/msyh.ttc', 11)
payload = bytearray()
for char in used:
    img = render_centered(font_lite, char, 12, 12, thresh=92)
    for y in range(12):
        bits = sum(int(bool(img.getpixel((x, y)))) << x for x in range(12))
        payload.extend(pack('<H', bits))
(OUT / 'text.bin').write_bytes(payload)

# HD CJK: 32x32 Microsoft YaHei Bold for SS=3 (1440x810).
font_hd = ImageFont.truetype('C:/Windows/Fonts/msyhbd.ttc', 28)
payload_hd = bytearray()
for char in used:
    img = render_centered(font_hd, char, 32, 32, thresh=116)
    for y in range(32):
        bits = sum(int(bool(img.getpixel((x, y)))) << x for x in range(32))
        payload_hd.extend(pack('<I', bits))
(OUT / 'text_hd.bin').write_bytes(payload_hd)

# HD ASCII: 16x24 Segoe UI Bold (aligned to CJK baseline for SS=3).
for fname in ('segoeuib.ttf', 'bahnschrift.ttf', 'arialbd.ttf'):
    fpath = Path('C:/Windows/Fonts') / fname
    if fpath.exists():
        font_ascii = ImageFont.truetype(str(fpath), 24)
        break
payload_ascii = bytearray()
for code in range(32, 127):
    ch = chr(code)
    img = Image.new('L', (16, 24), 0)
    if ch != ' ':
        draw = ImageDraw.Draw(img)
        bbox = draw.textbbox((0, 0), ch, font=font_ascii)
        gw = bbox[2] - bbox[0]
        x = (16 - gw) // 2 - bbox[0]
        # Shared typographic anchor (baseline near y=20) so digits & CJK match weight.
        ref_top = draw.textbbox((0, 0), 'H', font=font_ascii)[1]
        ref_bot = draw.textbbox((0, 0), 'H', font=font_ascii)[3]
        y = 20 - ref_bot if (ref_bot - ref_top) > 0 else 1
        draw.text((x, y), ch, font=font_ascii, fill=255)
    mask = img.point(lambda v: 1 if v >= 112 else 0, mode='1')
    for y in range(24):
        bits = sum(int(bool(mask.getpixel((x, y)))) << x for x in range(16))
        payload_ascii.extend(pack('<H', bits))
(OUT / 'ascii_hd.bin').write_bytes(payload_ascii)

(OUT / 'chars.rs').write_text(
    'const CODES: &[u16] = &[' + ','.join(str(ord(c)) for c in used) + '];\n'
    '#[cfg(not(hd))]\n'
    'const TEXT: &[u8] = include_bytes!("text.bin");\n'
    '#[cfg(hd)]\n'
    'const TEXT_HD: &[u8] = include_bytes!("text_hd.bin");\n'
    '#[cfg(hd)]\n'
    'const ASCII_HD: &[u8] = include_bytes!("ascii_hd.bin");\n',
    encoding='utf-8',
)

# Custom logo lettering. The glyphs are polygonal so their edges stay sharp at 1x.
logo = Image.new('L', (174, 84))
d = ImageDraw.Draw(logo)


def poly(xy):
    pts = [(round(x + 17 + (55 - y) * 0.208), round(y + 6 - x * 0.040)) for x, y in xy]
    d.polygon(pts, 255)


# 逐
poly([(3, 1), (14, 1), (20, 13), (9, 13)])
poly([(-3, 21), (15, 21), (15, 40), (22, 45), (70, 45), (66, 54), (19, 54), (9, 48), (-1, 56), (-1, 45), (5, 39), (5, 29), (-6, 29)])
poly([(22, 2), (67, 2), (63, 10), (46, 10), (37, 16), (21, 18), (22, 12), (30, 9), (19, 9)])
poly([(38, 11), (47, 11), (52, 22), (52, 37), (47, 42), (33, 42), (36, 36), (42, 36), (43, 32), (43, 23)])
poly([(40, 15), (45, 19), (30, 26), (18, 27), (20, 21), (27, 20)])
poly([(44, 23), (46, 29), (29, 37), (16, 38), (20, 31), (27, 30)])
poly([(60, 13), (70, 13), (56, 24), (69, 38), (57, 38), (48, 25), (48, 21)])
# 风
poly([(79, 2), (131, 2), (132, 38), (142, 34), (140, 47), (130, 55), (122, 51), (120, 11), (89, 11), (89, 35), (82, 52), (69, 55), (78, 33)])
poly([(92, 15), (102, 15), (107, 23), (111, 14), (120, 14), (113, 31), (122, 47), (111, 47), (107, 39), (96, 51), (84, 51), (101, 31)])
# Fast watercolor-style speed notches.
poly([(-12, 33), (4, 33), (0, 36), (-15, 36)])
poly([(-8, 39), (3, 39), (0, 41), (-10, 41)])
poly([(-3, 55), (63, 57), (58, 60), (2, 59)])
logo = logo.crop((0, 0, 174, 70))
out = Image.new('L', logo.size)


def lay(mask, v, dx=0, dy=0):
    out.paste(Image.new('L', mask.size, v), (dx, dy), mask)


wide = logo.filter(ImageFilter.MaxFilter(7))
thin = logo.filter(ImageFilter.MaxFilter(3))
lay(wide, 1, -2, 5)
lay(wide, 2, -1, 3)
lay(wide, 1)
lay(thin, 3, 0, 1)
lay(logo, 4)
for y in range(out.height):
    for x in range(out.width):
        if out.getpixel((x, y)) == 4 and y + x * 0.04 > 43:
            out.putpixel((x, y), 5)
data = bytearray()
for y in range(out.height):
    x = 0
    while x < out.width:
        nx = x + 1
        pix = out.getpixel((x, y))
        while nx < out.width and out.getpixel((nx, y)) == pix:
            nx += 1
        while x < nx:
            length = min(31, nx - x)
            data.append(pix * 32 + length)
            x += length
        x = nx
(OUT / 'title.bin').write_bytes(data)
print('Glyphs', len(used), 'Text', len(payload), 'TextHD', len(payload_hd), 'AsciiHD', len(payload_ascii), 'Logo', len(data))
