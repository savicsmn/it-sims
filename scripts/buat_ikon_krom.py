#!/usr/bin/env python3
"""Ikon toolbar browser Krom, digambar sendiri prosedural.

Bukan logo Chrome: ikon garis abu ala toolbar browser.
Keluar: assets/icons/krom-<nama>.png 96x96 transparan.
"""
import math
import os

from PIL import Image, ImageDraw

S = 4
W = 96 * S
OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "icons")
GRAY = (95, 99, 104, 255)
BLUE = (26, 115, 232, 255)


def canvas():
    return Image.new("RGBA", (W, W), (0, 0, 0, 0))


def save(img, name):
    os.makedirs(OUT, exist_ok=True)
    img.resize((96, 96), Image.LANCZOS).save(
        os.path.join(OUT, "krom-" + name + ".png")
    )
    print(name)


def line(d, pts, width=7, fill=GRAY):
    d.line([(x * S, y * S) for x, y in pts], fill=fill, width=width * S, joint="curve")


def back():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(62, 20), (34, 48), (62, 76)])
    save(img, "back")


def forward():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(34, 20), (62, 48), (34, 76)])
    save(img, "forward")


def reload_icon():
    img = canvas(); d = ImageDraw.Draw(img)
    d.arc([22 * S, 22 * S, 74 * S, 74 * S], start=40, end=330, fill=GRAY, width=7 * S)
    d.polygon([(74 * S, 14 * S), (74 * S, 38 * S), (54 * S, 26 * S)], fill=GRAY)
    save(img, "reload")


def home():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(18, 46), (48, 18), (78, 46)])
    line(d, [(28, 40), (28, 78), (68, 78), (68, 40)])
    save(img, "home")


def search():
    img = canvas(); d = ImageDraw.Draw(img)
    d.ellipse([20 * S, 20 * S, 64 * S, 64 * S], outline=GRAY, width=7 * S)
    line(d, [(58, 58), (78, 78)])
    save(img, "search")


def star_points(cx=48, cy=50, r=30):
    pts = []
    for i in range(10):
        ang = -math.pi / 2 + i * math.pi / 5
        rad = r if i % 2 == 0 else r * 0.45
        pts.append(((cx + rad * math.cos(ang)) * S, (cy + rad * math.sin(ang)) * S))
    return pts


def star():
    img = canvas(); d = ImageDraw.Draw(img)
    d.polygon(star_points(), outline=GRAY, width=6 * S)
    save(img, "star")


def star_filled():
    img = canvas(); d = ImageDraw.Draw(img)
    d.polygon(star_points(), fill=BLUE)
    save(img, "star-filled")


def menu():
    img = canvas(); d = ImageDraw.Draw(img)
    for cy in (24, 48, 72):
        d.ellipse([(48 - 6) * S, (cy - 6) * S, (48 + 6) * S, (cy + 6) * S], fill=GRAY)
    save(img, "menu")


def plus():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(48, 26), (48, 70)])
    line(d, [(26, 48), (70, 48)])
    save(img, "plus")


def close():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(30, 30), (66, 66)], width=6)
    line(d, [(66, 30), (30, 66)], width=6)
    save(img, "close")


def minimize():
    img = canvas(); d = ImageDraw.Draw(img)
    line(d, [(28, 52), (68, 52)], width=6)
    save(img, "minimize")


def maximize():
    img = canvas(); d = ImageDraw.Draw(img)
    d.rectangle([30 * S, 30 * S, 66 * S, 66 * S], outline=GRAY, width=6 * S)
    save(img, "maximize")


def backspace():
    img = canvas(); d = ImageDraw.Draw(img)
    d.polygon(
        [(34 * S, 26 * S), (76 * S, 26 * S), (76 * S, 70 * S),
         (34 * S, 70 * S), (18 * S, 48 * S)],
        outline=GRAY, width=6 * S,
    )
    line(d, [(46, 38), (64, 58)], width=6)
    line(d, [(64, 38), (46, 58)], width=6)
    save(img, "backspace")


if __name__ == "__main__":
    back(); forward(); reload_icon(); home(); search()
    star(); star_filled(); menu(); plus(); close()
    minimize(); maximize(); backspace()
