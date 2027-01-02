#!/usr/bin/env python3
"""Optimasi aset model untuk GPU mobile (Mali/Adreno kelas bawah).

- Material silkscreen BLEND + doubleSided -> MASK (alphaCutoff
  0.5, satu sisi): menghilangkan pass transparan, sorting, dan
  overdraw yang berat di Mali-G52.
- Buang normalTexture dan metallicRoughnessTexture, lalu buang
  image/texture yang tidak lagi dirujuk material mana pun dari
  glTF (loader tetap men-decode image yang terdaftar walau tidak
  dipakai material).
- Kecilkan tekstur keras: label/silkscreen lebar maks 512x128,
  tekstur lain maks 256x256. Alasan terukur: 141 tekstur unik
  model startup = ~231 MB RGBA ter-decode pada ukuran asli,
  ~96 MB pada cap lama 1024x256/512, dan ~19 MB pada cap ini.
  Di preset Rendah/Sedang tekstur toh dibuang sesudah merge
  mesh; label 512px masih terbaca di layar HP.

Pillow WAJIB: tanpa PIL script gagal keras. Sebelumnya shrink
dilewati diam-diam bila PIL tidak ada di mesin build, sehingga
APK bisa terkirim dengan tekstur ukuran penuh dan force close
di HP tanpa ada yang sadar.

Idempotent: aman dijalankan berulang.
"""
import glob
import json
import os
import sys

try:
    from PIL import Image
except ImportError:
    print(
        "[optimasi-aset] Pillow (PIL) tidak ada; tekstur TIDAK "
        "dikecilkan dan APK akan rawan force close di HP kelas "
        "bawah. Pasang dulu: bash scripts/setup.sh",
        file=sys.stderr,
    )
    sys.exit(1)

ROOT = os.path.join(os.path.dirname(__file__), "..")
MODELS = os.path.join(ROOT, "assets", "models")

# Cap ukuran tekstur: (lebar, tinggi) label lebar dan tekstur lain.
LABEL_MAX = (512, 128)
TEXTURE_MAX = (256, 256)


def _texture_refs(mat):
    """Indeks texture yang dirujuk satu material."""
    refs = []
    pbr = mat.get("pbrMetallicRoughness", {})
    for key in ("baseColorTexture", "metallicRoughnessTexture"):
        if key in pbr:
            refs.append(pbr[key]["index"])
    for key in ("normalTexture", "occlusionTexture", "emissiveTexture"):
        if key in mat:
            refs.append(mat[key]["index"])
    return refs


def _strip_unreferenced(data):
    """Buang texture/image yang tidak dirujuk material; remap indeks."""
    materials = data.get("materials", [])
    textures = data.get("textures", [])
    images = data.get("images", [])
    if not textures or not images:
        return 0
    used_tex = sorted({i for mat in materials for i in _texture_refs(mat)})
    if len(used_tex) == len(textures):
        return 0
    tex_remap = {old: new for new, old in enumerate(used_tex)}
    kept_textures = [textures[i] for i in used_tex]
    used_img = sorted(
        {t["source"] for t in kept_textures if "source" in t}
    )
    img_remap = {old: new for new, old in enumerate(used_img)}
    for tex in kept_textures:
        if "source" in tex:
            tex["source"] = img_remap[tex["source"]]
    for mat in materials:
        pbr = mat.get("pbrMetallicRoughness", {})
        for key in ("baseColorTexture", "metallicRoughnessTexture"):
            if key in pbr:
                pbr[key]["index"] = tex_remap[pbr[key]["index"]]
        for key in ("normalTexture", "occlusionTexture", "emissiveTexture"):
            if key in mat:
                mat[key]["index"] = tex_remap[mat[key]["index"]]
    removed = len(textures) - len(kept_textures)
    data["textures"] = kept_textures
    data["images"] = [images[i] for i in used_img]
    return removed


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
    berubah += _strip_unreferenced(data)
    if berubah:
        # Tulis atomik: build yang terputus di tengah tidak boleh
        # meninggalkan glTF korup yang membuat game crash startup.
        tmp = path + ".tmp"
        with open(tmp, "w") as f:
            json.dump(data, f, separators=(",", ":"))
        os.replace(tmp, path)
    return berubah


def optimasi_tekstur(path):
    with Image.open(path) as im:
        w, h = im.size
        cap = LABEL_MAX if w > h * 2 else TEXTURE_MAX
        if w <= cap[0] and h <= cap[1]:
            return None
        skala = min(cap[0] / w, cap[1] / h)
        baru = (max(1, round(w * skala)), max(1, round(h * skala)))
        tmp = path + ".tmp.png"
        im.resize(baru, Image.LANCZOS).save(tmp, optimize=True)
        os.replace(tmp, path)
        return (w, h), baru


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
