#!/usr/bin/env python3
"""Optimasi aset model untuk GPU mobile (Mali/Adreno kelas bawah).

- Material silkscreen BLEND + doubleSided -> MASK (alphaCutoff
  0.5, satu sisi): menghilangkan pass transparan, sorting, dan
  overdraw yang berat di Mali-G52.
- Buang normalTexture dan metallicRoughnessTexture: tiap
  fragmen PBR cukup sampling baseColor, memori tekstur turun.
- Kecilkan tekstur: lebar maks 1024, tinggi maks 256 untuk
  label/silkscreen lebar; tekstur lain maks 512x512.

Idempotent: aman dijalankan berulang.
"""
import glob
import json
import os

try:
    from PIL import Image
except ImportError:
    Image = None

ROOT = os.path.join(os.path.dirname(__file__), "..")
MODELS = os.path.join(ROOT, "assets", "models")


def optimasi_gltf(path):
    with open(path) as f:
        data = json.load(f)
    berubah = 0
    for mat in data.get("materials", []):
        if mat.get("alphaMode") == "BLEND":
            mat["alphaMode"] = "MASK"
            mat["alphaCutoff"] = 0.5
            mat.pop("doubleSided", None)
            berubah += 1
        if mat.pop("normalTexture", None) is not None:
            berubah += 1
        pbr = mat.get("pbrMetallicRoughness", {})
        if pbr.pop("metallicRoughnessTexture", None) is not None:
            # Faktor skalar yang masuk akal sesudah tekstur dibuang.
            pbr["roughnessFactor"] = 0.6
            pbr["metallicFactor"] = 0.1
            berubah += 1
    if berubah:
        # Tulis atomik: build yang terputus di tengah tidak boleh
        # meninggalkan glTF korup yang membuat game crash startup.
        tmp = path + ".tmp"
        with open(tmp, "w") as f:
            json.dump(data, f, separators=(",", ":"))
        os.replace(tmp, path)
    return berubah


def optimasi_tekstur(path):
    if Image is None:
        return None
    with Image.open(path) as im:
        w, h = im.size
        # Label/silkscreen lebar: 1024x256 cukup tajam di HP.
        if w > 1024 or h > 512:
            skala = min(1024 / w, 256 / h) if w > h * 2 else min(512 / w, 512 / h)
            baru = (max(1, round(w * skala)), max(1, round(h * skala)))
            tmp = path + ".tmp.png"
            im.resize(baru, Image.LANCZOS).save(tmp, optimize=True)
            os.replace(tmp, path)
            return (w, h), baru
    return None


def main():
    total_mat = 0
    for path in sorted(glob.glob(os.path.join(MODELS, "*.gltf"))):
        total_mat += optimasi_gltf(path)
    total_tex = 0
    for path in sorted(glob.glob(os.path.join(MODELS, "textures", "*.png"))):
        if optimasi_tekstur(path):
            total_tex += 1
    print(f"material dioptimasi: {total_mat}, tekstur dikecilkan: {total_tex}")


if __name__ == "__main__":
    main()
