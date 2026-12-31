#!/usr/bin/env python3
"""Logo IT SIMS, digambar sendiri prosedural (flat console, anti AI slop).

Bentuk: kotak console gelap berborder, tiga unit rack bertumpuk dengan
LED hijau/teal/oranye dan garis port, teks IT SIMS di bawah unit.
Bukan logo vendor mana pun.

Keluar:
- assets/icons/logo-it-sims.png (512x512, dipakai homepage)
- android/app/src/main/res/mipmap-*/ic_launcher.png (ikon aplikasi)
"""
import base64
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(__file__), "..")
S = 4  # supersampling
W = 512 * S

BG = (11, 16, 19, 255)        # theme BG
PANEL = (19, 26, 31, 255)     # theme PANEL
BORDER = (60, 85, 99, 255)    # theme BUTTON_BORDER
ACCENT = (46, 199, 179, 255)  # teal
OK = (89, 217, 133, 255)      # hijau LED
WARM = (242, 158, 56, 255)    # oranye LED
TEXT = (237, 245, 247, 255)
DIM = (168, 186, 199, 255)


def font(size):
    path = os.path.join(ROOT, "assets", "fonts", "NotoSans-Regular.ttf")
    return ImageFont.truetype(path, size * S)


def draw_logo():
    img = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    def rr(box, r, **kw):
        d.rounded_rectangle([v * S for v in box], radius=r * S, **kw)

    def rect(box, **kw):
        d.rectangle([v * S for v in box], **kw)

    # Badan console.
    rr([16, 16, 496, 496], 56, fill=BG, outline=BORDER, width=6 * S)
    # Header console: tiga LED.
    for i, color in enumerate([OK, ACCENT, WARM]):
        x = 56 + i * 44
        rr([x, 52, x + 24, 76], 6, fill=color)
    # Garis header.
    rect([56, 104, 456, 110], fill=BORDER)

    # Tiga unit rack bertumpuk.
    leds = [OK, ACCENT, WARM]
    for i in range(3):
        y = 140 + i * 78
        rr([56, y, 456, y + 58], 10, fill=PANEL, outline=BORDER, width=4 * S)
        # LED unit.
        rr([80, y + 17, 104, y + 41], 6, fill=leds[i])
        # Garis port.
        for j in range(4):
            x = 140 + j * 52
            rect([x, y + 20, x + 34, y + 38], fill=BORDER)
        # Ventilasi kanan.
        for j in range(3):
            x = 372 + j * 24
            rect([x, y + 14, x + 10, y + 44], fill=DIM)

    # Teks nama.
    label = "IT SIMS"
    f = font(64)
    box = d.textbbox((0, 0), label, font=f)
    tw = (box[2] - box[0]) / S
    d.text(((512 - tw) / 2 * S, 392 * S), label, font=f, fill=TEXT)
    return img


def main():
    img = draw_logo()
    out = os.path.join(ROOT, "assets", "icons", "logo-it-sims.png")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    img.resize((512, 512), Image.LANCZOS).save(out)
    # Salinan .b64 mengikuti pola aset biner repo.
    with open(out, "rb") as fh:
        data = fh.read()
    with open(out + ".b64", "wb") as fh:
        fh.write(base64.b64encode(data))
    print("logo-it-sims.png")

    sizes = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }
    for folder, size in sizes.items():
        path = os.path.join(
            ROOT, "android", "app", "src", "main", "res", folder, "ic_launcher.png"
        )
        os.makedirs(os.path.dirname(path), exist_ok=True)
        img.resize((size, size), Image.LANCZOS).save(path)
        print(folder, size)


if __name__ == "__main__":
    main()
