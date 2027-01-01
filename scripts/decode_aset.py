#!/usr/bin/env python3
"""Kembalikan aset biner dari salinan base64-nya.

Sebagian aset biner (ikon PNG, model GLB, font TTF) disimpan di repo
sebagai file teks `.b64` supaya bisa ter-push lewat jalur teks.
Script ini men-decode semuanya kembali ke file aslinya; aman dijalankan
berulang kali. Hanya memakai pustaka standar Python.
"""
import base64
import os
import sys

ROOT = os.path.join(os.path.dirname(__file__), "..")
DIRS = ["assets/icons", "assets/models", "assets/models/textures", "assets/fonts"] + [
    f"android/app/src/main/res/mipmap-{d}"
    for d in ["mdpi", "hdpi", "xhdpi", "xxhdpi", "xxxhdpi"]
]


def main() -> int:
    count = 0
    for rel in DIRS:
        folder = os.path.join(ROOT, rel)
        if not os.path.isdir(folder):
            continue
        for name in sorted(os.listdir(folder)):
            if not name.endswith(".b64"):
                continue
            src = os.path.join(folder, name)
            dst = os.path.join(folder, name[:-4])
            with open(src, "rb") as fh:
                data = base64.b64decode(fh.read())
            if os.path.exists(dst):
                with open(dst, "rb") as fh:
                    if fh.read() == data:
                        continue
            with open(dst, "wb") as fh:
                fh.write(data)
            count += 1
            print(f"[decode-aset] {rel}/{name[:-4]}")
    print(f"[decode-aset] {count} file dipulihkan")
    return 0


if __name__ == "__main__":
    sys.exit(main())
