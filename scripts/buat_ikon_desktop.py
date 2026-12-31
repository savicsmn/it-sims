#!/usr/bin/env python3
"""Ikon desktop monitor IT SIMS, digambar sendiri prosedural.

Bukan logo vendor: tiap ikon bentuk perangkat/aplikasinya.
Keluar: assets/icons/<nama>.png 256x256 transparan.
"""
import math
import os

from PIL import Image, ImageDraw

S = 4  # supersampling
W = 256 * S
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "icons")


def canvas():
    return Image.new("RGBA", (W, W), (0, 0, 0, 0))


def save(img, name):
    os.makedirs(OUT, exist_ok=True)
    img.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, name + ".png"))
    print(name)


def rr(d, box, r, **kw):
    d.rounded_rectangle([v * S for v in box], radius=r * S, **kw)


def rect(d, box, **kw):
    d.rectangle([v * S for v in box], **kw)


def line(d, pts, w, fill):
    d.line([(x * S, y * S) for x, y in pts], width=w * S, fill=fill, joint="curve")


def ellipse(d, box, **kw):
    d.ellipse([v * S for v in box], **kw)


def bg(d, top, bottom):
    for y in range(256):
        t = y / 255
        c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3)) + (255,)
        rect(d, (14, 14 + y * 228 / 256, 242, 15 + y * 228 / 256), fill=c)
    # potong sudut membulat: gambar ulang tepi transparan
    mask = Image.new("L", (W, W), 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([14 * S, 14 * S, 242 * S, 242 * S], radius=44 * S, fill=255)
    return mask


def finish(img, mask, name):
    out = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    out.paste(img, (0, 0), mask)
    d = ImageDraw.Draw(out)
    rr(d, (14, 14, 242, 242), 44, outline=(255, 255, 255, 160), width=3 * S)
    save(out, name)


WHITE = (255, 255, 255, 255)
DARK = (24, 30, 38, 255)


def makrobox():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (245, 146, 32), (196, 82, 8))
    # jendela config
    rr(d, (42, 52, 214, 196), 14, fill=(248, 249, 250, 255))
    rect(d, (42, 52, 214, 82), fill=(222, 226, 230, 255))
    for i, c in enumerate([(240, 90, 80), (245, 190, 70), (90, 200, 110)]):
        ellipse(d, (56 + i * 26, 60, 72 + i * 26, 76), fill=c + (255,))
    rect(d, (42, 82, 96, 196), fill=(232, 235, 238, 255))
    for i in range(4):
        rr(d, (54, 96 + i * 24, 86, 108 + i * 24), 5,
           fill=(245, 146, 32, 255) if i == 0 else (170, 178, 186, 255))
    # router di work area
    line(d, [(128, 150), (112, 112)], 7, DARK)
    line(d, [(186, 150), (202, 112)], 7, DARK)
    ellipse(d, (104, 102, 120, 118), fill=DARK)
    ellipse(d, (194, 102, 210, 118), fill=DARK)
    rr(d, (112, 146, 202, 182), 9, fill=DARK)
    for i in range(4):
        rect(d, (124 + i * 20, 158, 138 + i * 20, 170), fill=(120, 220, 140, 255))
    finish(img, mask, "makrobox")


def tepiomada():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (18, 178, 168), (8, 110, 116))
    # gelombang wifi
    for r, a in [(78, 90), (58, 140), (38, 200)]:
        d.arc([(128 - r) * S, (150 - r) * S, (128 + r) * S, (150 + r) * S],
              start=215, end=325, fill=(255, 255, 255, a), width=11 * S)
    # access point cakram
    ellipse(d, (62, 138, 194, 190), fill=WHITE)
    ellipse(d, (62, 138, 194, 178), fill=(235, 245, 245, 255))
    ellipse(d, (116, 150, 140, 168), fill=(18, 178, 168, 255))
    # node klien
    for x, y in [(52, 204), (118, 214), (184, 204)]:
        line(d, [(128, 186), (x + 10, y)], 5, (255, 255, 255, 200))
        rr(d, (x, y, x + 22, y + 16), 4, fill=WHITE)
    finish(img, mask, "tepiomada")


def olt_chassis(d, accent):
    rr(d, (36, 84, 220, 176), 12, fill=(32, 38, 46, 255))
    rect(d, (36, 84, 220, 108), fill=accent)
    for i in range(6):
        x = 52 + i * 28
        rr(d, (x, 122, x + 20, 146), 4, fill=(14, 18, 22, 255),
           outline=(150, 160, 170, 255), width=2 * S)
        ellipse(d, (x + 6, 152, x + 14, 160), fill=(110, 230, 130, 255))


def wahwei():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (198, 40, 48), (120, 18, 34))
    olt_chassis(d, (230, 70, 70, 255))
    # fiber keluar ke bawah
    for i, x in enumerate([62, 118, 174]):
        line(d, [(x, 176), (x, 200), (128, 222)], 6, (255, 214, 90, 255))
    ellipse(d, (116, 210, 140, 234), fill=(255, 214, 90, 255))
    # gelombang atas
    for r in (30, 48):
        d.arc([(128 - r) * S, (84 - r) * S, (128 + r) * S, (84 + r) * S],
              start=215, end=325, fill=(255, 255, 255, 220), width=8 * S)
    finish(img, mask, "wahwei-olt")


def zetia():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (38, 110, 220), (18, 62, 150))
    # splitter tree: OLT atas, cabang ke ONT
    rr(d, (78, 40, 178, 92), 10, fill=WHITE)
    for i in range(4):
        rect(d, (92 + i * 22, 58, 106 + i * 22, 74), fill=(38, 110, 220, 255))
    line(d, [(128, 92), (128, 122)], 7, WHITE)
    for x in (52, 128, 204):
        line(d, [(128, 122), (x, 152)], 6, (255, 255, 255, 230))
        rr(d, (x - 26, 152, x + 26, 196), 9, fill=(235, 243, 255, 255))
        ellipse(d, (x - 6, 166, x + 6, 178), fill=(70, 210, 120, 255))
        line(d, [(x - 14, 196), (x - 14, 214)], 5, WHITE)
        line(d, [(x + 14, 196), (x + 14, 214)], 5, WHITE)
    finish(img, mask, "zetia-olt")


def browser(d, accent):
    rr(d, (38, 48, 218, 208), 16, fill=(250, 251, 252, 255))
    rect(d, (38, 48, 218, 86), fill=accent)
    ellipse(d, (54, 60, 70, 76), fill=WHITE)
    rr(d, (84, 60, 196, 76), 8, fill=(255, 255, 255, 200))


def fokushis():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (44, 168, 84), (22, 112, 58))
    browser(d, (34, 140, 70, 255))
    # pohon menu kiri + tabel kanan
    rect(d, (52, 100, 104, 194), fill=(226, 240, 230, 255))
    for i in range(4):
        rr(d, (60, 110 + i * 22, 96, 120 + i * 22), 4,
           fill=(44, 168, 84, 255) if i == 1 else (160, 185, 168, 255))
    for i in range(3):
        rr(d, (116, 104 + i * 30, 204, 124 + i * 30), 5,
           fill=(238, 244, 240, 255), outline=(180, 200, 186, 255), width=2 * S)
        ellipse(d, (124, 110 + i * 30, 136, 122 + i * 30), fill=(80, 210, 110, 255))
    finish(img, mask, "fokushis-olt")


def esgeku():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (128, 82, 214), (78, 44, 160))
    browser(d, (104, 64, 190, 255))
    # globe + port PON
    ellipse(d, (58, 102, 130, 174), outline=(104, 64, 190, 255), width=7 * S)
    d.arc([58 * S, 102 * S, 130 * S, 174 * S], 90, 270, fill=(104, 64, 190, 255), width=5 * S)
    line(d, [(58, 138), (130, 138)], 5, (104, 64, 190, 255))
    for i in range(3):
        y = 108 + i * 30
        rr(d, (146, y, 204, y + 20), 6, fill=(240, 236, 252, 255),
           outline=(170, 150, 220, 255), width=2 * S)
        ellipse(d, (154, y + 6, 164, y + 16), fill=(90, 220, 130, 255))
    finish(img, mask, "esgeku-olt")


def terminal():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (44, 52, 62), (16, 20, 26))
    rr(d, (36, 54, 220, 202), 14, fill=(10, 14, 18, 255),
       outline=(110, 125, 140, 255), width=3 * S)
    rect(d, (36, 54, 220, 84), fill=(52, 62, 74, 255))
    for i, c in enumerate([(240, 90, 80), (245, 190, 70), (90, 200, 110)]):
        ellipse(d, (50 + i * 26, 62, 66 + i * 26, 78), fill=c + (255,))
    # prompt >_
    line(d, [(62, 112), (96, 134), (62, 156)], 13, (90, 230, 140, 255))
    rect(d, (112, 148, 162, 160), fill=(90, 230, 140, 255))
    for i, w in enumerate([120, 86]):
        rr(d, (62, 172 + i * 0, 62 + w, 182), 5, fill=(120, 140, 155, 255))
    finish(img, mask, "terminal")


def store():
    img = canvas(); d = ImageDraw.Draw(img)
    mask = bg(d, (240, 176, 32), (205, 120, 10))
    # keranjang
    line(d, [(44, 74), (70, 74), (88, 168)], 12, WHITE)
    pts = [(84, 96), (212, 96), (196, 168), (96, 168)]
    d.polygon([(x * S, y * S) for x, y in pts], fill=(255, 255, 255, 235))
    for i in range(4):
        x = 106 + i * 26
        line(d, [(x, 104), (x - 4, 160)], 7, (205, 120, 10, 255))
    line(d, [(90, 128), (204, 128)], 7, (205, 120, 10, 255))
    # kotak rack di keranjang
    rr(d, (112, 52, 188, 96), 8, fill=DARK)
    for i in range(3):
        ellipse(d, (124 + i * 24, 68, 136 + i * 24, 80), fill=(110, 230, 130, 255))
    ellipse(d, (96, 186, 122, 212), fill=WHITE)
    ellipse(d, (176, 186, 202, 212), fill=WHITE)
    finish(img, mask, "store")


def krom():
    img = canvas(); d = ImageDraw.Draw(img)
    box = [28 * S, 28 * S, 228 * S, 228 * S]
    d.pieslice(box, start=-90, end=30, fill=(234, 67, 53, 255))
    d.pieslice(box, start=30, end=150, fill=(251, 188, 5, 255))
    d.pieslice(box, start=150, end=270, fill=(52, 168, 83, 255))
    d.ellipse(box, outline=(255, 255, 255, 200), width=6 * S)
    d.ellipse([88 * S, 88 * S, 168 * S, 168 * S], fill=(66, 133, 244, 255),
              outline=(255, 255, 255, 255), width=10 * S)
    save(img, "krom")


if __name__ == "__main__":
    makrobox(); tepiomada(); wahwei(); zetia()
    fokushis(); esgeku(); terminal(); store(); krom()
