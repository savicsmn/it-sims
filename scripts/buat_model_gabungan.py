#!/usr/bin/env python3
"""Buat mesh gabungan vertex-color per model untuk preset Rendah/Sedang.

Bukti crash Oppo A58 (Mali-G52): panic wgpu-hal
vulkan/descriptor.rs:208 (VK_ERROR_FRAGMENTED_POOL) sesudah merge
16-17 akar, walau anak asli disembunyikan bukan dibuang. Artinya
memuat scene glTF asli sama sekali (30 material/tekstur PBR per
model, ratusan descriptor set) sudah memfragmentasi pool Vulkan
driver Mali. Penggabungan runtime tidak bisa menyelamatkan itu.

Solusi radikal: penggabungan dipindah ke waktu build. Script ini
membaca tiap glTF/glB, menggabung semua primitive jadi SATU mesh
vertex-color (shading dibakar, warna dari rata-rata tekstur base
color / emissive LED), dan menulis `assets/models/merged/<nama>
.mergedbin`. Runtime preset Rendah/Sedang hanya memuat file itu
dengan satu material unlit bersama; scene glTF asli, material PBR,
dan teksturnya tidak pernah disentuh. Preset Tinggi tetap memakai
glTF asli.

Agar grafik preset ringan tidak turun, tekstur yang terbaca
(label silkscreen, panel, muka perangkat; UV di dalam 0..1)
dipacking ke SATU atlas bersama 2048x2048
(`assets/models/merged/atlas.png`) dan UV mesh gabungan diarahkan
ke tile-nya. Runtime jadi hanya punya satu tekstur + satu material
bersama untuk semua model: satu descriptor set, bukan ratusan,
jadi pool Vulkan Mali tidak terfragmentasi, tetapi label/LED/
detail panel tetap tampil. Tekstur permukaan berulang (UV di luar
0..1, mis. ventilasi) tetap warna rata-rata vertex-color karena
tile atlas tidak bisa diulang. Alpha label dipertahankan dan
material runtime memakai alpha mask, jadi teks label tampil di
atas badan perangkat seperti aslinya.

Tangan PSX (skinned, animasi) dilewati: preset Rendah tidak
memuatnya sama sekali, Sedang/Tinggi memuat glB-nya seperti biasa.

Format .mergedbin v2 (little-endian):
  magic "ITSM", u32 versi=2, u32 jumlah vertex, u32 jumlah indeks,
  lalu posisi f32x3, normal f32x3, warna linear f32x4, UV f32x2
  per vertex, lalu indeks u32.

Gagal keras bila Pillow tidak ada: warna tekstur tidak boleh
diam-diam jadi putih.
"""
import base64
import hashlib
import io
import json
import math
import os
import struct
import sys

try:
    from PIL import Image
except ImportError:
    print("[model-gabungan] Pillow wajib ada; jalankan: bash scripts/setup.sh", file=sys.stderr)
    sys.exit(1)

ROOT = os.path.join(os.path.dirname(__file__), "..")
MODELS = os.path.join(ROOT, "assets", "models")
OUT = os.path.join(MODELS, "merged")
SKIP = {"tangan-psx.glb"}
LIGHT = (0.45, 0.75, 0.35)
_l = math.sqrt(sum(c * c for c in LIGHT))
LIGHT = tuple(c / _l for c in LIGHT)

COMP = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2),
        5125: ("I", 4), 5126: ("f", 4)}
NCOMP = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def load_gltf(path):
    """Kembalikan (json, [buffer bytes], [image bytes|None])."""
    if path.endswith(".glb"):
        data = open(path, "rb").read()
        magic, _ver, _len = struct.unpack_from("<III", data, 0)
        assert magic == 0x46546C67, path
        jlen, jtype = struct.unpack_from("<II", data, 12)
        doc = json.loads(data[20:20 + jlen])
        off = 20 + jlen
        bin_chunk = b""
        while off + 8 <= len(data):
            clen, ctype = struct.unpack_from("<II", data, off)
            if ctype == 0x004E4942:
                bin_chunk = data[off + 8:off + 8 + clen]
            off += 8 + clen
        buffers = [bin_chunk]
    else:
        doc = json.load(open(path))
        buffers = []
        for buf in doc.get("buffers", []):
            uri = buf.get("uri", "")
            if uri.startswith("data:"):
                buffers.append(base64.b64decode(uri.split(",", 1)[1]))
            elif uri:
                buffers.append(open(os.path.join(os.path.dirname(path), uri), "rb").read())
            else:
                buffers.append(b"")
    images = []
    for img in doc.get("images", []):
        uri = img.get("uri", "")
        if uri.startswith("data:"):
            images.append(base64.b64decode(uri.split(",", 1)[1]))
        elif uri:
            images.append(open(os.path.join(os.path.dirname(path), uri), "rb").read())
        elif "bufferView" in img:
            bv = doc["bufferViews"][img["bufferView"]]
            buf = buffers[bv.get("buffer", 0)]
            start = bv.get("byteOffset", 0)
            images.append(buf[start:start + bv["byteLength"]])
        else:
            images.append(None)
    return doc, buffers, images


def read_accessor(doc, buffers, index):
    acc = doc["accessors"][index]
    bv = doc["bufferViews"][acc["bufferView"]]
    buf = buffers[bv.get("buffer", 0)]
    fmt, size = COMP[acc["componentType"]]
    n = NCOMP[acc["type"]]
    stride = bv.get("byteStride", size * n)
    start = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    out = []
    for i in range(acc["count"]):
        vals = struct.unpack_from("<" + fmt * n, buf, start + i * stride)
        if acc.get("normalized"):
            denom = {5120: 127, 5121: 255, 5122: 32767, 5123: 65535}[acc["componentType"]]
            vals = tuple(max(v / denom, -1.0) for v in vals)
        out.append(vals)
    return out


def mat_identity():
    return [1.0 if i % 5 == 0 else 0.0 for i in range(16)]


def mat_mul(a, b):
    # Kolom-mayor (glTF): hasil = a * b.
    out = [0.0] * 16
    for col in range(4):
        for row in range(4):
            out[col * 4 + row] = sum(a[k * 4 + row] * b[col * 4 + k] for k in range(4))
    return out


def node_matrix(node):
    if "matrix" in node:
        return [float(v) for v in node["matrix"]]
    t = node.get("translation", [0, 0, 0])
    r = node.get("rotation", [0, 0, 0, 1])
    s = node.get("scale", [1, 1, 1])
    x, y, z, w = r
    rot = [
        1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w), 0,
        2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w), 0,
        2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y), 0,
        0, 0, 0, 1,
    ]
    scale = [s[0], 0, 0, 0, 0, s[1], 0, 0, 0, 0, s[2], 0, 0, 0, 0, 1]
    trans = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, t[0], t[1], t[2], 1]
    return mat_mul(trans, mat_mul(rot, scale))


def xform_point(m, p):
    return (
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
    )


def xform_dir(m, p):
    v = (
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2],
    )
    ln = math.sqrt(sum(c * c for c in v))
    return tuple(c / ln for c in v) if ln > 0 else (0.0, 1.0, 0.0)


_avg_cache = {}


def average_image_color(data):
    if data is None:
        return None
    key = hash(data)
    if key in _avg_cache:
        return _avg_cache[key]
    img = Image.open(io.BytesIO(data)).convert("RGBA")
    img.thumbnail((64, 64))
    px = list(img.getdata())
    opaque = [p for p in px if p[3] > 32]
    if not opaque:
        _avg_cache[key] = None
        return None
    avg = tuple(sum(p[c] for p in opaque) / len(opaque) / 255.0 for c in range(3))
    lin = tuple(v ** 2.2 for v in avg)
    _avg_cache[key] = lin
    return lin


def material_color(doc, images, index):
    if index is None or index >= len(doc.get("materials", [])):
        return (1.0, 1.0, 1.0, 1.0)
    mat = doc["materials"][index]
    emissive = mat.get("emissiveFactor", [0, 0, 0])
    if max(emissive) > 0.25:
        return (emissive[0], emissive[1], emissive[2], 1.0)
    pbr = mat.get("pbrMetallicRoughness", {})
    base = pbr.get("baseColorFactor", [1, 1, 1, 1])
    # baseColorFactor glTF sudah linear.
    color = [base[0], base[1], base[2], base[3] if len(base) > 3 else 1.0]
    tex = pbr.get("baseColorTexture")
    if tex is not None:
        texdoc = doc["textures"][tex["index"]]
        avg = average_image_color(images[texdoc["source"]])
        if avg is not None:
            color[0] *= avg[0]
            color[1] *= avg[1]
            color[2] *= avg[2]
    return tuple(color)


ATLAS_SIZE = 2048
ATLAS_GUTTER = 4
# Tile putih di pojok atlas untuk primitive tanpa tekstur atlas.
WHITE_UV = (4.0 / ATLAS_SIZE, 4.0 / ATLAS_SIZE)


def prim_texture(doc, prim):
    """(indeks gambar, UV) bila primitive bertekstur UV 0..1."""
    if "material" not in prim or "TEXCOORD_0" not in prim["attributes"]:
        return None
    mat = doc["materials"][prim["material"]]
    if max(mat.get("emissiveFactor", [0, 0, 0])) > 0.25:
        return None
    tex = mat.get("pbrMetallicRoughness", {}).get("baseColorTexture")
    if tex is None:
        return None
    return doc["textures"][tex["index"]]["source"]


def uv_in_range(uv):
    return all(-0.001 <= u <= 1.001 and -0.001 <= v <= 1.001 for u, v in uv)


def tile_size(w, h, factor):
    """Ukuran tile atlas: label lebar tetap terbaca, panel sedang."""
    if w >= 1024 and h <= 200:      # label silkscreen 2048x160
        cap = (512, 40)
    elif w >= 1024:                  # muka perangkat 1280x512
        cap = (256, 102)
    elif w >= 512 and h >= 256:      # panel 1024x512
        cap = (192, 96)
    else:
        cap = (128, 128)
    return (max(8, round(min(w, cap[0]) * factor)),
            max(8, round(min(h, cap[1]) * factor)))


def build_atlas(model_files):
    """Packing semua tekstur terbaca unik ke satu atlas 2048.

    Kembalikan ({hash gambar: (x, y, w, h) piksel}, statistik).
    Faktor tile diturunkan bertahap sampai packing muat, jadi
    atlas tidak pernah melebihi satu tekstur 2048 (16 MiB RGBA,
    aman untuk GPU kelas bawah MediaTek/Snapdragon/Exynos).
    """
    uniq = {}
    for name in model_files:
        doc, buffers, images = load_gltf(os.path.join(MODELS, name))
        for mesh in doc.get("meshes", []):
            for prim in mesh["primitives"]:
                src = prim_texture(doc, prim)
                if src is None or images[src] is None:
                    continue
                uv = read_accessor(doc, buffers, prim["attributes"]["TEXCOORD_0"])
                if not uv_in_range(uv):
                    continue
                data = images[src]
                key = hashlib.sha256(data).hexdigest()
                if key not in uniq:
                    uniq[key] = data
    factor = 1.0
    while factor >= 0.4:
        tiles = []
        for key, data in uniq.items():
            img = Image.open(io.BytesIO(data))
            tw, th = tile_size(img.size[0], img.size[1], factor)
            tiles.append((key, data, tw, th))
        # Shelf packing: urut tinggi menurun, gutter anti-bleed mip.
        tiles.sort(key=lambda t: (-t[3], -t[2], t[0]))
        rects = {}
        x = y = 16  # pojok kiri atas untuk tile putih
        shelf_h = 16
        fits = True
        for key, _data, tw, th in tiles:
            if x + tw + ATLAS_GUTTER > ATLAS_SIZE:
                x = ATLAS_GUTTER
                y += shelf_h + ATLAS_GUTTER
                shelf_h = 0
            if y + th + ATLAS_GUTTER > ATLAS_SIZE:
                fits = False
                break
            rects[key] = (x, y, tw, th)
            x += tw + ATLAS_GUTTER
            shelf_h = max(shelf_h, th)
        if fits:
            atlas = Image.new("RGBA", (ATLAS_SIZE, ATLAS_SIZE), (255, 255, 255, 255))
            for key, data, tw, th in tiles:
                img = Image.open(io.BytesIO(data)).convert("RGBA")
                img = img.resize((tw, th), Image.LANCZOS)
                rx, ry, _w, _h = rects[key]
                # Ekstrusi tepi ke gutter agar mip tidak menarik
                # warna tile tetangga.
                edge = img.resize((tw + 2 * ATLAS_GUTTER, th + 2 * ATLAS_GUTTER),
                                  Image.NEAREST)
                atlas.paste(edge, (rx - ATLAS_GUTTER, ry - ATLAS_GUTTER))
                atlas.paste(img, (rx, ry))
            os.makedirs(OUT, exist_ok=True)
            atlas.save(os.path.join(OUT, "atlas.png"), optimize=True)
            used = sum(tw * th for _k, _d, tw, th in tiles)
            return rects, (len(tiles), factor, used / (ATLAS_SIZE * ATLAS_SIZE))
        factor -= 0.05
    raise ValueError("atlas tekstur tidak muat 2048x2048")


def merge_model(path, atlas_rects):
    doc, buffers, images = load_gltf(path)
    positions, normals, colors, uvs, indices = [], [], [], [], []

    def visit(node_index, parent):
        node = doc["nodes"][node_index]
        world = mat_mul(parent, node_matrix(node))
        if "mesh" in node and "skin" not in node:
            mesh = doc["meshes"][node["mesh"]]
            for prim in mesh["primitives"]:
                if prim.get("mode", 4) != 4:
                    continue
                color = material_color(doc, images, prim.get("material"))
                if color[3] < 0.1:
                    continue
                pos = read_accessor(doc, buffers, prim["attributes"]["POSITION"])
                if any(not math.isfinite(c) for p in pos for c in p):
                    continue
                nor = None
                if "NORMAL" in prim["attributes"]:
                    nor = read_accessor(doc, buffers, prim["attributes"]["NORMAL"])
                vcol = None
                if "COLOR_0" in prim["attributes"]:
                    vcol = read_accessor(doc, buffers, prim["attributes"]["COLOR_0"])
                # Tekstur terbaca (UV 0..1) diarahkan ke tile atlas
                # bersama; warna vertex tinggal shading saja karena
                # warna tekstur sudah dari atlas. Di luar itu warna
                # rata-rata seperti sebelumnya di tile putih.
                rect = None
                prim_uv = None
                src = prim_texture(doc, prim)
                if src is not None and images[src] is not None:
                    prim_uv = read_accessor(
                        doc, buffers, prim["attributes"]["TEXCOORD_0"])
                    if uv_in_range(prim_uv):
                        key = hashlib.sha256(images[src]).hexdigest()
                        rect = atlas_rects.get(key)
                emissive = False
                if "material" in prim:
                    mat = doc["materials"][prim["material"]]
                    emissive = max(mat.get("emissiveFactor", [0, 0, 0])) > 0.25
                base = len(positions)
                for i, p in enumerate(pos):
                    positions.append(xform_point(world, p))
                    n = xform_dir(world, nor[i]) if nor else (0.0, 1.0, 0.0)
                    normals.append(n)
                    # Shading bakar hemisphere + directional: langit
                    # kebiruan dari atas, lantai hangat dari bawah,
                    # agar preset unlit tetap punya kedalaman.
                    diff = max(
                        n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2], 0.0)
                    hemi = 0.5 + 0.5 * n[1]
                    shade = 0.58 + 0.42 * diff
                    tint = (0.94 + 0.06 * hemi, 0.95 + 0.05 * hemi,
                            0.92 + 0.10 * hemi)
                    if rect is not None:
                        c = [shade * tint[0], shade * tint[1],
                             shade * tint[2], 1.0]
                        rx, ry, rw, rh = rect
                        u, v = prim_uv[i]
                        # Inset setengah texel anti-bleed antar tile.
                        uvs.append((
                            (rx + 0.5 + min(max(u, 0.0), 1.0) * (rw - 1))
                            / ATLAS_SIZE,
                            (ry + 0.5 + min(max(v, 0.0), 1.0) * (rh - 1))
                            / ATLAS_SIZE,
                        ))
                    else:
                        boost = 1.6 if emissive else 1.0
                        c = [color[0] * shade * tint[0] * boost,
                             color[1] * shade * tint[1] * boost,
                             color[2] * shade * tint[2] * boost, color[3]]
                        uvs.append(WHITE_UV)
                    if vcol:
                        vc = vcol[i]
                        for k in range(3):
                            c[k] *= vc[k]
                    colors.append(tuple(c))
                if "indices" in prim:
                    idx = read_accessor(doc, buffers, prim["indices"])
                    indices.extend(base + int(v[0]) for v in idx)
                else:
                    indices.extend(range(base, base + len(pos)))
        for child in node.get("children", []):
            visit(child, world)

    scene = doc["scenes"][doc.get("scene", 0)]
    for root in scene["nodes"]:
        visit(root, mat_identity())
    if not positions or not indices:
        raise ValueError(f"{path}: tidak ada geometri tergabung")
    if max(indices) >= len(positions):
        raise ValueError(f"{path}: indeks di luar rentang")
    return positions, normals, colors, uvs, indices


def main():
    os.makedirs(OUT, exist_ok=True)
    model_files = [name for name in sorted(os.listdir(MODELS))
                   if (name.endswith(".gltf") or name.endswith(".glb"))
                   and name not in SKIP]
    atlas_rects, (tiles, factor, occupancy) = build_atlas(model_files)
    total_bytes = 0
    count = 0
    for name in model_files:
        stem = name.rsplit(".", 1)[0]
        positions, normals, colors, uvs, indices = merge_model(
            os.path.join(MODELS, name), atlas_rects)
        out_path = os.path.join(OUT, stem + ".mergedbin")
        with open(out_path, "wb") as fh:
            fh.write(struct.pack("<4sIII", b"ITSM", 2, len(positions), len(indices)))
            for p in positions:
                fh.write(struct.pack("<3f", *p))
            for n in normals:
                fh.write(struct.pack("<3f", *n))
            for c in colors:
                fh.write(struct.pack("<4f", *c))
            for uv in uvs:
                fh.write(struct.pack("<2f", *uv))
            fh.write(struct.pack(f"<{len(indices)}I", *indices))
        total_bytes += os.path.getsize(out_path)
        count += 1
    # Mergedbin wajib ada untuk SETIAP model: runtime GPU lemah
    # tidak punya fallback glTF asli, file hilang = model kosong
    # atau jalur berbahaya. Gagal keras di build, bukan di HP.
    missing = [name for name in model_files
               if not os.path.isfile(os.path.join(
                   OUT, name.rsplit(".", 1)[0] + ".mergedbin"))
               or os.path.getsize(os.path.join(
                   OUT, name.rsplit(".", 1)[0] + ".mergedbin")) == 0]
    if missing or count != len(model_files):
        raise ValueError(f"mergedbin wajib hilang/kosong: {missing}")
    atlas_path = os.path.join(OUT, "atlas.png")
    if not os.path.isfile(atlas_path) or os.path.getsize(atlas_path) == 0:
        raise ValueError("atlas.png wajib ada dan tidak kosong")
    atlas_bytes = os.path.getsize(atlas_path)
    print(f"[model-gabungan] {count} model, total {total_bytes / 1048576:.1f} MiB "
          f"di assets/models/merged/; atlas {tiles} tile faktor {factor:.2f} "
          f"terisi {occupancy:.0%}, file {atlas_bytes / 1048576:.1f} MiB, "
          f"ter-decode 16 MiB RGBA satu tekstur bersama")
    return 0


if __name__ == "__main__":
    sys.exit(main())
