#!/usr/bin/env python3
"""
IT SIMS - generator aset prosedural perangkat jaringan (versi detail halus).

58 model: router/switch/OLT/access point/ONT/splitter/ODP/ruangan NOC tier rumahan, kantor/SMB,
enterprise, carrier/ISP, plus alat kerja dan pendukung ruangan
sebagai OBJ+MTL dan glTF (.gltf, buffer tertanam base64, tekstur PNG
eksternal di folder textures/), satuan meter, sumbu Y ke atas, muka
perangkat menghadap +Z, origin di tengah alas.

Detail halus: casing bevel/fillet lebih rapat dengan garis sambungan
casing, tekstur PBR prosedural 512px multi-skala (base color +
roughness/metalness + normal map grain plastik, brushed metal, dan
goresan halus), label teks 1280px (merek fiktif, nama model,
spesifikasi, barcode, QR fiktif, MAC/serial), silkscreen 2048px,
sekrup berwasher, ventilasi bersegmen, LED lensa emisi, pin emas
RJ45 satu-satu, kandang SFP berperforasi, konektor SC/APC ber-nut,
kabel patch/fiber melengkung alami dengan boot berusuk, antena
berengsel, heatsink, fan grill berbilah, layar LCD status.

Merek semuanya plesetan ringan buatan proyek ini (TepiLink,
MakroTrik, Siska, Wahwei, Tendara, DeLinka, NetRoda, Yunikita,
Aroeba, Zetia, SeratRumah, Junipir, plus merek alat fiktif
KabelPro, SeratPro, TeknoKit, RackPro): bunyinya mirip sekilas merek jaringan
pasaran supaya pemain ngeh parodinya, tapi ejaan, logo, dan
identitas visual beda jelas, bukan variasi satu huruf dan bukan
nama dagang asli. Nama seri mengikuti pola seri pasaran yang
dikenal pemain (Pemanah AX23, SG108, Deko M4, hAP ac3,
CRS327-24G, cAP ax, XR9000, Katalis 48G, AirAP 900, MA5604T,
MA5612T, MA5616T) tanpa menyalin persis nama model dagang khas.
Bentuk mengikuti perangkat jaringan generik di pasaran. Risiko
merek tetap ada: cek merek wajib sebelum rilis publik.

Hanya pustaka standar Python untuk mesh; tekstur dan pratinjau PNG
memakai Pillow (+ numpy untuk rasterizer pratinjau) bila tersedia.
Jalankan: python3 buat_aset.py
"""
import base64, json, math, os, random, struct

OUT = os.path.dirname(os.path.abspath(__file__))
TEXDIR = os.path.join(OUT, "textures")

# ---------------------------------------------------------------- merek
# Merek fiktif: aksen warna, warna casing, gaya label, gaya antena.
BRANDS = {
    "TepiLink":  {"accent": (0.00, 0.62, 0.66), "body": "body_tepilink",
                 "label_bg": (245, 248, 248), "label_fg": (16, 42, 48),
                 "tagline": "HOME NETWORKING"},
    "MakroTrik":   {"accent": (0.96, 0.42, 0.08), "body": "body_makrotrik",
                 "label_bg": (30, 31, 36), "label_fg": (240, 242, 245),
                 "tagline": "SMB NETWORK SYSTEMS"},
    "Siska":   {"accent": (0.16, 0.36, 0.78), "body": "body_siska",
                 "label_bg": (22, 28, 44), "label_fg": (235, 240, 250),
                 "tagline": "ENTERPRISE NETWORKS"},
    "Wahwei": {"accent": (0.10, 0.62, 0.30), "body": "body_wahwei",
                 "label_bg": (24, 34, 28), "label_fg": (238, 246, 240),
                 "tagline": "FIBER ACCESS SYSTEMS"},
    "Tendara": {"accent": (0.98, 0.55, 0.08), "body": "body_tendara",
                 "label_bg": (255, 246, 235), "label_fg": (70, 38, 10),
                 "tagline": "HOME WIFI SIMPLE"},
    "DeLinka": {"accent": (0.10, 0.45, 0.85), "body": "body_delinka",
                 "label_bg": (235, 243, 252), "label_fg": (18, 42, 78),
                 "tagline": "SMB CONNECTIVITY"},
    "NetRoda": {"accent": (0.55, 0.20, 0.75), "body": "body_netroda",
                 "label_bg": (38, 28, 52), "label_fg": (242, 238, 250),
                 "tagline": "PROSAFE-STYLE SWITCHING"},
    "Yunikita": {"accent": (0.05, 0.55, 0.95), "body": "body_yunikita",
                 "label_bg": (240, 248, 255), "label_fg": (20, 48, 82),
                 "tagline": "UNIFIED WIFI"},
    "Aroeba": {"accent": (0.95, 0.35, 0.10), "body": "body_aroeba",
                 "label_bg": (34, 30, 30), "label_fg": (250, 240, 235),
                 "tagline": "ENTERPRISE WLAN"},
    "Zetia": {"accent": (0.00, 0.65, 0.55), "body": "body_zetia",
                 "label_bg": (22, 40, 42), "label_fg": (235, 250, 248),
                 "tagline": "GPON ACCESS"},
    "SeratRumah": {"accent": (0.85, 0.15, 0.25), "body": "body_seratrumah",
                 "label_bg": (48, 24, 28), "label_fg": (252, 238, 240),
                 "tagline": "FIBER HOME ACCESS"},
    "Junipir": {"accent": (0.25, 0.65, 0.35), "body": "body_junipir",
                 "label_bg": (26, 42, 34), "label_fg": (238, 250, 240),
                 "tagline": "CARRIER ROUTING"},
    "FokusHis": {"accent": (0.95, 0.45, 0.05), "body": "body_fokushis",
                 "label_bg": (48, 32, 20), "label_fg": (252, 240, 230),
                 "tagline": "GPON OLT SYSTEMS"},
    "EsGeKu": {"accent": (0.10, 0.50, 0.90), "body": "body_esgeku",
                 "label_bg": (24, 36, 54), "label_fg": (238, 246, 252),
                 "tagline": "EPON/GPON ACCESS"},
    "Nokiya": {"accent": (0.05, 0.35, 0.85), "body": "body_nokiya",
                 "label_bg": (22, 30, 52), "label_fg": (238, 244, 252),
                 "tagline": "BROADBAND ACCESS"},
    "BeDeKom": {"accent": (0.85, 0.25, 0.45), "body": "body_bedekom",
                 "label_bg": (46, 26, 36), "label_fg": (252, 238, 244),
                 "tagline": "ISP ACCESS NETWORK"},
    "Visol": {"accent": (0.20, 0.75, 0.45), "body": "body_visol",
                 "label_bg": (26, 44, 36), "label_fg": (238, 250, 244),
                 "tagline": "FIBER ACCESS"},
    "SiData": {"accent": (0.45, 0.30, 0.85), "body": "body_sidata",
                 "label_bg": (36, 30, 54), "label_fg": (244, 240, 252),
                 "tagline": "PON ACCESS SYSTEMS"},
    "KabelPro": {"accent": (0.95, 0.75, 0.05), "body": "body_kabelpro",
                 "label_bg": (36, 34, 20), "label_fg": (252, 246, 220),
                 "tagline": "CABLE TEST TOOLS"},
    "SeratPro": {"accent": (0.90, 0.20, 0.20), "body": "body_seratpro",
                 "label_bg": (42, 24, 24), "label_fg": (252, 238, 238),
                 "tagline": "FIBER OPTIC TOOLS"},
    "TeknoKit": {"accent": (0.15, 0.70, 0.85), "body": "body_teknokit",
                 "label_bg": (24, 38, 48), "label_fg": (238, 248, 252),
                 "tagline": "IT FIELD KIT"},
    "RackPro": {"accent": (0.35, 0.55, 0.95), "body": "body_rackpro",
                 "label_bg": (26, 32, 48), "label_fg": (238, 244, 252),
                 "tagline": "RACK INFRASTRUCTURE"},
}

# ------------------------------------------------------------- material
# color, roughness, metallic, emissive, jenis tekstur prosedural/None
def _mat(color, rough, metal, emis=(0, 0, 0), tex=None, alpha=False):
    return {"color": color, "rough": rough, "metal": metal,
            "emis": emis, "tex": tex, "alpha": alpha}

MATERIALS = {
    "body_tepilink":  _mat((0.94, 0.95, 0.96), 0.42, 0.0, tex="plastic_white"),
    "body_makrotrik":   _mat((0.16, 0.17, 0.19), 0.52, 0.08, tex="plastic_dark"),
    "body_siska":   _mat((0.20, 0.22, 0.26), 0.42, 0.55, tex="metal_dark"),
    "body_wahwei": _mat((0.18, 0.20, 0.20), 0.48, 0.25, tex="metal_dark"),
    "body_tendara": _mat((0.96, 0.94, 0.90), 0.48, 0.0, tex="plastic_white"),
    "body_delinka": _mat((0.22, 0.28, 0.38), 0.46, 0.12, tex="plastic_dark"),
    "body_netroda": _mat((0.30, 0.26, 0.38), 0.44, 0.35, tex="metal_dark"),
    "body_yunikita": _mat((0.94, 0.96, 0.98), 0.40, 0.0, tex="plastic_white"),
    "body_aroeba": _mat((0.24, 0.22, 0.22), 0.46, 0.20, tex="plastic_dark"),
    "body_zetia": _mat((0.20, 0.30, 0.32), 0.44, 0.35, tex="metal_dark"),
    "body_seratrumah": _mat((0.32, 0.24, 0.26), 0.46, 0.25, tex="metal_dark"),
    "body_junipir": _mat((0.22, 0.32, 0.28), 0.42, 0.45, tex="metal_dark"),
    "body_fokushis": _mat((0.30, 0.26, 0.24), 0.46, 0.25, tex="metal_dark"),
    "body_esgeku": _mat((0.24, 0.30, 0.40), 0.44, 0.35, tex="metal_dark"),
    "body_nokiya": _mat((0.22, 0.28, 0.40), 0.42, 0.45, tex="metal_dark"),
    "body_bedekom": _mat((0.34, 0.26, 0.30), 0.46, 0.30, tex="metal_dark"),
    "body_visol": _mat((0.24, 0.34, 0.30), 0.44, 0.30, tex="metal_dark"),
    "body_sidata": _mat((0.30, 0.28, 0.40), 0.44, 0.35, tex="metal_dark"),
    "body_kabelpro": _mat((0.92, 0.72, 0.10), 0.55, 0.0, tex="plastic_white"),
    "body_seratpro": _mat((0.78, 0.18, 0.18), 0.50, 0.05, tex="plastic_dark"),
    "body_teknokit": _mat((0.18, 0.34, 0.44), 0.48, 0.15, tex="plastic_dark"),
    "body_rackpro": _mat((0.24, 0.28, 0.36), 0.42, 0.55, tex="metal_dark"),
    "body_dark":     _mat((0.17, 0.18, 0.21), 0.55, 0.10, tex="plastic_dark"),
    "body_white":    _mat((0.92, 0.93, 0.94), 0.45, 0.0, tex="plastic_white"),
    "body_grey":     _mat((0.42, 0.45, 0.48), 0.50, 0.35, tex="metal_brushed"),
    "gloss_black":   _mat((0.05, 0.05, 0.07), 0.22, 0.10, tex="plastic_dark"),
    "fabric_mesh":   _mat((0.90, 0.91, 0.92), 0.85, 0.0, tex="fabric"),
    "metal":         _mat((0.62, 0.65, 0.68), 0.34, 0.88, tex="metal_brushed"),
    "metal_dark":    _mat((0.34, 0.36, 0.40), 0.42, 0.85, tex="metal_dark"),
    "port_black":    _mat((0.02, 0.02, 0.03), 0.70, 0.0),
    "port_blue":     _mat((0.05, 0.25, 0.75), 0.55, 0.0),
    "port_yellow":   _mat((0.95, 0.75, 0.08), 0.55, 0.0),
    "port_green":    _mat((0.05, 0.55, 0.25), 0.55, 0.0),
    "port_grey":     _mat((0.45, 0.47, 0.50), 0.60, 0.0),
    "gold":          _mat((0.85, 0.65, 0.20), 0.30, 0.90, tex="gold_pins"),
    "led_green":     _mat((0.10, 0.90, 0.30), 0.35, 0.0, (0.10, 0.95, 0.30)),
    "led_amber":     _mat((0.95, 0.60, 0.05), 0.35, 0.0, (0.95, 0.55, 0.05)),
    "led_cyan":      _mat((0.10, 0.80, 0.90), 0.35, 0.0, (0.05, 0.75, 0.90)),
    "led_red":       _mat((0.90, 0.12, 0.10), 0.35, 0.0, (0.95, 0.10, 0.08)),
    "led_blue":      _mat((0.15, 0.35, 0.95), 0.35, 0.0, (0.10, 0.30, 0.95)),
    "led_off":       _mat((0.16, 0.20, 0.18), 0.50, 0.0),
    "label":         _mat((0.96, 0.96, 0.94), 0.60, 0.0),
    "vent":          _mat((0.04, 0.04, 0.05), 0.80, 0.0),
    "rubber":        _mat((0.05, 0.05, 0.06), 0.92, 0.0, tex="rubber"),
    "cable_blue":    _mat((0.08, 0.30, 0.80), 0.55, 0.0),
    "cable_yellow":  _mat((0.96, 0.78, 0.10), 0.55, 0.0),
    "cable_grey":    _mat((0.55, 0.57, 0.60), 0.60, 0.0),
    "cable_black":   _mat((0.08, 0.08, 0.09), 0.60, 0.0),
    "fiber_yellow":  _mat((0.98, 0.85, 0.15), 0.45, 0.0),
    "accent_tepilink":  _mat(BRANDS["TepiLink"]["accent"], 0.40, 0.05),
    "accent_makrotrik":   _mat(BRANDS["MakroTrik"]["accent"], 0.40, 0.05),
    "accent_siska":   _mat(BRANDS["Siska"]["accent"], 0.38, 0.20),
    "accent_wahwei": _mat(BRANDS["Wahwei"]["accent"], 0.40, 0.05),
    "accent_tendara": _mat(BRANDS["Tendara"]["accent"], 0.40, 0.05),
    "accent_delinka": _mat(BRANDS["DeLinka"]["accent"], 0.40, 0.05),
    "accent_netroda": _mat(BRANDS["NetRoda"]["accent"], 0.40, 0.10),
    "accent_yunikita": _mat(BRANDS["Yunikita"]["accent"], 0.40, 0.05),
    "accent_aroeba": _mat(BRANDS["Aroeba"]["accent"], 0.40, 0.05),
    "accent_zetia": _mat(BRANDS["Zetia"]["accent"], 0.40, 0.10),
    "accent_seratrumah": _mat(BRANDS["SeratRumah"]["accent"], 0.40, 0.10),
    "accent_junipir": _mat(BRANDS["Junipir"]["accent"], 0.40, 0.15),
    "accent_fokushis": _mat(BRANDS["FokusHis"]["accent"], 0.40, 0.10),
    "accent_esgeku": _mat(BRANDS["EsGeKu"]["accent"], 0.40, 0.10),
    "accent_nokiya": _mat(BRANDS["Nokiya"]["accent"], 0.40, 0.15),
    "accent_bedekom": _mat(BRANDS["BeDeKom"]["accent"], 0.40, 0.10),
    "accent_visol": _mat(BRANDS["Visol"]["accent"], 0.40, 0.10),
    "accent_sidata": _mat(BRANDS["SiData"]["accent"], 0.40, 0.10),
    "accent_kabelpro": _mat(BRANDS["KabelPro"]["accent"], 0.45, 0.0),
    "accent_seratpro": _mat(BRANDS["SeratPro"]["accent"], 0.45, 0.0),
    "accent_teknokit": _mat(BRANDS["TeknoKit"]["accent"], 0.45, 0.05),
    "accent_rackpro": _mat(BRANDS["RackPro"]["accent"], 0.40, 0.15),
    "screen_dark": _mat((0.03, 0.08, 0.12), 0.25, 0.10, (0.02, 0.10, 0.16)),
    "keycap": _mat((0.12, 0.13, 0.16), 0.55, 0.0, tex="plastic_dark"),
    "steel": _mat((0.72, 0.74, 0.76), 0.28, 0.92, tex="metal_brushed"),
    "copper": _mat((0.72, 0.42, 0.22), 0.35, 0.90),
}
# material dinamis (label/silkscreen/layar) diisi saat model dibangun:
# nama -> spesifikasi gambar untuk generator tekstur
DYNAMIC_TEX = {}

def accent_mat(brand):
    return "accent_" + brand.lower()

# ------------------------------------------------------------ matematika
def rot_matrix(rx=0.0, ry=0.0, rz=0.0):
    cx, sx, cy, sy, cz, sz = (math.cos(rx), math.sin(rx), math.cos(ry),
                              math.sin(ry), math.cos(rz), math.sin(rz))
    return [
        [cz*cy, cz*sy*sx - sz*cx, cz*sy*cx + sz*sx],
        [sz*cy, sz*sy*sx + cz*cx, sz*sy*cx - cz*sx],
        [-sy,   cy*sx,            cy*cx],
    ]

def apply(m, v):
    return tuple(sum(m[i][j] * v[j] for j in range(3)) for i in range(3))

def addv(a, b):
    return tuple(a[i] + b[i] for i in range(3))

# ------------------------------------------------------------------ mesh
class Mesh:
    """Kumpulan primitif per material: verts, normals, uvs, faces."""
    def __init__(self, name, brand="", model="", kelas=""):
        self.name, self.brand, self.model, self.kelas = name, brand, model, kelas
        self.parts = {}

    def _add(self, mat, verts, normals, uvs, faces):
        p = self.parts.setdefault(mat, [[], [], [], []])
        base = len(p[0])
        p[0].extend(verts); p[1].extend(normals); p[2].extend(uvs)
        p[3].extend(tuple(base + i for i in f) for f in faces)

    # ---- primitif dasar ----
    def box(self, mat, center, size, rot=(0, 0, 0), uv_scale=4.0):
        x, y, z = (s / 2 for s in size)
        corners = [(-x,-y,-z),(x,-y,-z),(x,y,-z),(-x,y,-z),
                   (-x,-y,z),(x,-y,z),(x,y,z),(-x,y,z)]
        quads = [((0,3,2,1),(0,0,-1),(size[0],size[1])),
                 ((4,5,6,7),(0,0,1),(size[0],size[1])),
                 ((0,1,5,4),(0,-1,0),(size[0],size[2])),
                 ((3,7,6,2),(0,1,0),(size[0],size[2])),
                 ((0,4,7,3),(-1,0,0),(size[2],size[1])),
                 ((1,2,6,5),(1,0,0),(size[2],size[1]))]
        m = rot_matrix(*rot)
        verts, normals, uvs, faces = [], [], [], []
        for idx, n, (uw, uh) in quads:
            b = len(verts)
            for j, i in enumerate(idx):
                verts.append(addv(apply(m, corners[i]), center))
                normals.append(apply(m, n))
                uvs.append(((j % 2) * uw * uv_scale,
                            (1 - j // 2) * uh * uv_scale))
            faces += [(b, b+1, b+2), (b, b+2, b+3)]
        self._add(mat, verts, normals, uvs, faces)

    def quad(self, mat, center, w, h, rot=(0, 0, 0)):
        """Bidang bertekstur penuh 0..1 (label/silkscreen), muka +Z lokal."""
        m = rot_matrix(*rot)
        pts = [(-w/2,-h/2,0),(w/2,-h/2,0),(w/2,h/2,0),(-w/2,h/2,0)]
        verts = [addv(apply(m, p), center) for p in pts]
        normals = [apply(m, (0, 0, 1))] * 4
        uvs = [(0, 0), (1, 0), (1, 1), (0, 1)]
        self._add(mat, verts, normals, uvs, [(0, 1, 2), (0, 2, 3)])

    def cylinder(self, mat, center, radius, height, rot=(0, 0, 0), seg=20,
                 radius_top=None, cap=True, uv_scale=4.0):
        rt = radius if radius_top is None else radius_top
        m = rot_matrix(*rot)
        verts, normals, uvs, faces = [], [], [], []
        for i in range(seg):
            a0, a1 = 2*math.pi*i/seg, 2*math.pi*(i+1)/seg
            pts = [(radius*math.cos(a0), -height/2, radius*math.sin(a0)),
                   (radius*math.cos(a1), -height/2, radius*math.sin(a1)),
                   (rt*math.cos(a1), height/2, rt*math.sin(a1)),
                   (rt*math.cos(a0), height/2, rt*math.sin(a0))]
            ns = [(math.cos(a0), 0, math.sin(a0)), (math.cos(a1), 0, math.sin(a1)),
                  (math.cos(a1), 0, math.sin(a1)), (math.cos(a0), 0, math.sin(a0))]
            b = len(verts)
            for j, p in enumerate(pts):
                verts.append(addv(apply(m, p), center))
                normals.append(apply(m, ns[j]))
                uvs.append(((i + (j % 2)) / seg * uv_scale,
                            (j // 2) * height * uv_scale))
            faces += [(b, b+1, b+2), (b, b+2, b+3)]
        if cap:
            for sgn, rr in ((1, rt), (-1, radius)):
                b = len(verts)
                verts.append(addv(apply(m, (0, sgn*height/2, 0)), center))
                normals.append(apply(m, (0, sgn, 0))); uvs.append((0.5, 0.5))
                ring = []
                for i in range(seg):
                    a = 2*math.pi*i/seg
                    ring.append(len(verts))
                    verts.append(addv(apply(m, (rr*math.cos(a),
                                                sgn*height/2,
                                                rr*math.sin(a))), center))
                    normals.append(apply(m, (0, sgn, 0)))
                    uvs.append((0.5 + 0.5*math.cos(a), 0.5 + 0.5*math.sin(a)))
                for i in range(seg):
                    if sgn > 0:
                        faces.append((b, ring[(i+1) % seg], ring[i]))
                    else:
                        faces.append((b, ring[i], ring[(i+1) % seg]))
        self._add(mat, verts, normals, uvs, faces)

    def sphere(self, mat, center, r, seg=12, rings=8):
        verts, normals, uvs, faces = [], [], [], []
        for j in range(rings + 1):
            phi = math.pi * j / rings
            for i in range(seg + 1):
                th = 2 * math.pi * i / seg
                n = (math.sin(phi)*math.cos(th), math.cos(phi),
                     math.sin(phi)*math.sin(th))
                verts.append(addv(tuple(r*c for c in n), center))
                normals.append(n); uvs.append((i/seg*2, j/rings))
        for j in range(rings):
            for i in range(seg):
                a = j*(seg+1)+i; b = a+1; c = a+seg+1; d = c+1
                faces += [(a, c, b), (b, c, d)]
        self._add(mat, verts, normals, uvs, faces)

    def beveled_box(self, mat, center, size, bevel=0.006, seg=5, rz=0.0):
        """Kotak tepi membulat: 3 slab + 12 silinder tepi + 8 bola sudut.
        rz memutar seluruh kotak di sumbu Z (antena paddle miring)."""
        sx, sy, sz = size
        r = min(bevel, min(size)/2 * 0.92)
        m = rot_matrix(0, 0, rz)
        def C(dx, dy, dz):
            return addv(center, apply(m, (dx, dy, dz)))
        self.box(mat, center, (sx-2*r, sy-2*r, sz), rot=(0, 0, rz))
        self.box(mat, center, (sx-2*r, sy, sz-2*r), rot=(0, 0, rz))
        self.box(mat, center, (sx, sy-2*r, sz-2*r), rot=(0, 0, rz))
        hx, hy, hz = sx/2-r, sy/2-r, sz/2-r
        for sy_ in (-1, 1):
            for sz_ in (-1, 1):
                self.cylinder(mat, C(0, sy_*hy, sz_*hz), r, sx-2*r,
                              rot=(0, 0, math.pi/2+rz), seg=seg, cap=False)
                self.cylinder(mat, C(sy_*hx, 0, sz_*hz), r, sy-2*r,
                              rot=(0, 0, rz), seg=seg, cap=False)
                self.cylinder(mat, C(sy_*hx, sz_*hy, 0), r, sz-2*r,
                              rot=(math.pi/2, 0, rz), seg=seg, cap=False)
        for ax in (-1, 1):
            for ay in (-1, 1):
                for az in (-1, 1):
                    self.sphere(mat, C(ax*hx, ay*hy, az*hz), r,
                                seg=7, rings=4)
        # garis sambungan dua belahan casing (parting line) di keliling sisi
        if min(size) > 0.016:
            seam = "vent"
            self.box(seam, C(0, 0, sz/2+0.0002), (sx*0.985, 0.0008, 0.0005),
                     rot=(0, 0, rz))
            self.box(seam, C(0, 0, -sz/2-0.0002), (sx*0.985, 0.0008, 0.0005),
                     rot=(0, 0, rz))
            self.box(seam, C(sx/2+0.0002, 0, 0), (0.0005, 0.0008, sz*0.985),
                     rot=(0, 0, rz))
            self.box(seam, C(-sx/2-0.0002, 0, 0), (0.0005, 0.0008, sz*0.985),
                     rot=(0, 0, rz))

    def tube(self, mat, points, radius, seg=10, closed=False, steps=7):
        """Tabung mengikuti kurva Catmull-Rom lewat titik-titik kontrol."""
        pts = [tuple(p) for p in points]
        if closed:
            ext = [pts[-1]] + pts + [pts[0], pts[1]]
        else:
            ext = [pts[0]] + pts + [pts[-1]]
        samples = []
        for i in range(len(ext) - 3):
            p0, p1, p2, p3 = ext[i:i+4]
            for s in range(steps):
                t = s / steps; t2, t3 = t*t, t*t*t
                samples.append(tuple(
                    0.5*((2*p1[k]) + (-p0[k]+p2[k])*t +
                         (2*p0[k]-5*p1[k]+4*p2[k]-p3[k])*t2 +
                         (-p0[k]+3*p1[k]-3*p2[k]+p3[k])*t3)
                    for k in range(3)))
        if not closed:
            samples.append(pts[-1])
        verts, normals, uvs, faces = [], [], [], []
        up = (0.0, 1.0, 0.0)
        n_ring = len(samples)
        for i, c in enumerate(samples):
            nxt = samples[(i+1) % n_ring] if closed else samples[min(i+1, n_ring-1)]
            prv = samples[(i-1) % n_ring] if closed else samples[max(i-1, 0)]
            tan = tuple(nxt[k]-prv[k] for k in range(3))
            tl = math.sqrt(sum(v*v for v in tan)) or 1.0
            tan = tuple(v/tl for v in tan)
            ref = up if abs(tan[1]) < 0.9 else (1.0, 0.0, 0.0)
            side = (tan[1]*ref[2]-tan[2]*ref[1], tan[2]*ref[0]-tan[0]*ref[2],
                    tan[0]*ref[1]-tan[1]*ref[0])
            sl = math.sqrt(sum(v*v for v in side)) or 1.0
            side = tuple(v/sl for v in side)
            upv = (side[1]*tan[2]-side[2]*tan[1], side[2]*tan[0]-side[0]*tan[2],
                   side[0]*tan[1]-side[1]*tan[0])
            for j in range(seg):
                a = 2*math.pi*j/seg
                n = tuple(math.cos(a)*side[k] + math.sin(a)*upv[k]
                          for k in range(3))
                verts.append(addv(c, tuple(radius*v for v in n)))
                normals.append(n); uvs.append((j/seg, i*0.15))
        rng = range(n_ring) if closed else range(n_ring - 1)
        for i in rng:
            i2 = (i + 1) % n_ring
            for j in range(seg):
                j2 = (j + 1) % seg
                a, b = i*seg+j, i*seg+j2
                c, d = i2*seg+j, i2*seg+j2
                faces += [(a, c, b), (b, c, d)]
        self._add(mat, verts, normals, uvs, faces)
        if not closed:  # ujung kabel membulat, bukan terpotong rata
            self.sphere(mat, samples[0], radius, seg=8, rings=4)
            self.sphere(mat, samples[-1], radius, seg=8, rings=4)

    # ---- label & silkscreen (teks asli lewat tekstur) ----
    def brand_plate(self, x, y, z, w, h, brand, model, spec, rot=(0, 0, 0)):
        slug = (brand + "-" + model).lower().replace(" ", "-")
        mat = "label_" + slug
        if mat not in MATERIALS:
            MATERIALS[mat] = _mat((1, 1, 1), 0.55, 0.0, tex=mat)
            DYNAMIC_TEX[mat] = {"kind": "label", "brand": brand,
                                "model": model, "spec": spec}
        self.quad(mat, (x, y, z), w, h, rot=rot)
        # bingkai tipis di belakang label, mengikuti arah normal
        off = apply(rot_matrix(*rot), (0, 0, -0.0008))
        self.box("metal_dark", addv((x, y, z), off),
                 (w + 0.002, h + 0.002, 0.0012), rot=rot)

    def silk(self, x, y, z, w, h, text, color=(235, 238, 240), rot=(0, 0, 0),
             align="center"):
        slug = "silk_" + "".join(c if c.isalnum() else "_" for c in text)[:48]
        slug += "_" + str(abs(hash((text, color, align))) % 99999)
        if slug not in MATERIALS:
            MATERIALS[slug] = _mat((1, 1, 1), 0.6, 0.0, tex=slug, alpha=True)
            DYNAMIC_TEX[slug] = {"kind": "silk", "text": text,
                                 "color": color, "align": align}
        self.quad(slug, (x, y, z), w, h, rot=rot)

    def screen(self, x, y, z, w, h, lines, brand):
        slug = "screen_" + brand.lower() + "_" + str(abs(hash(tuple(lines))) % 9999)
        if slug not in MATERIALS:
            MATERIALS[slug] = _mat((1, 1, 1), 0.35, 0.0,
                                   emis=(0.22, 0.32, 0.38), tex=slug)
            DYNAMIC_TEX[slug] = {"kind": "screen", "lines": lines,
                                 "brand": brand}
        self.box("port_black", (x, y, z), (w + 0.006, h + 0.006, 0.004))
        self.quad(slug, (x, y, z + 0.0022), w, h)

    # ---- detail perangkat ----
    def screw(self, x, y, z, r=0.0028, rot=(math.pi/2, 0, 0)):
        m = rot_matrix(*rot)
        # washer datar + kepala sekrup membulat + alur silang phillips
        off = apply(m, (0, -0.0006, 0))
        self.cylinder("metal_dark", addv((x, y, z), off), r*1.45, 0.0007,
                      rot=rot, seg=12)
        self.cylinder("metal", (x, y, z), r, 0.0018, rot=rot, seg=12,
                      radius_top=r*0.82)
        for ang in (0.6, 0.6 + math.pi/2):
            off = apply(m, (0, 0.0016, 0))
            self.box("port_black", addv((x, y, z), off),
                     (r*1.45, 0.0007, r*0.32),
                     rot=(rot[0], rot[1], rot[2] + ang))

    def rj45(self, x, y, z, mat="port_black", led=True, shield=False):
        if shield:
            # selubung logam + jari pegas grounding di tepi atas/bawah
            self.box("metal", (x, y, z), (0.0155, 0.0135, 0.0045))
            for i in range(3):
                fx = x - 0.0045 + i*0.0045
                self.box("steel", (fx, y + 0.0071, z + 0.0012),
                         (0.0022, 0.0012, 0.0032))
                self.box("steel", (fx, y - 0.0071, z + 0.0012),
                         (0.0022, 0.0012, 0.0032))
        self.box(mat, (x, y, z + 0.0008), (0.014, 0.013, 0.004))
        self.box("port_black", (x, y, z + 0.0022), (0.0115, 0.0105, 0.002))
        # dinding dalam + lidah plastik + takik latch di atas
        self.box("port_grey", (x, y - 0.0032, z + 0.0028),
                 (0.0105, 0.0028, 0.0016))
        self.box("port_black", (x, y + 0.0048, z + 0.0030),
                 (0.0042, 0.0016, 0.0012))
        # 8 pin emas satu-satu, miring seperti kontak RJ45 asli
        for i in range(8):
            px = x - 0.0042 + i*0.0012
            self.quad("gold", (px, y + 0.0036, z + 0.0029),
                      0.00065, 0.0032, rot=(0.5, 0, 0))
        if led:
            for sx, lm in ((-1, "led_green"), (1, "led_amber")):
                self.box("port_black", (x + sx*0.0052, y + 0.0054, z + 0.0024),
                         (0.0027, 0.0023, 0.0012))
                self.sphere(lm, (x + sx*0.0052, y + 0.0054, z + 0.0031),
                            0.00105, seg=8, rings=3)

    def sfp(self, x, y, z, filled=True, accent="accent_siska", label="10G"):
        """Kandang SFP/SFP+: rel logam berperforasi, modul + bail handle."""
        self.box("metal", (x, y + 0.0058, z + 0.001), (0.0165, 0.0016, 0.006))
        self.box("metal", (x, y - 0.0058, z + 0.001), (0.0165, 0.0016, 0.006))
        self.box("metal", (x - 0.0078, y, z + 0.001), (0.0016, 0.013, 0.006))
        self.box("metal", (x + 0.0078, y, z + 0.001), (0.0016, 0.013, 0.006))
        # perforasi ventilasi/EMI di rel atas kandang
        for i in range(4):
            self.box("port_black", (x - 0.0048 + i*0.0032, y + 0.0067,
                                    z + 0.001), (0.0013, 0.0006, 0.0038))
        # tab pegas grounding kiri-kanan
        for sx in (-1, 1):
            self.box("steel", (x + sx*0.0088, y, z + 0.002),
                     (0.0012, 0.007, 0.0035), rot=(0, sx*0.25, 0))
        self.box("port_black", (x, y, z + 0.0005), (0.0145, 0.0105, 0.004))
        if filled:
            self.box("metal_dark", (x, y, z + 0.007), (0.0138, 0.0092, 0.011))
            # sirip heatsink halus di badan modul
            for i in range(5):
                self.box("metal", (x - 0.0048 + i*0.0024, y + 0.0049,
                                   z + 0.007), (0.0012, 0.0012, 0.0095))
            self.box(accent, (x, y + 0.0028, z + 0.0128),
                     (0.011, 0.0028, 0.0012))
            for sx in (-1, 1):  # port LC duplex + latch + ferrule
                px = x + sx*0.0032
                self.box("port_black", (px, y - 0.0012, z + 0.0128),
                         (0.0048, 0.0048, 0.0016))
                self.cylinder("label", (px, y - 0.0012, z + 0.0138),
                              0.0011, 0.0012, rot=(math.pi/2, 0, 0), seg=10)
                self.box("port_grey", (px, y + 0.0018, z + 0.0132),
                         (0.0032, 0.0012, 0.0022), rot=(0.35, 0, 0))
            self.tube("metal", [(x - 0.006, y - 0.004, z + 0.010),
                                (x - 0.0065, y - 0.009, z + 0.015),
                                (x - 0.003, y - 0.0115, z + 0.018),
                                (x + 0.003, y - 0.0115, z + 0.018),
                                (x + 0.0065, y - 0.009, z + 0.015),
                                (x + 0.006, y - 0.004, z + 0.010)],
                      0.0009, seg=7, steps=3)
            self.silk(x, y - 0.0085, z + 0.0042, 0.016, 0.0035, label,
                      color=(200, 208, 216))

    def sc_port(self, x, y, z, plugged=False):
        """Adapter SC/APC hijau: flange, nut heksagonal, ferrule, boot."""
        self.box("port_green", (x, y, z), (0.0135, 0.0115, 0.005))
        self.cylinder("port_green", (x, y, z + 0.0032), 0.0052, 0.0032,
                      rot=(math.pi/2, 0, 0), seg=6)  # nut heksagonal
        self.box("port_black", (x, y, z + 0.0042), (0.0075, 0.0075, 0.0022))
        self.box("port_black", (x, y + 0.0046, z + 0.0046),
                 (0.0022, 0.0016, 0.0012))  # takik kunci APC
        self.cylinder("label", (x, y, z + 0.0052), 0.0019, 0.0028,
                      rot=(math.pi/2, 0, 0), seg=14)
        self.cylinder("port_black", (x, y, z + 0.0067), 0.00055, 0.0008,
                      rot=(math.pi/2, 0, 0), seg=8)  # lubang ferrule
        self.screw(x - 0.0095, y, z + 0.0012, r=0.0018)
        self.screw(x + 0.0095, y, z + 0.0012, r=0.0018)
        if plugged:
            self.box("port_green", (x, y, z + 0.009), (0.009, 0.009, 0.010))
            self.box("port_green", (x, y + 0.0052, z + 0.010),
                     (0.004, 0.0018, 0.007), rot=(0.3, 0, 0))  # latch
            for i in range(3):  # boot berusuk
                self.cylinder("fiber_yellow", (x, y, z + 0.0155 + i*0.0032),
                              0.0031 - i*0.0004, 0.0026,
                              rot=(math.pi/2, 0, 0), seg=12)

    def console_usb(self, x, y, z):
        self.rj45(x, y, z, mat="port_grey", led=False)
        self.silk(x, y + 0.0105, z + 0.0032, 0.02, 0.004, "CONSOLE",
                  color=(190, 198, 206))
        ux = x + 0.024
        self.box("metal", (ux, y, z + 0.001), (0.0135, 0.006, 0.004))
        self.box("port_blue", (ux, y - 0.0008, z + 0.0028),
                 (0.011, 0.0022, 0.0016))
        self.silk(ux, y + 0.0105, z + 0.0032, 0.014, 0.004, "USB",
                  color=(190, 198, 206))

    def led_row(self, x0, y, z, n, mats=("led_green",), gap=0.008):
        for i in range(n):
            # bezel gelap + lensa LED membulat
            self.cylinder("port_black", (x0 + i*gap, y, z), 0.0019, 0.0014,
                          rot=(math.pi/2, 0, 0), seg=12)
            self.sphere(mats[i % len(mats)], (x0 + i*gap, y, z + 0.0007),
                        0.00145, seg=8, rings=3)

    def vents_top(self, cx, y, cz, w, d, rows=8, cols=1):
        for i in range(rows):
            zz = cz - d/2 + d*(i + 0.5)/rows
            for c in range(cols):
                xx = cx - w/2 + w*(c + 0.5)/cols
                seg_w = w/cols*0.82
                for k in range(3):  # slot bersegmen dengan jembatan plastik
                    self.box("vent",
                             (xx - seg_w/2 + seg_w*(k+0.5)/3, y, zz),
                             (seg_w/3*0.78, 0.0014, d/rows*0.40))

    def vents_side(self, x, cy, cz, h, d, rows=6):
        for i in range(rows):
            yy = cy - h/2 + h*(i + 0.5)/rows
            for k in range(4):
                self.box("vent", (x, yy, cz - d/2 + d*(k+0.5)/4),
                         (0.0014, h/rows*0.40, d/4*0.78))

    def vents_front(self, cx, cy, z, w, h, cols=10, rows=4):
        for r in range(rows):
            for c in range(cols):
                xx = cx - w/2 + w*(c+0.5)/cols
                yy = cy - h/2 + h*(r+0.5)/rows
                rr = min(w/cols, h/rows)*0.30
                self.cylinder("metal_dark", (xx, yy, z), rr*1.18, 0.0012,
                              rot=(math.pi/2, 0, 0), seg=12)
                self.cylinder("vent", (xx, yy, z + 0.0006), rr, 0.0014,
                              rot=(math.pi/2, 0, 0), seg=12)

    def fan_grill(self, x, y, z, r=0.016):
        self.cylinder("port_black", (x, y, z), r, 0.003,
                      rot=(math.pi/2, 0, 0), seg=28)
        # bilah kipas di balik grill
        for i in range(7):
            a = 2*math.pi*i/7
            self.box("body_grey",
                     (x + r*0.52*math.cos(a), y + r*0.52*math.sin(a),
                      z + 0.0008), (r*0.78, r*0.30, 0.0009),
                     rot=(0.45, 0, a + 0.5))
        for rr in (0.30, 0.50, 0.70, 0.90):
            pts = [(x + r*rr*math.cos(2*math.pi*i/24),
                    y + r*rr*math.sin(2*math.pi*i/24), z + 0.0018)
                   for i in range(24)]
            self.tube("metal_dark", pts, 0.0008, seg=5, closed=True, steps=1)
        for i in range(8):
            a = math.pi*i/4
            self.box("metal_dark",
                     (x + r*0.5*math.cos(a), y + r*0.5*math.sin(a), z+0.0018),
                     (r*0.95, 0.0015, 0.0012), rot=(0, 0, a))
        self.cylinder("body_grey", (x, y, z + 0.002), r*0.22, 0.002,
                      rot=(math.pi/2, 0, 0), seg=16)
        self.cylinder("accent_rackpro", (x, y, z + 0.0032), r*0.10, 0.0012,
                      rot=(math.pi/2, 0, 0), seg=12)

    def antenna_paddle(self, x, y, z, length=0.16, tilt=0.18, mat="body_tepilink",
                       accent="accent_tepilink"):
        """Antena pipih berengsel: knuckle, ring detent, seam, ujung cap."""
        self.cylinder("body_dark", (x, y + 0.007, z), 0.010, 0.014, seg=16)
        for dz in (-0.0075, 0.0075):  # knuckle engsel sumbu Z
            self.cylinder("body_grey", (x, y + 0.014, z + dz), 0.0062,
                          0.005, rot=(math.pi/2, 0, 0), seg=14)
        self.cylinder("steel", (x, y + 0.014, z), 0.0026, 0.021,
                      rot=(math.pi/2, 0, 0), seg=10)  # pin engsel
        cx = x + math.sin(tilt) * length/2
        cy = y + 0.012 + math.cos(tilt) * length/2
        self.beveled_box(mat, (cx, cy, z), (0.034, length, 0.013),
                         bevel=0.006, seg=4, rz=-tilt)
        px = x + math.sin(tilt) * length*0.52
        py = y + 0.012 + math.cos(tilt) * length*0.52
        self.box("gloss_black", (px, py, z + 0.0068),
                 (0.024, length*0.78, 0.0014), rot=(0, 0, -tilt))
        self.box(accent, (px, py, z + 0.0078),
                 (0.004, length*0.62, 0.0012), rot=(0, 0, -tilt))
        # garis seam tepi + cap ujung + ring pangkal
        self.box("vent", (px, py, z - 0.0068), (0.026, length*0.80, 0.001),
                 rot=(0, 0, -tilt))
        tx = x + math.sin(tilt) * length*0.99
        ty = y + 0.012 + math.cos(tilt) * length*0.99
        self.box(accent, (tx, ty, z), (0.030, 0.008, 0.014),
                 rot=(0, 0, -tilt))
        bx = x + math.sin(tilt) * 0.012
        by = y + 0.012 + math.cos(tilt) * 0.012
        self.box("body_dark", (bx, by, z), (0.036, 0.010, 0.015),
                 rot=(0, 0, -tilt))

    def antenna_blade(self, x, y, z, length=0.15, tilt=0.14, mat="body_makrotrik",
                      accent="accent_makrotrik"):
        """Antena blade meruncing berengsel khas SMB (MakroTrik)."""
        self.cylinder("body_dark", (x, y + 0.007, z), 0.009, 0.014, seg=16)
        for dz in (-0.006, 0.006):
            self.cylinder("body_grey", (x, y + 0.014, z + dz), 0.0052,
                          0.004, rot=(math.pi/2, 0, 0), seg=12)
        self.cylinder("steel", (x, y + 0.014, z), 0.0022, 0.017,
                      rot=(math.pi/2, 0, 0), seg=10)
        for i in range(4):  # segmen meruncing ke ujung
            f0, f1 = i/4, (i+1)/4
            fm = (f0+f1)/2
            cx = x + math.sin(tilt) * length*fm
            cy = y + 0.012 + math.cos(tilt) * length*fm
            self.beveled_box(mat, (cx, cy, z),
                             (0.019 - fm*0.005, length/4+0.004,
                              0.010 - fm*0.003),
                             bevel=0.003, seg=3, rz=-tilt)
        tx = x + math.sin(tilt) * length*0.94
        ty = y + 0.012 + math.cos(tilt) * length*0.94
        self.box(accent, (tx, ty, z), (0.016, length*0.10, 0.009),
                 rot=(0, 0, -tilt))
        # rusuk penguat memanjang
        cx = x + math.sin(tilt) * length*0.5
        cy = y + 0.012 + math.cos(tilt) * length*0.5
        self.box("vent", (cx, cy, z + 0.0048), (0.003, length*0.72, 0.001),
                 rot=(0, 0, -tilt))

    def antenna_cyl(self, x, y, z, length=0.20, tilt=0.10, mat="body_white"):
        """Antena silinder outdoor berengsel + ring + cap ujung."""
        self.cylinder("body_dark", (x, y + 0.009, z), 0.011, 0.018, seg=16)
        self.cylinder("metal_dark", (x, y + 0.020, z), 0.0085, 0.010,
                      rot=(0, 0, -tilt), seg=14)  # knuckle engsel
        cx = x + math.sin(tilt) * length/2
        cy = y + 0.016 + math.cos(tilt) * length/2
        self.cylinder(mat, (cx, cy, z), 0.0075, length, rot=(0, 0, -tilt),
                      seg=18, radius_top=0.0055)
        for f in (0.18, 0.42, 0.66, 0.88):
            rx = x + math.sin(tilt) * length*f
            ry = y + 0.016 + math.cos(tilt) * length*f
            self.cylinder("body_grey", (rx, ry, z),
                          0.0082 - f*0.0018, 0.006, rot=(0, 0, -tilt), seg=16)
        tx = x + math.sin(tilt) * length*1.005
        ty = y + 0.016 + math.cos(tilt) * length*1.005
        self.sphere(mat, (tx, ty, z), 0.0056, seg=12, rings=6)

    def feet(self, w, d, y=0.003):
        for sx in (-1, 1):
            for sz in (-1, 1):
                fx, fz = sx*(w/2-0.022), sz*(d/2-0.022)
                self.cylinder("rubber", (fx, y, fz), 0.0095, 0.006, seg=18)
                self.cylinder("rubber", (fx, y + 0.0035, fz), 0.0075, 0.002,
                              seg=18)
                # alur melingkar kaki karet
                self.cylinder("vent", (fx, y - 0.0018, fz), 0.0082, 0.0012,
                              seg=18)
                self.cylinder("rubber", (fx, y - 0.0028, fz), 0.0062, 0.0012,
                              seg=18)

    def rack_ears(self, w, h, z):
        for sx in (-1, 1):
            self.box("metal_dark", (sx*(w/2+0.011), h/2, z),
                     (0.022, h*0.94, 0.0035))
            self.box("metal", (sx*(w/2+0.0215), h/2, z - 0.004),
                     (0.002, h*0.94, 0.012))  # lipatan tepi kuping rack
            for yy in (h*0.20, h*0.50, h*0.80):
                # rangka cage-nut + lubang persegi
                self.box("steel", (sx*(w/2+0.011), yy, z + 0.0018),
                         (0.0105, 0.0105, 0.0012))
                self.box("port_black", (sx*(w/2+0.011), yy, z + 0.0024),
                         (0.0075, 0.0075, 0.0016))
            self.screw(sx*(w/2+0.011), h*0.50, z + 0.0032, r=0.0034)

    def psu_slot(self, x, y, z, w=0.085, h=0.036, brand="Siska"):
        self.box("metal_dark", (x, y, z), (w, h, 0.007))
        self.box("body_dark", (x - w/2 + 0.016, y, z + 0.004),
                 (0.020, 0.016, 0.003))  # inlet IEC C14
        self.box("port_black", (x - w/2 + 0.016, y, z + 0.0058),
                 (0.014, 0.011, 0.0016))
        for dx, dy in ((-0.0035, 0.0025), (0.0035, 0.0025), (0, -0.003)):
            self.box("steel", (x - w/2 + 0.016 + dx, y + dy, z + 0.0062),
                     (0.0016, 0.0032, 0.0012))  # pin IEC
        self.fan_grill(x + 0.012, y, z + 0.0038, r=min(h*0.36, 0.013))
        # slot ventilasi PSU di kanan fan
        for i in range(3):
            self.box("vent", (x + w/2 - 0.030, y - 0.008 + i*0.008,
                              z + 0.0038), (0.012, 0.003, 0.0012))
        self.led_row(x + w/2 - 0.020, y + 0.008, z + 0.0042, 2, gap=0.007)
        self.silk(x + w/2 - 0.016, y - 0.009, z + 0.0042, 0.03, 0.0045,
                  "PSU OK", color=(190, 198, 206))
        # latch pelepas + handle tarik PSU
        self.box(accent_mat(brand), (x - w/2 + 0.005, y, z + 0.005),
                 (0.005, 0.014, 0.003))
        self.tube("metal", [(x - w/2 + 0.004, y - h/2 + 0.004, z + 0.004),
                            (x - w/2 + 0.004, y - h/2 + 0.002, z + 0.013),
                            (x, y - h/2 - 0.001, z + 0.016),
                            (x + w/2 - 0.004, y - h/2 + 0.002, z + 0.013),
                            (x + w/2 - 0.004, y - h/2 + 0.004, z + 0.004)],
                  0.0016, seg=7, steps=3)
        self.screw(x - w/2 + 0.005, y + h/2 - 0.005, z + 0.004, r=0.0022)
        self.screw(x + w/2 - 0.005, y + h/2 - 0.005, z + 0.004, r=0.0022)

    def buttons(self, x, y, z, brand="TepiLink"):
        """Tombol power/WPS berbezel cincin + lubang reset + silkscreen."""
        for dx, mat, lab in ((0, "body_dark", "POWER"),
                             (0.020, accent_mat(brand), "WPS")):
            self.cylinder("metal_dark", (x + dx, y, z + 0.0012), 0.0058,
                          0.0022, rot=(math.pi/2, 0, 0), seg=18)
            self.cylinder(mat, (x + dx, y, z + 0.0024), 0.0044, 0.0032,
                          rot=(math.pi/2, 0, 0), seg=18)
            self.sphere(mat, (x + dx, y, z + 0.0038), 0.0036,
                        seg=12, rings=5)
            self.silk(x + dx, y - 0.009, z + 0.0022, 0.02, 0.004, lab,
                      color=(120, 130, 138))
        self.cylinder("metal_dark", (x + 0.037, y, z + 0.0012), 0.0028,
                      0.002, rot=(math.pi/2, 0, 0), seg=12)
        self.cylinder("port_black", (x + 0.037, y, z + 0.0018), 0.0018,
                      0.003, rot=(math.pi/2, 0, 0), seg=10)
        self.silk(x + 0.037, y - 0.009, z + 0.0022, 0.018, 0.004, "RESET",
                  color=(120, 130, 138))

    def patch_cable(self, x, y, z, mat="cable_blue", drop=0.11, side=1):
        """Kabel patch: plug+latch, boot berusuk, lengkung jatuh alami."""
        self.box("label", (x, y, z + 0.007), (0.0105, 0.0095, 0.014))
        # kontak emas plug + latch transparan di atas
        for i in range(8):
            self.quad("gold", (x - 0.0042 + i*0.0012, y + 0.0058, z + 0.003),
                      0.00065, 0.005, rot=(-math.pi/2, 0, 0))
        self.box("port_grey", (x, y + 0.0068, z + 0.010),
                 (0.0042, 0.0014, 0.016), rot=(-0.18, 0, 0))
        for i in range(4):  # boot strain-relief berusuk meruncing
            self.cylinder(mat, (x, y, z + 0.0165 + i*0.0042),
                          0.0046 - i*0.00045, 0.0034,
                          rot=(math.pi/2, 0, 0), seg=12)
        self.tube(mat, [(x, y, z + 0.030),
                        (x + side*0.006, y - 0.002, z + 0.052),
                        (x + side*0.020, y - drop*0.18, z + 0.068),
                        (x + side*0.045, y - drop*0.48, z + 0.072),
                        (x + side*0.068, y - drop*0.80, z + 0.064),
                        (x + side*0.085, y - drop, z + 0.052)],
                  0.0030, seg=10, steps=5)

    def fiber_cable(self, x, y, z, drop=0.09, side=1):
        for i in range(3):  # boot fiber berusuk
            self.cylinder("fiber_yellow", (x, y, z + 0.014 + i*0.003),
                          0.0026 - i*0.0004, 0.0024,
                          rot=(math.pi/2, 0, 0), seg=10)
        self.tube("fiber_yellow",
                  [(x, y, z + 0.022),
                   (x + side*0.005, y - 0.002, z + 0.040),
                   (x + side*0.018, y - drop*0.22, z + 0.054),
                   (x + side*0.040, y - drop*0.55, z + 0.056),
                   (x + side*0.058, y - drop*0.85, z + 0.050),
                   (x + side*0.070, y - drop, z + 0.040)],
                  0.0013, seg=8, steps=5)

    def tri_count(self):
        return sum(len(p[3]) for p in self.parts.values())

    def bounds(self):
        vs = [v for p in self.parts.values() for v in p[0]]
        return tuple((min(v[i] for v in vs), max(v[i] for v in vs))
                     for i in range(3))

# ------------------------------------------------------------------ model
def router_rumahan():
    m = Mesh("router-rumahan", "TepiLink", "Pemanah AX23", "rumahan")
    w, h, d = 0.22, 0.038, 0.15
    m.beveled_box("body_tepilink", (0, h/2+0.006, 0), (w, h, d), bevel=0.010)
    m.beveled_box("body_white", (0, h+0.0065, 0.004), (w*0.82, 0.004, d*0.78),
                  bevel=0.002)
    m.box("accent_tepilink", (0, 0.014, d/2+0.0008), (w*0.94, 0.005, 0.0016))
    m.vents_top(0, h+0.0088, -0.038, w*0.66, 0.045, rows=6, cols=3)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.016), h+0.0085, sz*(d/2-0.016), r=0.0024,
                    rot=(0, 0, 0))
    z = d/2
    m.led_row(-0.088, 0.033, z+0.0012, 7, gap=0.009,
              mats=("led_green", "led_green", "led_cyan", "led_green",
                    "led_green", "led_off", "led_green"))
    m.silk(-0.061, 0.0275, z+0.0016, 0.075, 0.0042,
           "PWR  WAN  2.4G  5G  LAN  USB  WPS", color=(90, 105, 112))
    m.brand_plate(0.058, 0.032, z+0.0012, 0.082, 0.017,
                  "TepiLink", "Pemanah AX23", "AX3000 WiFi 6")
    m.rj45(-0.082, 0.020, z+0.001, mat="port_blue")
    m.silk(-0.082, 0.0105, z+0.0028, 0.02, 0.004, "WAN",
           color=(90, 105, 112))
    for i in range(4):
        m.rj45(-0.056 + i*0.019, 0.020, z+0.001, mat="port_yellow")
    m.silk(-0.0275, 0.0105, z+0.0028, 0.07, 0.004,
           "LAN1   LAN2   LAN3   LAN4", color=(90, 105, 112))
    m.patch_cable(-0.082, 0.020, z+0.004, "cable_blue", drop=0.05, side=-1)
    m.cylinder("port_black", (0.062, 0.020, z+0.002), 0.0042, 0.005,
               rot=(math.pi/2, 0, 0), seg=14)
    m.silk(0.062, 0.0105, z+0.0028, 0.018, 0.004, "DC 12V",
           color=(90, 105, 112))
    m.buttons(0.080, 0.020, z, "TepiLink")
    for i, ax in enumerate((-0.088, -0.032, 0.032, 0.088)):
        m.antenna_paddle(ax, h+0.004, -d/2+0.016, 0.165,
                         tilt=(0.30 if i == 0 else -0.30 if i == 3 else
                               0.08 if i == 1 else -0.08))
    return m

def router_kantor():
    m = Mesh("router-kantor", "MakroTrik", "hAP ac3", "kantor")
    w, h, d = 0.32, 0.046, 0.21
    m.beveled_box("body_makrotrik", (0, h/2+0.006, 0), (w, h, d), bevel=0.007)
    m.box("accent_makrotrik", (0, h+0.0062, d/2-0.012), (w*0.96, 0.0022, 0.006))
    m.vents_top(-0.055, h+0.0072, -0.01, w*0.52, d*0.62, rows=10, cols=2)
    m.vents_side(-w/2-0.0006, h/2+0.006, -0.01, h*0.66, d*0.62, rows=6)
    m.vents_side(w/2+0.0006, h/2+0.006, -0.01, h*0.66, d*0.62, rows=6)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.018), h+0.0072, sz*(d/2-0.018), r=0.0026,
                    rot=(0, 0, 0))
    z = d/2
    for i in range(8):
        m.rj45(-0.128 + i*0.0195, 0.025, z+0.001, shield=True,
               mat="port_blue" if i < 2 else "port_black")
    m.silk(-0.060, 0.0135, z+0.0032, 0.17, 0.0045,
           "WAN1   WAN2   LAN1  LAN2  LAN3  LAN4  LAN5  LAN6",
           color=(200, 205, 212))
    m.sfp(0.058, 0.025, z+0.001, accent="accent_makrotrik", label="SFP1")
    m.sfp(0.082, 0.025, z+0.001, filled=False, accent="accent_makrotrik",
          label="SFP2")
    m.console_usb(0.112, 0.025, z+0.001)
    m.led_row(-0.146, 0.043, z+0.0012, 4, gap=0.008)
    m.silk(-0.134, 0.0375, z+0.0016, 0.045, 0.004, "PWR SYS WAN VPN",
           color=(200, 205, 212))
    m.brand_plate(0.108, 0.043, z+0.0012, 0.088, 0.016,
                  "MakroTrik", "hAP ac3", "Dual-WAN Gigabit")
    m.patch_cable(-0.128, 0.025, z+0.004, "cable_blue", drop=0.055, side=-1)
    m.antenna_blade(-0.132, h+0.004, -d/2+0.02, 0.15, tilt=0.16)
    m.antenna_blade(0.132, h+0.004, -d/2+0.02, 0.15, tilt=-0.16)
    return m

def router_enterprise():
    m = Mesh("router-enterprise", "Siska", "XR9000", "enterprise")
    w, h, d = 0.44, 0.088, 0.34
    m.box("body_siska", (0, h/2, 0), (w, h, d))
    m.beveled_box("metal_dark", (0, h/2, d/2-0.004), (w-0.004, h-0.004, 0.010),
                  bevel=0.003)
    m.box("accent_siska", (0, h-0.006, d/2+0.0016), (w*0.98, 0.0035, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.02, h*0.72, d*0.72, rows=9)
    m.vents_side(w/2+0.0006, h/2, -0.02, h*0.72, d*0.72, rows=9)
    z = d/2 + 0.001
    for row, yy in enumerate((0.063, 0.034)):
        for i in range(8):
            m.rj45(-0.188 + i*0.0195, yy, z, shield=True)
    m.silk(-0.120, 0.0755, z+0.0032, 0.16, 0.0045,
           "GE0/1  GE0/2  GE0/3  GE0/4  GE0/5  GE0/6  GE0/7  GE0/8",
           color=(205, 214, 228))
    for i in range(4):
        m.sfp(-0.188 + i*0.026, 0.013, z, filled=(i < 3), label=f"XGE{i+1}")
    m.screen(0.045, 0.060, z, 0.082, 0.030,
             ["XR9000  CORE", "CPU 23%  MEM 41%", "TEMP 41C  FAN OK"],
             "Siska")
    m.console_usb(0.045, 0.020, z)
    m.psu_slot(0.158, 0.063, z, w=0.088, h=0.037)
    m.psu_slot(0.158, 0.022, z, w=0.088, h=0.037)
    m.led_row(-0.202, 0.082, z+0.0012, 5, gap=0.008,
              mats=("led_green", "led_green", "led_cyan", "led_green",
                    "led_amber"))
    m.silk(-0.186, 0.0765, z+0.0016, 0.055, 0.004, "PWR SYS ACT ALM FAN",
           color=(205, 214, 228))
    m.brand_plate(-0.055, 0.082, z+0.0012, 0.105, 0.015,
                  "Siska", "XR9000", "Core Router 2U")
    m.patch_cable(-0.188, 0.063, z+0.004, "cable_grey", drop=0.10, side=-1)
    return m

def switch_rumahan():
    m = Mesh("switch-rumahan", "TepiLink", "SG108", "rumahan")
    w, h, d = 0.165, 0.030, 0.098
    m.beveled_box("body_tepilink", (0, h/2+0.005, 0), (w, h, d), bevel=0.008)
    m.box("accent_tepilink", (0, 0.011, d/2+0.0008), (w*0.92, 0.004, 0.0016))
    m.vents_top(0, h+0.0062, -0.014, w*0.72, 0.04, rows=5, cols=3)
    m.feet(w, d)
    z = d/2
    for i in range(8):
        m.rj45(-0.063 + i*0.018, 0.019, z+0.001)
    m.silk(0.0, 0.0095, z+0.0028, 0.145, 0.004,
           "1        2        3        4        5        6        7        8",
           color=(90, 105, 112))
    m.led_row(-0.072, 0.031, z+0.0012, 2, gap=0.008)
    m.silk(-0.068, 0.0262, z+0.0016, 0.03, 0.0038, "PWR LINK",
           color=(90, 105, 112))
    m.brand_plate(0.010, h+0.0068, -0.006, 0.095, 0.042,
                  "TepiLink", "SG108", "8-Port Gigabit",
                  rot=(-math.pi/2, 0, 0))
    m.silk(0.052, 0.031, z+0.0016, 0.05, 0.005, "TEPILINK",
           color=(0, 120, 128))
    m.patch_cable(-0.063, 0.019, z+0.004, "cable_yellow", drop=0.035, side=-1)
    m.cylinder("port_black", (0.074, 0.019, z+0.002), 0.0038, 0.005,
               rot=(math.pi/2, 0, 0), seg=12)
    return m

def switch_kantor():
    m = Mesh("switch-kantor", "MakroTrik", "CRS327-24G", "kantor")
    w, h, d = 0.44, 0.044, 0.24
    m.box("body_makrotrik", (0, h/2, 0), (w, h, d))
    m.beveled_box("body_dark", (0, h/2, d/2-0.003), (w-0.004, h-0.004, 0.008),
                  bevel=0.0025)
    m.box("accent_makrotrik", (0, h-0.0045, d/2+0.0016), (w*0.98, 0.003, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.01, h*0.68, d*0.66, rows=6)
    m.vents_side(w/2+0.0006, h/2, -0.01, h*0.68, d*0.66, rows=6)
    z = d/2 + 0.001
    for row, yy in enumerate((0.030, 0.013)):
        for i in range(12):
            m.rj45(-0.198 + i*0.0178, yy, z, shield=True)
    m.silk(-0.100, 0.0395, z+0.0032, 0.22, 0.0042,
           "1    3    5    7    9    11   13   15   17   19   21   23",
           color=(200, 205, 212))
    m.silk(-0.100, 0.0048, z+0.0032, 0.22, 0.0042,
           "2    4    6    8    10   12   14   16   18   20   22   24",
           color=(200, 205, 212))
    for i in range(2):
        m.sfp(0.042 + i*0.026, 0.022, z, filled=(i == 0),
              accent="accent_makrotrik", label=f"SFP{i+1}")
    m.console_usb(0.108, 0.022, z)
    m.fan_grill(0.168, 0.022, z+0.001, r=0.0145)
    m.led_row(0.196, 0.036, z+0.0012, 3, gap=0.0075)
    m.brand_plate(0.150, 0.008, z+0.0012, 0.095, 0.013,
                  "MakroTrik", "CRS327-24G", "24-Port Managed")
    m.patch_cable(-0.198, 0.030, z+0.004, "cable_blue", drop=0.07, side=-1)
    m.patch_cable(-0.162, 0.013, z+0.004, "cable_yellow", drop=0.055, side=-1)
    return m

def switch_enterprise():
    m = Mesh("switch-enterprise", "Siska", "Katalis 48G", "enterprise")
    w, h, d = 0.44, 0.044, 0.36
    m.box("body_siska", (0, h/2, 0), (w, h, d))
    m.beveled_box("metal_dark", (0, h/2, d/2-0.003), (w-0.004, h-0.004, 0.008),
                  bevel=0.0025)
    m.box("accent_siska", (0, h-0.0045, d/2+0.0016), (w*0.98, 0.003, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.02, h*0.68, d*0.76, rows=6)
    m.vents_side(w/2+0.0006, h/2, -0.02, h*0.68, d*0.76, rows=6)
    z = d/2 + 0.001
    for row, yy in enumerate((0.030, 0.013)):
        for i in range(24):
            m.rj45(-0.206 + i*0.0142, yy, z, shield=True, led=(i % 2 == 0))
    m.silk(-0.043, 0.0395, z+0.0032, 0.34, 0.0042,
           "1   3   5   7   9   11  13  15  17  19  21  23  25  27  29  31  "
           "33  35  37  39  41  43  45  47", color=(205, 214, 228))
    for i in range(4):
        m.sfp(0.152 + (i % 2)*0.027, 0.031 - (i//2)*0.018, z,
              filled=(i < 3), label=f"10G{i+1}")
    m.led_row(-0.206, 0.041, z+0.0012, 4, gap=0.008)
    m.brand_plate(0.028, 0.041, z+0.0012, 0.10, 0.011,
                  "Siska", "Katalis 48G", "48-Port 10G Uplink")
    m.patch_cable(-0.206, 0.030, z+0.004, "cable_blue", drop=0.075, side=-1)
    m.patch_cable(-0.149, 0.013, z+0.004, "cable_grey", drop=0.06, side=1)
    return m

def olt_kecil():
    m = Mesh("olt-kecil", "Wahwei", "MA5604T", "kecil")
    w, h, d = 0.26, 0.046, 0.20
    m.beveled_box("body_wahwei", (0, h/2+0.006, 0), (w, h, d), bevel=0.006)
    m.box("accent_wahwei", (0, 0.013, d/2+0.0008), (w*0.95, 0.0045, 0.0016))
    m.vents_top(0, h+0.0072, -0.025, w*0.68, 0.09, rows=9, cols=2)
    m.vents_side(-w/2-0.0006, h/2+0.006, -0.01, h*0.62, d*0.6, rows=5)
    m.vents_side(w/2+0.0006, h/2+0.006, -0.01, h*0.62, d*0.6, rows=5)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.016), h+0.0072, sz*(d/2-0.016), r=0.0024,
                    rot=(0, 0, 0))
    z = d/2
    for i in range(4):
        m.sc_port(-0.098 + i*0.026, 0.027, z+0.001, plugged=(i < 2))
        m.box("led_green" if i < 3 else "led_red",
              (-0.098 + i*0.026, 0.041, z+0.0012), (0.0028, 0.002, 0.0016))
    m.silk(-0.059, 0.0155, z+0.0032, 0.105, 0.0045,
           "PON1     PON2     PON3     PON4", color=(205, 220, 210))
    m.fiber_cable(-0.098, 0.027, z+0.014, drop=0.055, side=-1)
    m.fiber_cable(-0.072, 0.027, z+0.014, drop=0.04, side=1)
    m.sfp(0.030, 0.027, z+0.001, accent="accent_wahwei", label="UPLINK")
    m.rj45(0.064, 0.027, z+0.001, mat="port_blue", shield=True)
    m.silk(0.064, 0.0155, z+0.0032, 0.024, 0.004, "MGMT",
           color=(205, 220, 210))
    m.console_usb(0.094, 0.027, z+0.001)
    m.led_row(-0.118, 0.044, z+0.0012, 3, gap=0.008,
              mats=("led_green", "led_green", "led_red"))
    m.silk(-0.110, 0.0385, z+0.0016, 0.04, 0.004, "PWR RUN LOS",
           color=(205, 220, 210))
    m.brand_plate(0.068, 0.044, z+0.0012, 0.088, 0.015,
                  "Wahwei", "MA5604T", "4-Port GPON OLT")
    return m

def olt_kantor():
    m = Mesh("olt-kantor", "Wahwei", "MA5612T", "kantor")
    w, h, d = 0.44, 0.044, 0.28
    m.box("body_wahwei", (0, h/2, 0), (w, h, d))
    m.beveled_box("body_dark", (0, h/2, d/2-0.003), (w-0.004, h-0.004, 0.008),
                  bevel=0.0025)
    m.box("accent_wahwei", (0, h-0.0045, d/2+0.0016), (w*0.98, 0.003, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.01, h*0.68, d*0.68, rows=6)
    m.vents_side(w/2+0.0006, h/2, -0.01, h*0.68, d*0.68, rows=6)
    z = d/2 + 0.001
    for i in range(8):
        m.sc_port(-0.192 + i*0.026, 0.019, z, plugged=(i in (0, 1, 4)))
        m.box("led_green" if i < 6 else "led_off",
              (-0.192 + i*0.026, 0.0335, z+0.0012), (0.0028, 0.002, 0.0016))
    m.silk(-0.101, 0.0068, z+0.0032, 0.20, 0.0045,
           "PON1   PON2   PON3   PON4   PON5   PON6   PON7   PON8",
           color=(205, 220, 210))
    m.fiber_cable(-0.192, 0.019, z+0.014, drop=0.07, side=-1)
    for i in range(2):
        m.sfp(0.038 + i*0.027, 0.022, z, filled=(i == 0),
              accent="accent_wahwei", label=f"10G{i+1}")
    m.rj45(0.102, 0.022, z, mat="port_blue", shield=True)
    m.silk(0.102, 0.009, z+0.0032, 0.024, 0.004, "MGMT",
           color=(205, 220, 210))
    m.psu_slot(0.172, 0.022, z, w=0.078, h=0.035, brand="Wahwei")
    m.brand_plate(-0.115, 0.040, z+0.0012, 0.10, 0.011,
                  "Wahwei", "MA5612T", "8-Port GPON OLT 1U")
    return m

def olt_enterprise():
    m = Mesh("olt-enterprise", "Wahwei", "MA5616T", "enterprise")
    w, h, d = 0.44, 0.088, 0.36
    m.box("body_wahwei", (0, h/2, 0), (w, h, d))
    m.beveled_box("body_dark", (0, h/2, d/2-0.004), (w-0.004, h-0.004, 0.010),
                  bevel=0.003)
    m.box("accent_wahwei", (0, h-0.006, d/2+0.0016), (w*0.98, 0.0035, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.02, h*0.72, d*0.76, rows=9)
    m.vents_side(w/2+0.0006, h/2, -0.02, h*0.72, d*0.76, rows=9)
    z = d/2 + 0.001
    for row, yy in enumerate((0.061, 0.030)):
        for i in range(8):
            m.sc_port(-0.192 + i*0.026, yy, z, plugged=(row == 0 and i < 3))
            m.box("led_green", (-0.192 + i*0.026, yy+0.0135, z+0.0012),
                  (0.0028, 0.002, 0.0016))
    m.silk(-0.101, 0.082, z+0.0032, 0.20, 0.0045,
           "PON1   PON2   PON3   PON4   PON5   PON6   PON7   PON8",
           color=(205, 220, 210))
    m.silk(-0.101, 0.0165, z+0.0032, 0.20, 0.0045,
           "PON9  PON10 PON11 PON12 PON13 PON14 PON15 PON16",
           color=(205, 220, 210))
    m.fiber_cable(-0.192, 0.061, z+0.014, drop=0.11, side=-1)
    m.fiber_cable(-0.166, 0.061, z+0.014, drop=0.085, side=1)
    for i in range(4):
        m.sfp(0.042 + (i % 2)*0.027, 0.064 - (i//2)*0.021, z,
              filled=(i < 3), accent="accent_wahwei", label=f"10G{i+1}")
    m.screen(0.055, 0.020, z, 0.062, 0.022,
             ["MA5616T", "ONU 412  LOS 2"], "Wahwei")
    m.psu_slot(0.165, 0.063, z, w=0.088, h=0.037, brand="Wahwei")
    m.psu_slot(0.165, 0.022, z, w=0.088, h=0.037, brand="Wahwei")
    m.brand_plate(0.055, 0.082, z+0.0012, 0.105, 0.015,
                  "Wahwei", "MA5616T", "16-Port XGS-PON 2U")
    return m

def ap_rumahan():
    m = Mesh("ap-rumahan", "TepiLink", "Deko M4", "rumahan")
    m.cylinder("fabric_mesh", (0, 0.078, 0), 0.046, 0.15, seg=28,
               radius_top=0.039)
    m.cylinder("body_tepilink", (0, 0.152, 0), 0.039, 0.006, seg=28)
    m.cylinder("accent_tepilink", (0, 0.156, 0), 0.020, 0.0025, seg=24)
    m.cylinder("body_grey", (0, 0.007, 0), 0.049, 0.014, seg=28)
    m.cylinder("rubber", (0, 0.0015, 0), 0.044, 0.003, seg=28)
    for i in range(3):
        m.cylinder("vent", (0, 0.134 + i*0.007, 0), 0.0405 - i*0.0012,
                   0.0025, seg=28)
    # strip LED vertikal + cincin status
    m.box("led_cyan", (0, 0.058, 0.0452), (0.0032, 0.020, 0.002))
    m.cylinder("led_cyan", (0, 0.096, 0), 0.0435, 0.0022, seg=28)
    m.rj45(-0.017, 0.024, 0.041)
    m.rj45(0.003, 0.024, 0.044)
    m.silk(-0.007, 0.0145, 0.0475, 0.045, 0.004, "WAN   LAN",
           color=(90, 105, 112))
    m.cylinder("port_black", (0.024, 0.024, 0.039), 0.0038, 0.005,
               rot=(math.pi/2, 0, 0), seg=12)
    m.cylinder("port_black", (0.036, 0.024, 0.029), 0.0018, 0.004,
               rot=(math.pi/2, 0, -0.6), seg=10)
    m.brand_plate(0, 0.118, 0.0418, 0.052, 0.020,
                  "TepiLink", "Deko M4", "AX3000 Mesh")
    m.patch_cable(-0.017, 0.024, 0.045, "cable_blue", drop=0.018, side=-1)
    return m

def ap_kantor():
    m = Mesh("ap-kantor", "MakroTrik", "cAP ax", "kantor")
    # AP plafon bulat; alas y=0 adalah sisi mount, muka LED di atas
    m.cylinder("body_makrotrik", (0, 0.004, 0), 0.068, 0.008, seg=28)
    m.cylinder("body_tepilink", (0, 0.024, 0), 0.086, 0.034, seg=32,
               radius_top=0.076)
    m.cylinder("body_white", (0, 0.043, 0), 0.076, 0.005, seg=32,
               radius_top=0.066)
    # cincin LED aksen MakroTrik
    pts = [(0.040*math.cos(2*math.pi*i/36), 0.0462,
            0.040*math.sin(2*math.pi*i/36)) for i in range(36)]
    m.tube("led_amber", pts, 0.0012, seg=5, closed=True, steps=1)
    m.cylinder("accent_makrotrik", (0, 0.0462, 0), 0.015, 0.0025, seg=24)
    m.cylinder("led_green", (0, 0.0482, 0), 0.0065, 0.002, seg=18)
    m.silk(0, 0.0464, 0.056, 0.075, 0.011, "MAKROTRIK cAP ax",
           color=(70, 76, 84), rot=(-math.pi/2, 0, 0))
    for i in range(16):
        a = 2*math.pi*i/16
        m.box("vent", (0.079*math.cos(a), 0.030, 0.079*math.sin(a)),
              (0.010, 0.0022, 0.0025), rot=(0, -a, 0))
    for i in range(4):
        a = math.pi/4 + i*math.pi/2
        m.screw(0.058*math.cos(a), 0.0085, 0.058*math.sin(a), r=0.0024,
                rot=(0, 0, 0))
    m.rj45(0.0, 0.016, 0.081, mat="port_blue")
    m.silk(0.0, 0.0075, 0.0865, 0.03, 0.004, "PoE IN",
           color=(90, 105, 112))
    m.brand_plate(0, 0.0008, 0, 0.070, 0.070,
                  "MakroTrik", "cAP ax", "WiFi 6 Ceiling AP",
                  rot=(math.pi/2, 0, 0))
    m.patch_cable(0.0, 0.016, 0.085, "cable_blue", drop=0.012, side=1)
    return m

def ap_enterprise():
    m = Mesh("ap-enterprise", "Siska", "AirAP 900", "enterprise")
    w, h, d = 0.20, 0.24, 0.058
    m.beveled_box("body_white", (0, h/2+0.02, 0), (w, h, d), bevel=0.012)
    m.box("accent_siska", (0, 0.045, d/2+0.001), (w*0.9, 0.006, 0.0018))
    # sirip heatsink samping
    for sx in (-1, 1):
        for i in range(7):
            m.box("body_grey", (sx*(w/2+0.003), 0.07 + i*0.026, 0),
                  (0.006, 0.012, d*0.8))
    for i in range(6):
        m.box("vent", (0, 0.075 + i*0.028, d/2+0.001), (w*0.78, 0.006, 0.002))
    for sx in (-1, 1):
        for yy in (0.045, 0.235):
            m.screw(sx*(w/2-0.014), yy, d/2+0.0012, r=0.0028)
    m.led_row(-0.072, 0.238, d/2+0.0012, 3, gap=0.009,
              mats=("led_green", "led_cyan", "led_amber"))
    m.silk(-0.063, 0.2305, d/2+0.0016, 0.04, 0.004, "PWR 2.4G 5G",
           color=(90, 105, 112))
    m.brand_plate(0.038, 0.237, d/2+0.0012, 0.096, 0.021,
                  "Siska", "AirAP 900", "Outdoor WiFi 6 AP")
    # cable gland bawah + port PoE
    for gx in (-0.05, -0.018, 0.018):
        m.cylinder("body_dark", (gx, 0.014, 0), 0.009, 0.020, seg=14)
        m.cylinder("rubber", (gx, 0.002, 0), 0.006, 0.008, seg=12)
    m.rj45(-0.045, 0.058, d/2+0.001, mat="port_blue")
    m.rj45(-0.018, 0.058, d/2+0.001)
    m.silk(-0.0315, 0.0475, d/2+0.0028, 0.05, 0.004, "PoE IN   LAN",
           color=(90, 105, 112))
    # bracket + tiang mount di belakang
    m.box("metal_dark", (0, 0.14, -d/2-0.018), (0.07, 0.16, 0.012))
    m.cylinder("metal", (0, 0.12, -d/2-0.045), 0.021, 0.24, seg=18)
    for yy in (0.08, 0.20):
        m.tube("metal_dark",
               [(0.024*math.cos(2*math.pi*i/18), yy,
                 -d/2-0.045 + 0.024*math.sin(2*math.pi*i/18))
                for i in range(18)], 0.0022, seg=4, closed=True, steps=1)
    m.antenna_cyl(-0.072, h+0.02, 0, 0.20, tilt=0.10)
    m.antenna_cyl(0.072, h+0.02, 0, 0.20, tilt=-0.10)
    m.patch_cable(-0.045, 0.058, d/2+0.004, "cable_black", drop=0.05, side=-1)
    return m


# ------------------------------------------------- tambahan merek & tier
# Merek baru plesetan ringan jarak aman: Tendara (budget rumahan),
# DeLinka (SMB), NetRoda (switch SMB), Yunikita (AP unified),
# Aroeba (WLAN enterprise), Zetia & SeratRumah (OLT carrier),
# Junipir (routing carrier). Tier: rumahan, kantor/SMB, enterprise,
# carrier/ISP. Alat kerja: KabelPro, SeratPro, TeknoKit, RackPro.

def _desktop(name, brand, model, kelas, w, h, d, spec, n_rj=4, n_ant=2,
             sfp_n=0, wan=True):
    m = Mesh(name, brand, model, kelas)
    body = BRANDS[brand]["body"]; acc = accent_mat(brand)
    m.beveled_box(body, (0, h/2+0.006, 0), (w, h, d), bevel=0.008)
    m.box(acc, (0, 0.013, d/2+0.0008), (w*0.94, 0.0045, 0.0016))
    m.vents_top(0, h+0.0072, -d*0.18, w*0.62, d*0.42, rows=6, cols=3)
    m.vents_side(-w/2-0.0006, h/2+0.006, 0, h*0.6, d*0.55, rows=5)
    m.vents_side(w/2+0.0006, h/2+0.006, 0, h*0.6, d*0.55, rows=5)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.015), h+0.0072, sz*(d/2-0.015), r=0.0023, rot=(0,0,0))
    z = d/2
    x0 = -w/2 + 0.028
    if wan:
        m.rj45(x0, 0.021, z+0.001, mat="port_blue", shield=True)
        m.silk(x0, 0.0105, z+0.0032, 0.02, 0.004, "WAN", color=(200,208,216))
        x0 += 0.021
    for i in range(n_rj):
        m.rj45(x0 + i*0.019, 0.021, z+0.001, mat="port_yellow" if wan else "port_black", shield=True)
    m.silk(x0 + (n_rj-1)*0.0095, 0.0105, z+0.0032, max(0.05, n_rj*0.018), 0.004,
           "  ".join(f"LAN{i+1}" for i in range(n_rj)), color=(200,208,216))
    for i in range(sfp_n):
        m.sfp(w/2-0.055+i*0.027, 0.021, z+0.001, filled=(i==0), accent=acc, label=f"SFP{i+1}")
    m.led_row(-w/2+0.018, h-0.002, z+0.0012, 5, gap=0.008,
              mats=("led_green","led_green","led_cyan","led_green","led_off"))
    m.brand_plate(w/2-0.052, h-0.003, z+0.0012, 0.088, 0.015, brand, model, spec)
    m.patch_cable(-w/2+0.028, 0.021, z+0.004, "cable_blue", drop=0.045, side=-1)
    m.cylinder("port_black", (w/2-0.016, 0.021, z+0.002), 0.004, 0.005, rot=(math.pi/2,0,0), seg=12)
    for i in range(n_ant):
        ax = -w/2+0.03 + i*(w-0.06)/max(1, n_ant-1) if n_ant > 1 else 0
        tilt = 0.22 if i == 0 else -0.22 if i == n_ant-1 else 0.0
        m.antenna_paddle(ax, h+0.004, -d/2+0.016, 0.145, tilt=tilt, mat=body, accent=acc)
    return m

def _rack(name, brand, model, kelas, h, d, spec, n_rj=16, n_sfp=4, n_sc=0,
          lcd=True, psu=1):
    m = Mesh(name, brand, model, kelas)
    w = 0.44; body = BRANDS[brand]["body"]; acc = accent_mat(brand)
    m.box(body, (0, h/2, 0), (w, h, d))
    m.beveled_box("metal_dark", (0, h/2, d/2-0.003), (w-0.004, h-0.004, 0.008), bevel=0.0025)
    m.box(acc, (0, h-0.0045, d/2+0.0016), (w*0.98, 0.003, 0.0016))
    m.rack_ears(w, h, d/2)
    m.vents_side(-w/2-0.0006, h/2, -0.01, h*0.68, d*0.7, rows=7)
    m.vents_side(w/2+0.0006, h/2, -0.01, h*0.68, d*0.7, rows=7)
    z = d/2 + 0.001
    rows = 2 if h >= 0.07 else 1
    per = math.ceil(n_rj/rows) if n_rj else 0
    for r in range(rows):
        yy = h*0.68 - r*h*0.34 if rows == 2 else h*0.42
        for i in range(per):
            if r*per+i >= n_rj: break
            m.rj45(-0.202 + i*0.0165, yy, z, shield=True, led=((i+r) % 2 == 0))
    if n_rj:
        m.silk(-0.202+per*0.008, h-0.011, z+0.0032, per*0.016, 0.004,
               "GE " + " ".join(str(i+1) for i in range(0, per, 2)), color=(205,214,228))
    for i in range(n_sc):
        xx = -0.202 + (i % 16)*0.0235
        yy = h*0.68 - (i//16)*h*0.36
        m.sc_port(xx, yy, z, plugged=(i % 3 == 0))
        m.box("led_green" if i % 5 else "led_red", (xx, yy+0.010, z+0.0012), (0.0026,0.0018,0.0014))
    if n_sc:
        m.silk(-0.03, 0.010, z+0.0032, 0.30, 0.0045,
               "PON " + " ".join(str(i+1) for i in range(1, min(n_sc,16)+1, 2)), color=(210,225,215))
        m.fiber_cable(-0.202, h*0.68, z+0.014, drop=0.07, side=-1)
    for i in range(n_sfp):
        m.sfp(0.10 + (i % 4)*0.027, h*0.68 - (i//4)*h*0.36, z,
              filled=(i % 3 != 2), accent=acc, label=f"UPLINK{i+1}")
    if lcd:
        m.screen(0.145, h*0.30, z, 0.078, min(0.028, h*0.34),
                 [model, "CPU 31% MEM 48%", "TEMP 42C FAN OK"], brand)
    for i in range(psu):
        m.psu_slot(0.165, h*0.72 - i*h*0.42, z, w=0.082, h=min(0.036, h*0.38), brand=brand)
    m.console_usb(0.055, h*0.28, z)
    m.led_row(-0.206, h-0.012, z+0.0012, 5, gap=0.008,
              mats=("led_green","led_green","led_cyan","led_amber","led_green"))
    m.brand_plate(-0.075, h-0.012, z+0.0012, 0.105, 0.012, brand, model, spec)
    if n_rj:
        m.patch_cable(-0.202, h*0.68 if rows==2 else h*0.42, z+0.004, "cable_blue", drop=0.07, side=-1)
    return m

def router_budget():
    return _desktop("router-budget", "Tendara", "T3R AC1200", "rumahan",
                    0.19, 0.034, 0.13, "AC1200 WiFi 5", n_rj=3, n_ant=3)
def router_smb():
    return _desktop("router-smb", "DeLinka", "DL-R1750", "kantor/SMB",
                    0.26, 0.042, 0.17, "AC1750 Dual-WAN", n_rj=4, n_ant=4, sfp_n=1)
def router_carrier():
    return _rack("router-carrier", "Junipir", "JR-MX900", "carrier/ISP",
                 0.132, 0.42, "Carrier Edge Router", n_rj=16, n_sfp=8, psu=2)
def switch_budget():
    return _desktop("switch-budget", "Tendara", "SG5", "rumahan",
                    0.13, 0.028, 0.085, "5-Port Gigabit", n_rj=5, n_ant=0, wan=False)
def switch_smb():
    m = _rack("switch-smb", "NetRoda", "NR-GS16P", "kantor/SMB",
              0.044, 0.22, "16-Port PoE+ Managed", n_rj=16, n_sfp=2, lcd=False, psu=1)
    m.silk(0.02, 0.008, 0.114, 0.12, 0.0045, "PoE+ 185W  VLAN  QoS", color=(220,210,240))
    return m
def switch_carrier():
    return _rack("switch-carrier", "Junipir", "JR-EX48", "carrier/ISP",
                 0.088, 0.40, "48-Port Aggregation", n_rj=32, n_sfp=8, psu=2)
def olt_smb():
    return _rack("olt-smb", "Zetia", "ZX-OLT8", "kantor/SMB",
                 0.044, 0.26, "8 PON GPON OLT", n_rj=0, n_sfp=2, n_sc=8, lcd=False, psu=1)
def olt_carrier():
    return _rack("olt-carrier", "Zetia", "ZX-OLT32", "carrier/ISP",
                 0.132, 0.44, "32 PON Carrier OLT", n_rj=0, n_sfp=4, n_sc=32, psu=2)
def olt_carrier_serat():
    return _rack("olt-carrier-serat", "SeratRumah", "SR-OLT16", "carrier/ISP",
                 0.088, 0.38, "16 PON GPON/XGS", n_rj=4, n_sfp=4, n_sc=16, psu=2)

def _ap_disc(name, brand, model, kelas, spec, r=0.085, h=0.038):
    m = Mesh(name, brand, model, kelas)
    body = BRANDS[brand]["body"]; acc = accent_mat(brand)
    m.cylinder(body, (0, h/2+0.004, 0), r, h, seg=36, radius_top=r*0.92)
    m.cylinder(acc, (0, h+0.005, 0), r*0.34, 0.003, seg=28)
    m.cylinder("led_cyan", (0, h+0.007, 0), r*0.16, 0.002, seg=20)
    for i in range(24):
        a = 2*math.pi*i/24
        m.box("vent", (r*0.82*math.cos(a), h*0.55, r*0.82*math.sin(a)),
              (0.014, 0.003, 0.002), rot=(0, -a, 0))
    m.rj45(-0.028, 0.016, r*0.86, mat="port_blue", shield=True)
    m.silk(-0.028, 0.006, r*0.86+0.004, 0.035, 0.004, "PoE IN", color=(90,105,120))
    m.cylinder("port_black", (0.028, 0.016, r*0.86), 0.0035, 0.004, rot=(math.pi/2,0,0), seg=10)
    m.silk(0.028, 0.006, r*0.86+0.004, 0.03, 0.004, "RESET", color=(90,105,120))
    m.brand_plate(0, h+0.0085, r*0.48, 0.085, 0.026, brand, model, spec, rot=(-math.pi/2,0,0))
    m.patch_cable(-0.028, 0.016, r*0.86+0.004, "cable_grey", drop=0.035, side=-1)
    return m

def ap_smb():
    return _ap_disc("ap-smb", "Yunikita", "YK-AP Lite", "kantor/SMB", "WiFi 6 PoE AP")
def ap_enterprise_aroeba():
    return _ap_disc("ap-enterprise-aroeba", "Aroeba", "AB-AP635", "enterprise",
                    "WiFi 6E Tri-Band", r=0.105, h=0.048)
def ap_outdoor():
    m = Mesh("ap-outdoor", "Yunikita", "YK-AP Outdoor 5", "carrier/ISP")
    body = BRANDS["Yunikita"]["body"]; acc = accent_mat("Yunikita")
    m.beveled_box(body, (0, 0.16, 0), (0.13, 0.30, 0.055), bevel=0.012)
    m.box(acc, (0, 0.285, 0.029), (0.10, 0.018, 0.002))
    m.vents_front(0, 0.16, 0.029, 0.085, 0.18, cols=6, rows=10)
    m.led_row(-0.035, 0.055, 0.029, 4, gap=0.012, mats=("led_green","led_cyan","led_green","led_off"))
    m.silk(0, 0.042, 0.031, 0.09, 0.005, "PWR  LINK  2.4G  5G", color=(90,105,120))
    m.brand_plate(0, 0.245, 0.0295, 0.095, 0.032, "Yunikita", "YK-AP Outdoor 5", "IP67 Outdoor WiFi 6")
    m.rj45(-0.028, 0.022, 0.020, mat="port_blue", shield=True)
    m.silk(-0.028, 0.008, 0.026, 0.04, 0.004, "PoE IN", color=(90,105,120))
    # bracket tiang + klem
    m.cylinder("metal_dark", (0, 0.16, -0.075), 0.026, 0.34, seg=18)
    for yy in (0.07, 0.25):
        m.box("metal", (0, yy, -0.042), (0.09, 0.018, 0.045))
        m.tube("steel", [(0.045*math.cos(2*math.pi*i/18), yy, -0.075+0.045*math.sin(2*math.pi*i/18)) for i in range(18)], 0.0022, seg=5, closed=True, steps=1)
    m.antenna_cyl(-0.045, 0.31, 0, 0.19, tilt=0.16, mat=body)
    m.antenna_cyl(0.045, 0.31, 0, 0.19, tilt=-0.16, mat=body)
    m.patch_cable(-0.028, 0.022, 0.024, "cable_black", drop=0.06, side=-1)
    return m

# ------------------------------------------------------ alat kerja & pendukung
def _handheld(name, brand, model, kelas, spec, w=0.085, h=0.17, d=0.038, screen_lines=None):
    m = Mesh(name, brand, model, kelas)
    body = BRANDS[brand]["body"]; acc = accent_mat(brand)
    m.beveled_box(body, (0, h/2+0.004, 0), (w, h, d), bevel=0.010)
    m.beveled_box("gloss_black", (0, h*0.72, d/2+0.001), (w*0.78, h*0.34, 0.004), bevel=0.003)
    m.screen(0, h*0.72, d/2+0.003, w*0.66, h*0.27, screen_lines or [model, "READY"], brand)
    for r in range(3):
        for c in range(3):
            m.cylinder("keycap" if (r+c) % 3 else acc,
                       (-w*0.26+c*w*0.26, h*0.42-r*0.024, d/2+0.003), 0.0085, 0.004, rot=(math.pi/2,0,0), seg=14)
    m.brand_plate(0, h*0.13, d/2+0.002, w*0.82, 0.026, brand, model, spec)
    m.box("rubber", (-w/2-0.002, h/2, 0), (0.006, h*0.72, d*0.8))
    m.box("rubber", (w/2+0.002, h/2, 0), (0.006, h*0.72, d*0.8))
    return m

def laptop_config():
    m = Mesh("laptop-config", "TeknoKit", "TK-Book 14", "alat kerja")
    w, d = 0.33, 0.23
    m.beveled_box("body_teknokit", (0, 0.012, 0), (w, 0.018, d), bevel=0.006)
    # keyboard
    for r in range(5):
        for c in range(14):
            m.box("keycap", (-0.14+c*0.0215, 0.023, -0.055+r*0.020), (0.018, 0.003, 0.016))
    m.box("metal_dark", (0, 0.022, 0.075), (0.11, 0.002, 0.065))  # touchpad
    m.silk(-0.11, 0.024, 0.075, 0.07, 0.006, "TEKNOKIT", color=(180,220,235), rot=(-math.pi/2,0,0))
    # layar terbuka miring
    m.beveled_box("body_teknokit", (0, 0.125, -0.125), (w, 0.215, 0.010), bevel=0.005)
    m.box("screen_dark", (0, 0.125, -0.119), (w*0.92, 0.19, 0.002))
    m.screen(0, 0.125, -0.117, w*0.86, 0.17,
             ["TK-Book 14  NOC CONSOLE", "ping 10.10.0.1  1ms", "VLAN 20  TRUNK OK", "OLT PON3  -21.4 dBm"], "TeknoKit")
    m.cylinder("led_cyan", (0.145, 0.228, -0.118), 0.002, 0.002, rot=(math.pi/2,0,0), seg=10)
    # port samping + kabel console
    m.rj45(w/2+0.001, 0.012, -0.05, mat="port_blue")
    m.box("port_black", (-w/2-0.001, 0.012, 0.02), (0.003, 0.006, 0.014))
    m.patch_cable(w/2+0.004, 0.012, -0.05, "cable_blue", drop=0.03, side=1)
    m.brand_plate(0, 0.012, d/2+0.002, 0.11, 0.014, "TeknoKit", "TK-Book 14", "Field Config Laptop")
    return m

def cable_tester():
    m = _handheld("cable-tester", "KabelPro", "KP-CT200", "alat kerja", "LAN Cable Tester",
                  screen_lines=["KP-CT200", "1-8  PASS", "PoE 48V OK"])
    m.rj45(-0.022, 0.176, 0.004, mat="port_black", shield=True)
    m.rj45(0.022, 0.176, 0.004, mat="port_black", shield=True)
    m.silk(0, 0.190, 0.010, 0.07, 0.005, "MAIN    REMOTE", color=(70,60,20))
    # remote unit kecil di samping + kabel patch
    m.beveled_box("body_kabelpro", (0.085, 0.045, 0.01), (0.055, 0.085, 0.030), bevel=0.008)
    m.led_row(0.066, 0.075, 0.027, 4, gap=0.011)
    m.brand_plate(0.085, 0.032, 0.027, 0.046, 0.018, "KabelPro", "KP-CT200", "Remote")
    m.tube("cable_yellow", [(-0.022,0.185,0.012),(-0.07,0.22,0.05),(0.03,0.20,0.07),(0.085,0.095,0.03)], 0.003, seg=8)
    return m

def tang_crimping():
    m = Mesh("tang-crimping", "KabelPro", "KP-CR45", "alat kerja")
    # kepala baja + rahang + die RJ45/RJ11
    m.beveled_box("steel", (0, 0.185, 0), (0.055, 0.075, 0.022), bevel=0.006)
    m.box("port_black", (-0.014, 0.205, 0.013), (0.016, 0.014, 0.003))
    m.box("port_black", (0.014, 0.205, 0.013), (0.012, 0.011, 0.003))
    m.silk(0, 0.185, 0.014, 0.05, 0.005, "8P  6P", color=(60,60,60))
    for i in range(6):
        m.box("metal_dark", (-0.020+i*0.008, 0.165, 0.013), (0.003, 0.012, 0.002))
    m.cylinder("metal_dark", (0, 0.145, 0.013), 0.009, 0.004, rot=(math.pi/2,0,0), seg=16)
    m.screw(0, 0.145, 0.016, r=0.004)
    # gagang kuning menyilang
    for sgn in (-1, 1):
        m.beveled_box("body_kabelpro", (sgn*0.030, 0.070, 0), (0.026, 0.150, 0.020), bevel=0.008, rz=sgn*0.20)
        for i in range(4):
            m.box("rubber", (sgn*(0.038+i*0.004), 0.035+i*0.026, 0.011), (0.020, 0.004, 0.002), rot=(0,0,sgn*0.20))
    m.brand_plate(0, 0.105, 0.014, 0.062, 0.020, "KabelPro", "KP-CR45", "RJ45 Crimp Tool")
    # konektor RJ45 lepas di alas
    m.box("label", (0.075, 0.010, 0.03), (0.014, 0.013, 0.018))
    m.box("gold", (0.075, 0.015, 0.040), (0.010, 0.003, 0.002))
    return m

def obeng_set():
    m = Mesh("obeng-set", "TeknoKit", "TK-OB12", "alat kerja")
    m.beveled_box("body_teknokit", (0, 0.018, 0), (0.24, 0.030, 0.11), bevel=0.008)
    m.box("gloss_black", (0, 0.035, 0), (0.22, 0.004, 0.09))
    for i in range(6):
        x = -0.088 + i*0.035
        m.cylinder("accent_teknokit" if i % 2 else "body_dark", (x, 0.052, -0.018), 0.011, 0.055, rot=(math.pi/2,0,0), seg=14)
        m.cylinder("steel", (x, 0.052, 0.028), 0.0032, 0.045, rot=(math.pi/2,0,0), seg=10)
        m.box("steel", (x, 0.052, 0.053), (0.006, 0.0015, 0.006))
    for i in range(8):
        m.cylinder("steel", (-0.085+i*0.024, 0.040, 0.038), 0.004, 0.012, seg=6)
    m.brand_plate(0, 0.018, 0.057, 0.11, 0.020, "TeknoKit", "TK-OB12", "12-in-1 Screwdriver")
    return m

def optical_power_meter():
    m = _handheld("optical-power-meter", "SeratPro", "SP-OPM60", "alat kerja", "Optical Power Meter",
                  screen_lines=["SP-OPM60  1490nm", "-21.38 dBm", "REF -20.0  PASS"])
    m.cylinder("metal", (0, 0.182, 0), 0.011, 0.018, seg=16)
    m.cylinder("port_green", (0, 0.196, 0), 0.007, 0.012, seg=14)
    m.silk(0, 0.205, 0.008, 0.04, 0.005, "SC/APC", color=(120,40,40))
    m.fiber_cable(0, 0.200, 0.006, drop=0.10, side=1)
    return m

def vfl_laser():
    m = Mesh("vfl-laser", "SeratPro", "SP-VFL30", "alat kerja")
    m.cylinder("body_seratpro", (0, 0.085, 0), 0.021, 0.16, seg=22)
    m.cylinder("metal_dark", (0, 0.172, 0), 0.014, 0.018, seg=18)
    m.cylinder("port_green", (0, 0.186, 0), 0.008, 0.012, seg=14)
    m.cylinder("led_red", (0, 0.196, 0), 0.003, 0.004, seg=10)
    for i in range(5):
        m.tube("rubber", [(0.0215*math.cos(2*math.pi*j/18), 0.035+i*0.018, 0.0215*math.sin(2*math.pi*j/18)) for j in range(18)], 0.0016, seg=5, closed=True, steps=1)
    m.cylinder("accent_seratpro", (0, 0.125, 0.020), 0.007, 0.004, rot=(math.pi/2,0,0), seg=14)
    m.silk(0, 0.112, 0.022, 0.035, 0.005, "ON/OFF", color=(255,220,220))
    m.brand_plate(0, 0.065, 0.022, 0.062, 0.028, "SeratPro", "SP-VFL30", "30mW Visual Fault Locator")
    m.fiber_cable(0, 0.192, 0.004, drop=0.09, side=1)
    return m

def splicer_fiber():
    m = Mesh("splicer-fiber", "SeratPro", "SP-FS60", "alat kerja")
    w, h, d = 0.24, 0.11, 0.20
    m.beveled_box("body_seratpro", (0, h/2+0.006, 0), (w, h, d), bevel=0.012)
    m.beveled_box("gloss_black", (0, h+0.010, -0.01), (w*0.88, 0.012, d*0.82), bevel=0.004)
    # layar miring + pelindung angin terbuka
    m.beveled_box("body_dark", (0, h+0.055, -0.075), (0.15, 0.10, 0.010), bevel=0.004)
    m.screen(0, h+0.055, -0.068, 0.13, 0.082,
             ["SP-FS60  FUSION", "LOSS 0.02 dB", "ARC OK  1490nm"], "SeratPro")
    m.beveled_box("body_grey", (0, h+0.035, 0.035), (0.16, 0.055, 0.075), bevel=0.008)
    m.box("port_black", (0, h+0.040, 0.075), (0.12, 0.030, 0.003))
    for sx in (-1, 1):
        m.box("metal", (sx*0.055, h+0.018, 0.045), (0.035, 0.010, 0.045))
        m.tube("fiber_yellow", [(sx*0.16, h+0.02, 0.045), (sx*0.08, h+0.025, 0.045), (0, h+0.028, 0.045)], 0.0013, seg=7)
        m.cylinder("steel", (sx*0.018, h+0.030, 0.045), 0.002, 0.018, seg=8)
    m.led_row(-0.085, 0.085, d/2+0.002, 4, gap=0.012, mats=("led_green","led_green","led_amber","led_off"))
    for i in range(4):
        m.cylinder("keycap", (0.045+i*0.024, 0.070, d/2+0.003), 0.008, 0.004, rot=(math.pi/2,0,0), seg=14)
    m.brand_plate(-0.045, 0.038, d/2+0.002, 0.105, 0.026, "SeratPro", "SP-FS60", "Core Alignment Splicer")
    m.feet(w, d)
    return m

def multimeter():
    m = _handheld("multimeter", "KabelPro", "KP-MM87", "alat kerja", "True RMS Multimeter",
                  w=0.095, h=0.185, d=0.045,
                  screen_lines=["KP-MM87", "48.12 V DC", "AUTO  HOLD"])
    # dial putar
    m.cylinder("body_dark", (0, 0.082, 0.026), 0.030, 0.010, rot=(math.pi/2,0,0), seg=28)
    m.box("accent_kabelpro", (0, 0.104, 0.032), (0.005, 0.018, 0.003))
    for i, lab in enumerate(("OFF","V","mV","OHM","A","CONT")):
        a = -2.2 + i*0.88
        m.silk(0.042*math.sin(a), 0.082+0.042*math.cos(a), 0.026, 0.022, 0.005, lab, color=(70,60,20))
    for i, mat in enumerate(("port_black","port_black","led_red","port_blue")):
        m.cylinder(mat, (-0.033+i*0.022, 0.014, 0.026), 0.006, 0.006, rot=(math.pi/2,0,0), seg=14)
    m.silk(0, 0.003, 0.026, 0.085, 0.005, "COM   V/OHM   A   mA", color=(70,60,20))
    # probe merah/hitam + kabel
    for sx, mat in ((-1,"cable_black"), (1,"led_red")):
        m.cylinder(mat, (sx*0.085, 0.055, 0.03), 0.007, 0.085, rot=(0,0,sx*0.25), seg=12)
        m.cylinder("steel", (sx*0.096, 0.105, 0.03), 0.0018, 0.035, rot=(0,0,sx*0.25), seg=8)
        m.tube(mat, [(sx*0.02,0.012,0.03),(sx*0.09,0.005,0.06),(sx*0.085,0.018,0.03)], 0.0022, seg=7)
    return m

def rack_42u():
    m = Mesh("rack-42u", "RackPro", "RP-R42U", "pendukung ruangan")
    w, h, d = 0.60, 1.95, 0.80
    for sx in (-1,1):
        for sz in (-1,1):
            m.box("metal_dark", (sx*(w/2-0.025), h/2, sz*(d/2-0.025)), (0.045, h, 0.045))
    m.box("body_rackpro", (0, h-0.02, 0), (w, 0.04, d))
    m.box("body_rackpro", (0, 0.035, 0), (w, 0.07, d))
    for sx in (-1,1):
        m.box("metal_dark", (sx*(w/2-0.008), h/2, 0), (0.016, h*0.92, d*0.92))
        m.vents_side(sx*(w/2+0.001), h/2, 0, h*0.8, d*0.7, rows=18)
    # rel mounting + lubang cage nut
    for sx in (-1,1):
        m.box("metal", (sx*0.235, h/2, d/2-0.055), (0.035, h*0.90, 0.018))
        for i in range(28):
            m.box("port_black", (sx*0.235, 0.14+i*0.062, d/2-0.043), (0.009,0.009,0.003))
    # pintu mesh depan terbuka miring + handle kunci
    m.box("metal_dark", (-0.52, h/2, d/2+0.16), (0.52, h*0.92, 0.018), rot=(0,0.65,0))
    for i in range(16):
        m.box("vent", (-0.52, 0.18+i*0.105, d/2+0.172), (0.44, 0.055, 0.003), rot=(0,0.65,0))
    m.cylinder("steel", (-0.30, 1.02, d/2+0.28), 0.014, 0.10, seg=12)
    # unit terpasang contoh: switch, patch panel, server, UPS
    for i, yy in enumerate((1.72, 1.60, 1.42, 1.20, 0.55)):
        m.box("body_rackpro" if i%2 else "metal_dark", (0, yy, d/2-0.16), (0.44, 0.075 if i==3 else 0.045, 0.30))
        m.led_row(-0.19, yy+0.012, d/2-0.005, 6, gap=0.014)
        for j in range(8):
            m.rj45(-0.16+j*0.038, yy-0.008, d/2-0.008, shield=True, led=(j%2==0))
    m.brand_plate(0, h-0.075, d/2+0.002, 0.20, 0.045, "RackPro", "RP-R42U", "42U Server Rack 600x800")
    for sx in (-1,1):
        for sz in (-1,1):
            m.cylinder("rubber", (sx*(w/2-0.06), 0.025, sz*(d/2-0.06)), 0.035, 0.05, rot=(0,0,math.pi/2), seg=16)
    return m

def server_rackmount():
    m = _rack("server-rackmount", "RackPro", "RP-SV2U", "pendukung ruangan",
              0.088, 0.62, "2U Rack Server", n_rj=4, n_sfp=2, psu=2)
    # bay drive hot-swap di kiri depan
    for r in range(2):
        for c in range(4):
            x = -0.185+c*0.052; y = 0.062-r*0.038
            m.box("metal_dark", (x, y, 0.318), (0.046, 0.032, 0.008))
            m.box("led_green" if (r+c)%3 else "led_amber", (x-0.016, y+0.009, 0.324), (0.003,0.003,0.002))
            m.box("accent_rackpro", (x+0.014, y, 0.324), (0.006, 0.020, 0.002))
    m.silk(-0.11, 0.008, 0.322, 0.20, 0.005, "NVMe BAY 1-8  RAID OK", color=(205,218,240))
    return m

def ups_rackmount():
    m = Mesh("ups-rackmount", "RackPro", "RP-UPS3K", "pendukung ruangan")
    w,h,d = 0.44,0.088,0.48
    m.box("body_rackpro", (0,h/2,0), (w,h,d))
    m.beveled_box("metal_dark", (0,h/2,d/2-0.003), (w-0.004,h-0.004,0.008), bevel=0.0025)
    m.box("accent_rackpro", (0,h-0.005,d/2+0.0016), (w*0.98,0.003,0.0016))
    m.rack_ears(w,h,d/2); z=d/2+0.001
    m.screen(-0.13,0.048,z,0.11,0.042,["RP-UPS3K  ONLINE","LOAD 42%  BATT 98%","RUNTIME 38 MIN"],"RackPro")
    for i in range(4):
        m.cylinder("keycap", (-0.035+i*0.028,0.030,z+0.003),0.008,0.004,rot=(math.pi/2,0,0),seg=14)
    m.led_row(-0.035,0.068,z+0.002,5,gap=0.013,mats=("led_green","led_green","led_cyan","led_green","led_off"))
    m.silk(0.0,0.056,z+0.003,0.09,0.0045,"LINE BATT LOAD FAULT BYPASS",color=(205,218,240))
    for i in range(4):
        x=0.105+i*0.032
        m.box("port_black",(x,0.045,z+0.002),(0.024,0.034,0.005))
        m.box("metal",(x,0.052,z+0.005),(0.014,0.004,0.002))
        m.box("metal",(x-0.005,0.038,z+0.005),(0.003,0.010,0.002))
        m.box("metal",(x+0.005,0.038,z+0.005),(0.003,0.010,0.002))
    m.silk(0.155,0.018,z+0.003,0.12,0.0045,"OUTPUT IEC C13 x4",color=(205,218,240))
    m.brand_plate(-0.13,0.012,z+0.002,0.11,0.014,"RackPro","RP-UPS3K","3kVA Online UPS")
    m.vents_side(-w/2-0.0006,h/2,0,h*0.65,d*0.7,rows=6)
    m.vents_side(w/2+0.0006,h/2,0,h*0.65,d*0.7,rows=6)
    return m

def patch_panel():
    m = Mesh("patch-panel", "RackPro", "RP-PP24", "pendukung ruangan")
    w,h,d = 0.44,0.044,0.055
    m.box("body_rackpro",(0,h/2,0),(w,h,d))
    m.box("accent_rackpro",(0,h-0.004,d/2+0.001),(w*0.98,0.003,0.0016))
    m.rack_ears(w,h,d/2); z=d/2+0.001
    for i in range(24):
        m.rj45(-0.198+i*0.0172,0.020,z,shield=True,led=False)
    m.silk(0,0.037,z+0.003,0.40,0.0045," ".join(str(i+1) for i in range(24)),color=(220,230,245))
    m.silk(0,0.006,z+0.003,0.30,0.0045,"CAT6 PATCH PANEL  T568B",color=(220,230,245))
    m.brand_plate(0.155,0.037,z+0.002,0.085,0.011,"RackPro","RP-PP24","24-Port Cat6")
    for i,mat in enumerate(("cable_blue","cable_yellow","cable_grey","cable_black")):
        m.patch_cable(-0.198+i*0.103,0.020,z+0.004,mat,drop=0.075,side=-1 if i<2 else 1)
    return m

def modul_sfp():
    m = Mesh("modul-sfp", "RackPro", "RP-SFP10G", "pendukung ruangan")
    # dudukan display + 4 modul SFP/SFP+ varian
    m.beveled_box("body_rackpro",(0,0.012,0),(0.24,0.020,0.13),bevel=0.005)
    specs=[("10G SR","accent_rackpro"),("10G LR","led_blue"),("1G SX","led_amber"),("GPON","led_green")]
    for i,(lab,acc) in enumerate(specs):
        x=-0.082+i*0.055
        m.box("metal_dark",(x,0.035,0),(0.038,0.026,0.085))
        m.box(acc,(x,0.050,0.030),(0.030,0.004,0.018))
        m.box("port_black",(x-0.008,0.035,0.045),(0.011,0.011,0.004))
        m.box("port_black",(x+0.008,0.035,0.045),(0.011,0.011,0.004))
        m.tube("steel",[(x-0.014,0.026,0.040),(x-0.014,0.012,0.058),(x,0.008,0.062),(x+0.014,0.012,0.058),(x+0.014,0.026,0.040)],0.0016,seg=6)
        m.silk(x,0.014,0.068,0.045,0.006,lab,color=(220,230,245),rot=(-math.pi/2,0,0))
        m.fiber_cable(x,0.035,0.048,drop=0.035,side=1 if i%2 else -1)
    m.brand_plate(0,0.012,0.067,0.12,0.016,"RackPro","RP-SFP10G","SFP/SFP+ Module Set")
    return m

def kabel_set():
    m = Mesh("kabel-set", "RackPro", "RP-Kabel Kit", "pendukung ruangan")
    # spool kabel LAN biru
    for zz in (-0.055,0.055):
        m.cylinder("body_rackpro",(-0.11,0.11,zz),0.105,0.012,rot=(math.pi/2,0,0),seg=32)
    m.cylinder("metal_dark",(-0.11,0.11,0),0.045,0.10,rot=(math.pi/2,0,0),seg=20)
    for i in range(7):
        r=0.062+i*0.006
        m.tube("cable_blue",[(-0.11+r*math.cos(2*math.pi*j/24),0.11+r*math.sin(2*math.pi*j/24),-0.035+i*0.011) for j in range(24)],0.0032,seg=6,closed=True,steps=1)
    m.silk(-0.11,0.11,0.064,0.13,0.018,"CAT6 305m",color=(220,230,245))
    # spool fiber kuning lebih kecil
    for zz in (-0.035,0.035):
        m.cylinder("body_dark",(0.10,0.075,zz),0.072,0.010,rot=(math.pi/2,0,0),seg=28)
    m.cylinder("metal_dark",(0.10,0.075,0),0.032,0.065,rot=(math.pi/2,0,0),seg=18)
    for i in range(6):
        r=0.042+i*0.0045
        m.tube("fiber_yellow",[(0.10+r*math.cos(2*math.pi*j/22),0.075+r*math.sin(2*math.pi*j/22),-0.024+i*0.009) for j in range(22)],0.0018,seg=6,closed=True,steps=1)
    m.silk(0.10,0.075,0.043,0.09,0.014,"FIBER SM",color=(240,220,160))
    # patch cord melingkar + konektor
    for i,mat in enumerate(("cable_blue","cable_yellow","cable_grey")):
        cx=-0.02+i*0.055; cz=0.14
        m.tube(mat,[(cx+0.035*math.cos(2*math.pi*j/20),0.008+i*0.004,cz+0.035*math.sin(2*math.pi*j/20)) for j in range(20)],0.003,seg=7,closed=True,steps=1)
        m.box("label",(cx+0.038,0.012,cz),(0.014,0.013,0.020))
        m.box("gold",(cx+0.038,0.017,cz+0.011),(0.010,0.003,0.002))
    m.brand_plate(0,0.018,0.205,0.13,0.024,"RackPro","RP-Kabel Kit","LAN + Fiber Cable Set")
    return m


def olt_fokushis():
    return _rack("olt-fokushis", "FokusHis", "FH-OLT4", "kantor/SMB",
                 0.044, 0.24, "4 PON GPON OLT", n_rj=2, n_sfp=2, n_sc=4, lcd=False, psu=1)
def olt_esgeku():
    return _rack("olt-esgeku", "EsGeKu", "HQ-OLT8", "kantor/SMB",
                 0.044, 0.28, "8 PON EPON/GPON OLT", n_rj=2, n_sfp=2, n_sc=8, lcd=False, psu=1)
def olt_visol():
    return _rack("olt-visol", "Visol", "VS-OLT8", "kantor/SMB",
                 0.044, 0.26, "8 PON GPON OLT", n_rj=0, n_sfp=2, n_sc=8, lcd=False, psu=1)
def olt_sidata():
    return _rack("olt-sidata", "SiData", "CD-OLT4", "rumahan",
                 0.044, 0.22, "4 PON Mini OLT", n_rj=2, n_sfp=1, n_sc=4, lcd=False, psu=1)
def olt_nokiya():
    return _rack("olt-nokiya", "Nokiya", "NK-OLT16", "carrier/ISP",
                 0.088, 0.40, "16 PON Broadband OLT", n_rj=4, n_sfp=4, n_sc=16, psu=2)
def olt_bedekom():
    return _rack("olt-bedekom", "BeDeKom", "BD-OLT16", "carrier/ISP",
                 0.088, 0.38, "16 PON ISP OLT", n_rj=4, n_sfp=4, n_sc=16, psu=2)

# --------------------------------- ONT, splitter, ODP, ruangan NOC (29 Des)
# Keputusan: NOC di ruangan saja, pelanggan jarak jauh; router hanya
# core/edge/backbone di ruang NOC, sisi pelanggan memakai ONT remote.
# Splitter membagi satu PON OLT ke banyak ONT (task redaman/kapasitas).
# Referensi dunia nyata PLC: insertion loss nominal game 1:4 = 7,2 dB,
# 1:8 = 10,5 dB, 1:16 = 13,8 dB. Ini nilai tipikal/maksimum datasheet,
# bukan konstanta pasti; rentang antarprodusen/grade/konektor kira-kira
# 1:4 6,8-7,4 dB, 1:8 10,0-10,7 dB, 1:16 13,2-14,0 dB.
SPLITTER_LOSS_DB = {4: 7.2, 8: 10.5, 16: 13.8}

def _ont(name, brand, model, kelas, spec, lan=2, ant=0):
    m = Mesh(name, brand, model, kelas)
    body = BRANDS[brand]["body"]; acc = accent_mat(brand)
    w, h, d = (0.19, 0.036, 0.13) if ant else (0.14, 0.032, 0.105)
    m.beveled_box(body, (0, h/2+0.006, 0), (w, h, d), bevel=0.008)
    m.box(acc, (0, 0.013, d/2+0.0008), (w*0.94, 0.0045, 0.0016))
    m.vents_top(0, h+0.0072, -d*0.15, w*0.6, d*0.45, rows=6, cols=3)
    m.vents_side(-w/2-0.0006, h/2+0.006, 0, h*0.6, d*0.55, rows=5)
    m.vents_side(w/2+0.0006, h/2+0.006, 0, h*0.6, d*0.55, rows=5)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.014), h+0.0072, sz*(d/2-0.014), r=0.0022, rot=(0,0,0))
    z = d/2
    # LED status ONT: PWR PON LOS LAN WLAN (LOS merah = fiber putus/redaman)
    mats = ("led_green","led_green","led_red","led_cyan","led_green") if ant else \
           ("led_green","led_green","led_off","led_cyan","led_off")
    m.led_row(-w/2+0.018, h-0.002, z+0.0012, 5, gap=0.009, mats=mats)
    m.silk(-w/2+0.036, h-0.010, z+0.0032, 0.075, 0.004,
           "PWR PON LOS LAN WLAN", color=(200,208,216))
    m.brand_plate(w/2-0.048, h-0.003, z+0.0012, 0.082, 0.014, brand, model, spec)
    # port fiber SC/APC (PON) di kiri muka + kabel fiber tercolok
    m.sc_port(-w/2+0.024, 0.020, z+0.001, plugged=True)
    m.silk(-w/2+0.024, 0.0095, z+0.0032, 0.032, 0.004, "PON", color=(200,208,216))
    m.fiber_cable(-w/2+0.024, 0.020, z+0.012, drop=0.035, side=-1)
    x0 = -w/2+0.052
    for i in range(lan):
        m.rj45(x0+i*0.019, 0.020, z+0.001, mat="port_yellow", shield=True)
    lan_labels = ["GE", "FE2", "FE3", "FE4"] if lan == 4 else [f"LAN{i+1}" for i in range(lan)]
    m.silk(x0+(lan-1)*0.0095, 0.0095, z+0.0032, max(0.04, lan*0.018), 0.004,
           "  ".join(lan_labels), color=(200,208,216))
    m.patch_cable(x0, 0.020, z+0.004, "cable_grey", drop=0.04, side=1)
    m.cylinder("port_black", (w/2-0.016, 0.020, z+0.002), 0.004, 0.005,
               rot=(math.pi/2,0,0), seg=12)
    m.silk(w/2-0.016, 0.0095, z+0.0032, 0.02, 0.004, "DC", color=(200,208,216))
    m.buttons(w/2-0.055, 0.020, z+0.001, brand=brand)
    for i in range(ant):
        ax = -w/2+0.028 + i*(w-0.056)/max(1, ant-1) if ant > 1 else 0
        tilt = 0.20 if i == 0 else -0.20 if i == ant-1 else 0.0
        m.antenna_paddle(ax, h+0.004, -d/2+0.015, 0.13, tilt=tilt, mat=body, accent=acc)
    return m

def ont_zetia_f663():
    # Satu-satunya ONT aktif: referensi kelas dunia nyata F663
    # (umumnya GPON, 1GE+3FE, WiFi 2,4 GHz, dua antena; varian
    # POTS/USB/konektor berbeda antar revisi), merek plesetan Zetia.
    return _ont("ont-zetia-f663", "Zetia", "ZX-ONT F663",
                "pelanggan jarak jauh",
                "GPON ONT 1GE+3FE WiFi 2.4G", lan=4, ant=2)

def _splitter(name, model, n):
    m = Mesh(name, "SeratPro", model, "distribusi fiber")
    w = {4: 0.22, 8: 0.30, 16: 0.42}[n]; h, d = 0.055, 0.16
    loss = SPLITTER_LOSS_DB[n]
    m.beveled_box("body_seratpro", (0, h/2+0.006, 0), (w, h, d), bevel=0.008)
    m.box("accent_seratpro", (0, h-0.002, d/2+0.0008), (w*0.96, 0.004, 0.0016))
    m.vents_top(0, h+0.0072, -0.02, w*0.7, 0.07, rows=5, cols=4)
    m.feet(w, d)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.screw(sx*(w/2-0.015), h+0.0072, sz*(d/2-0.015), r=0.0023, rot=(0,0,0))
    z = d/2
    m.brand_plate(-w/2+0.075, h-0.004, z+0.0012, 0.13, 0.016,
                  "SeratPro", model,
                  f"PLC Splitter 1:{n} SC/APC IL typ {loss:.1f} dB")
    # input PON tunggal di kiri, output ke ONT pelanggan berjajar
    m.sc_port(-w/2+0.030, 0.026, z+0.001, plugged=True)
    m.silk(-w/2+0.030, 0.012, z+0.0032, 0.035, 0.0045, "IN PON", color=(255,225,225))
    m.fiber_cable(-w/2+0.030, 0.026, z+0.012, drop=0.04, side=-1)
    per = min(8, n); rows = (n + per - 1)//per
    for i in range(n):
        xx = -w/2+0.085 + (i % per)*((w-0.115)/max(1, per-1))
        yy = 0.038 - (i//per)*0.024 if rows == 2 else 0.026
        m.sc_port(xx, yy, z+0.001, plugged=(i % 3 == 0))
    m.silk(0.02, 0.006, z+0.0032, w*0.62, 0.0045,
           "OUT " + " ".join(str(i+1) for i in range(n)), color=(255,225,225))
    m.silk(0.02, h-0.004, z+0.0032, w*0.5, 0.0045,
           f"IL TIPIKAL {loss:.1f} dB", color=(255,225,225))
    return m

def splitter_1x4():
    return _splitter("splitter-1x4", "SP-SPL4", 4)
def splitter_1x8():
    return _splitter("splitter-1x8", "SP-SPL8", 8)
def splitter_1x16():
    return _splitter("splitter-1x16", "SP-SPL16", 16)

def odp():
    m = Mesh("odp", "SeratPro", "SP-ODP16", "distribusi fiber")
    w, h, d = 0.34, 0.42, 0.13
    m.beveled_box("body_seratpro", (0, h/2+0.01, 0), (w, h, d), bevel=0.012)
    # pintu terbuka miring + engsel + kunci
    m.beveled_box("body_dark", (-w/2-0.13, h/2+0.01, d/2+0.09),
                  (0.30, h*0.92, 0.018), bevel=0.008, rz=0.0)
    m.box("accent_seratpro", (-w/2-0.13, h-0.03, d/2+0.101), (0.24, 0.03, 0.003))
    m.brand_plate(-w/2-0.13, h*0.62, d/2+0.101, 0.20, 0.07,
                  "SeratPro", "SP-ODP16", "Optical Distribution Point 16")
    m.cylinder("steel", (-w/2-0.245, h/2, d/2+0.105), 0.012, 0.03,
               rot=(math.pi/2,0,0), seg=14)
    for yy in (0.10, 0.34):
        m.cylinder("metal_dark", (-w/2-0.005, yy, d/2+0.03), 0.010, 0.07, seg=12)
    # tray splitter + adapter SC/APC 16 di dalam
    z = d/2
    m.box("metal_dark", (0, h*0.72, z+0.002), (w*0.86, 0.10, 0.012))
    m.silk(0, h*0.72+0.062, z+0.010, 0.24, 0.008, "SPLITTER TRAY 1:16",
           color=(255,225,225))
    for i in range(16):
        xx = -0.135 + (i % 8)*0.0385; yy = h*0.50 - (i//8)*0.075
        m.sc_port(xx, yy, z+0.002, plugged=(i % 4 == 0))
    m.silk(0, h*0.50+0.035, z+0.006, 0.30, 0.007,
           "OUT ONT 1-16  SC/APC", color=(255,225,225))
    # gulungan slack fiber + cable gland bawah
    for i in range(3):
        m.tube("fiber_yellow",
               [(0.085*math.cos(2*math.pi*j/22), 0.115, z+0.012+i*0.006
                 + 0.0*math.sin(2*math.pi*j/22)) for j in range(22)],
               0.0016, seg=6, closed=True, steps=1)
    for i in range(6):
        x = -0.125+i*0.05
        m.cylinder("rubber", (x, 0.012, 0), 0.011, 0.028, seg=14)
        m.tube("cable_black", [(x, 0.0, 0), (x+0.01, -0.001, 0.05),
                               (x+0.03, 0.004, 0.10)], 0.0035, seg=8)
    m.led_row(-0.12, h-0.025, z+0.004, 4, gap=0.016,
              mats=("led_green","led_green","led_amber","led_off"))
    m.silk(-0.095, h-0.045, z+0.006, 0.11, 0.007, "PON OK  LOS  SPARE",
           color=(255,225,225))
    return m

def panel_distribusi_fiber():
    m = Mesh("panel-distribusi-fiber", "RackPro", "RP-ODF24", "distribusi fiber")
    w, h, d = 0.44, 0.088, 0.28
    m.box("body_rackpro", (0, h/2, 0), (w, h, d))
    m.beveled_box("metal_dark", (0, h/2, d/2-0.003), (w-0.004, h-0.004, 0.008), bevel=0.0025)
    m.box("accent_rackpro", (0, h-0.0045, d/2+0.0016), (w*0.98, 0.003, 0.0016))
    m.rack_ears(w, h, d/2); z = d/2+0.001
    for i in range(24):
        xx = -0.198 + (i % 12)*0.030; yy = h*0.68 - (i//12)*h*0.36
        m.sc_port(xx, yy, z, plugged=(i % 3 == 0))
    m.silk(-0.03, h-0.011, z+0.0032, 0.36, 0.0045,
           "ODF " + " ".join(str(i+1) for i in range(1, 25, 2)),
           color=(220,230,245))
    m.silk(-0.03, 0.009, z+0.0032, 0.32, 0.0045,
           "SPLICE TRAY  SC/APC  PON DISTRIBUTION", color=(220,230,245))
    m.brand_plate(0.155, h-0.012, z+0.0012, 0.09, 0.012,
                  "RackPro", "RP-ODF24", "24-Port Fiber Panel")
    m.fiber_cable(-0.198, h*0.68, z+0.014, drop=0.06, side=-1)
    m.fiber_cable(-0.198+5*0.030, h*0.32, z+0.014, drop=0.05, side=1)
    m.vents_side(-w/2-0.0006, h/2, 0, h*0.65, d*0.7, rows=6)
    m.vents_side(w/2+0.0006, h/2, 0, h*0.65, d*0.7, rows=6)
    return m

def meja_noc():
    m = Mesh("meja-noc", "RackPro", "RP-Desk NOC", "pendukung ruangan")
    w, d, top = 1.80, 0.80, 0.74
    m.beveled_box("body_dark", (0, top, 0), (w, 0.04, d), bevel=0.01)
    m.box("accent_rackpro", (0, top-0.025, d/2-0.005), (w*0.97, 0.012, 0.01))
    for sx in (-1, 1):
        m.box("metal_dark", (sx*(w/2-0.06), top/2-0.02, 0), (0.06, top-0.04, d*0.82))
        m.box("rubber", (sx*(w/2-0.06), 0.015, 0), (0.10, 0.03, d*0.86))
    m.box("metal_dark", (0, top-0.16, -d/2+0.06), (w*0.86, 0.22, 0.025))  # modesty
    # cable tray + grommet + strip LED bawah meja
    m.box("metal", (0, top-0.09, -d/2+0.16), (w*0.8, 0.05, 0.14))
    for i in range(10):
        m.box("vent", (-w*0.36+i*w*0.08, top-0.062, -d/2+0.16), (0.05, 0.004, 0.10))
    for sx in (-1, 1):
        m.cylinder("port_black", (sx*0.62, top+0.021, -0.24), 0.035, 0.004, seg=20)
        m.cylinder("rubber", (sx*0.62, top+0.023, -0.24), 0.026, 0.003, seg=20)
    m.box("led_cyan", (0, top-0.045, d/2-0.02), (w*0.9, 0.006, 0.006))
    # dudukan monitor ganda di atas meja (layar terpisah: layar-dashboard)
    for sx in (-1, 1):
        m.cylinder("metal_dark", (sx*0.45, top+0.16, -0.26), 0.022, 0.28, seg=14)
        m.box("metal_dark", (sx*0.45, top+0.025, -0.26), (0.24, 0.015, 0.18))
        m.box("metal", (sx*0.45, top+0.29, -0.26), (0.16, 0.03, 0.03))
    m.brand_plate(0, top-0.09, d/2+0.002, 0.30, 0.055,
                  "RackPro", "RP-Desk NOC", "NOC Operator Desk 1800")
    m.silk(0, top+0.021, 0.24, 0.5, 0.03, "ZONA A - MEJA NOC",
           color=(160,180,200), rot=(-math.pi/2,0,0))
    return m

def kursi_noc():
    m = Mesh("kursi-noc", "TeknoKit", "TK-Chair Pro", "pendukung ruangan")
    m.beveled_box("fabric_mesh", (0, 0.50, 0.02), (0.52, 0.09, 0.50), bevel=0.035)
    m.beveled_box("fabric_mesh", (0, 0.88, -0.24), (0.50, 0.68, 0.09),
                  bevel=0.04, rz=0.0)
    m.box("body_dark", (0, 1.16, -0.27), (0.30, 0.12, 0.07))  # headrest
    m.box("accent_teknokit", (0, 0.88, -0.19), (0.06, 0.55, 0.012))
    for sx in (-1, 1):  # armrest
        m.box("metal_dark", (sx*0.30, 0.62, -0.02), (0.035, 0.20, 0.035))
        m.beveled_box("rubber", (sx*0.30, 0.74, 0.03), (0.08, 0.035, 0.30), bevel=0.012)
    m.cylinder("steel", (0, 0.32, 0), 0.028, 0.30, seg=16)  # gas lift
    m.cylinder("metal_dark", (0, 0.16, 0), 0.045, 0.06, seg=16)
    for i in range(5):  # kaki bintang + caster
        a = 2*math.pi*i/5 + 0.4
        ex, ez = 0.34*math.cos(a), 0.34*math.sin(a)
        m.box("metal_dark", (ex/2, 0.09, ez/2), (0.36, 0.035, 0.055), rot=(0,-a,0))
        m.sphere("rubber", (ex, 0.045, ez), 0.042, seg=14, rings=8)
        m.cylinder("steel", (ex, 0.085, ez), 0.012, 0.05, seg=10)
    m.brand_plate(0, 0.50, 0.285, 0.20, 0.05, "TeknoKit", "TK-Chair Pro",
                  "24/7 NOC Chair")
    return m

def layar_dashboard():
    m = Mesh("layar-dashboard", "TeknoKit", "TK-Wall 55", "pendukung ruangan")
    w, h = 1.55, 0.90
    # kaki stand + tiang
    for sx in (-1, 1):
        m.box("metal_dark", (sx*0.55, 0.03, 0), (0.42, 0.05, 0.34))
        m.cylinder("metal_dark", (sx*0.55, 0.42, -0.06), 0.028, 0.78, seg=14)
    m.box("metal", (0, 0.78, -0.06), (1.25, 0.05, 0.05))
    cy = 0.82 + h/2
    m.beveled_box("gloss_black", (0, cy, 0), (w+0.05, h+0.05, 0.055), bevel=0.015)
    m.screen(0, cy, 0.030, w, h,
             ["NOC DASHBOARD  SHIFT MALAM", "TOWER 12 OK  LINK 1 DOWN",
              "OLT PON3 LOS  -28.1 dBm", "TRAFIK 8.4 Gbps  SLA 99.2%",
              "ALERT: SPLITTER 1:16 REDAMAN"], "TeknoKit")
    m.led_row(-w/2+0.05, cy-h/2-0.012, 0.032, 4, gap=0.02,
              mats=("led_green","led_amber","led_red","led_cyan"))
    m.silk(-w/2+0.17, cy-h/2-0.012, 0.034, 0.30, 0.012,
           "OK  WARN  LOS  INFO", color=(190,210,225))
    m.brand_plate(w/2-0.16, cy-h/2-0.012, 0.032, 0.26, 0.035,
                  "TeknoKit", "TK-Wall 55", "55in Monitoring Wall")
    m.vents_front(0, cy+h/2+0.012, 0.0, w*0.8, 0.02, cols=24, rows=1)
    return m

def pdu_rack():
    m = Mesh("pdu-rack", "RackPro", "RP-PDU8", "pendukung ruangan")
    w, h, d = 0.11, 0.72, 0.07
    m.beveled_box("body_rackpro", (0, h/2+0.02, 0), (w, h, d), bevel=0.01)
    m.box("accent_rackpro", (0, h-0.01, d/2+0.001), (w*0.9, 0.008, 0.002))
    z = d/2
    m.screen(0, h-0.055, z+0.002, 0.075, 0.045,
             ["RP-PDU8", "221V  6.4A"], "RackPro")
    m.cylinder("led_red", (0.032, h-0.115, z+0.004), 0.009, 0.006,
               rot=(math.pi/2,0,0), seg=14)
    m.silk(0.032, h-0.135, z+0.004, 0.04, 0.007, "BREAKER", color=(220,230,245))
    for i in range(8):
        y = h-0.19 - i*0.062
        m.box("port_black", (0, y, z+0.002), (0.055, 0.042, 0.006))
        m.box("metal", (0, y+0.008, z+0.006), (0.028, 0.005, 0.002))
        for dx in (-0.010, 0.010):
            m.box("metal", (dx, y-0.008, z+0.006), (0.005, 0.014, 0.002))
        m.silk(0, y-0.027, z+0.004, 0.05, 0.007, f"OUT {i+1} IEC",
               color=(220,230,245))
        m.box("led_green" if i < 6 else "led_off", (0.042, y+0.014, z+0.004),
              (0.006, 0.006, 0.003))
    m.brand_plate(0, 0.045, z+0.002, 0.09, 0.03, "RackPro", "RP-PDU8",
                  "8-Outlet Rack PDU")
    m.tube("cable_black", [(0, 0.03, -0.02), (0.06, 0.01, -0.08),
                           (0.14, 0.008, -0.04)], 0.006, seg=10)
    for yy in (0.12, h-0.04):
        m.box("metal_dark", (-w/2-0.02, yy, 0), (0.04, 0.06, 0.03))
        m.screw(-w/2-0.02, yy, 0.017, r=0.005)
    return m

def genset():
    m = Mesh("genset", "RackPro", "RP-GEN20", "pendukung ruangan")
    w, h, d = 1.15, 0.85, 0.62
    m.box("metal_dark", (0, 0.05, 0), (w+0.08, 0.10, d+0.08))  # skid
    m.beveled_box("body_rackpro", (0, h/2+0.10, 0), (w, h, d), bevel=0.03)
    m.box("accent_rackpro", (0, h+0.06, d/2+0.002), (w*0.96, 0.035, 0.004))
    z = d/2
    # pintu panel + seam + handle + engsel
    for sx in (-1, 1):
        m.box("vent", (sx*w/4, h/2+0.10, z+0.002), (0.004, h*0.86, 0.003))
        m.cylinder("steel", (sx*0.07, h/2+0.10, z+0.012), 0.011, 0.14, seg=12)
        for yy in (0.28, 0.78):
            m.box("metal_dark", (sx*(w/2-0.03), yy, z+0.004), (0.035, 0.07, 0.008))
    m.vents_front(-w/4, h*0.62, z+0.004, 0.42, 0.42, cols=8, rows=8)
    m.fan_grill(w/4, h*0.62, z+0.004, r=0.15)
    # panel kontrol
    m.box("gloss_black", (w/4, h*0.30, z+0.004), (0.34, 0.20, 0.012))
    m.screen(w/4-0.06, h*0.32, z+0.012, 0.17, 0.10,
             ["RP-GEN20 AUTO", "221V 50Hz", "FUEL 78%"], "RackPro")
    m.cylinder("led_red", (w/4+0.115, h*0.35, z+0.014), 0.020, 0.014,
               rot=(math.pi/2,0,0), seg=16)
    m.silk(w/4+0.115, h*0.35-0.035, z+0.014, 0.07, 0.010, "E-STOP",
           color=(255,220,220))
    m.led_row(w/4+0.07, h*0.24, z+0.014, 4, gap=0.028,
              mats=("led_green","led_green","led_amber","led_off"))
    # knalpot + tutup bahan bakar + label peringatan
    m.cylinder("metal_dark", (-w/2+0.14, h+0.22, -0.12), 0.035, 0.28, seg=16)
    m.cylinder("steel", (-w/2+0.14, h+0.37, -0.12), 0.045, 0.03, seg=16)
    m.cylinder("accent_rackpro", (w/2-0.14, h+0.115, 0.12), 0.045, 0.03, seg=18)
    m.silk(w/2-0.14, h+0.115, 0.175, 0.09, 0.014, "DIESEL", color=(220,230,245))
    m.brand_plate(-w/4, h*0.24, z+0.004, 0.36, 0.11, "RackPro", "RP-GEN20",
                  "20kVA Diesel Genset")
    m.silk(0, 0.16, z+0.004, 0.7, 0.018, "PERINGATAN: GAS BUANG - AREA VENTILASI",
           color=(255,220,160))
    return m

def ups_tower():
    m = Mesh("ups-tower", "RackPro", "RP-UPS6K", "pendukung ruangan")
    w, h, d = 0.30, 0.72, 0.48
    m.beveled_box("body_rackpro", (0, h/2+0.04, 0), (w, h, d), bevel=0.02)
    m.box("accent_rackpro", (0, h-0.01, d/2+0.002), (w*0.92, 0.012, 0.003))
    z = d/2
    m.screen(0, h-0.10, z+0.004, 0.18, 0.11,
             ["RP-UPS6K ONLINE", "LOAD 55% BATT 96%", "RUNTIME 52 MIN"], "RackPro")
    m.led_row(-0.07, h-0.19, z+0.004, 5, gap=0.03,
              mats=("led_green","led_green","led_cyan","led_green","led_off"))
    m.silk(-0.01, h-0.225, z+0.004, 0.24, 0.012,
           "LINE BATT LOAD FAULT BYPASS", color=(220,230,245))
    m.vents_front(0, h*0.48, z+0.004, 0.22, 0.30, cols=7, rows=9)
    for i in range(4):
        x = -0.09 + (i % 2)*0.18; y = 0.20 - (i//2)*0.09
        m.box("port_black", (x, y, z+0.003), (0.07, 0.055, 0.008))
        m.box("metal", (x, y+0.010, z+0.008), (0.036, 0.006, 0.002))
        for dx in (-0.013, 0.013):
            m.box("metal", (x+dx, y-0.010, z+0.008), (0.006, 0.018, 0.002))
    m.silk(0, 0.075, z+0.004, 0.24, 0.012, "OUTPUT IEC x4  6kVA",
           color=(220,230,245))
    m.brand_plate(0, h*0.30, z+0.004, 0.20, 0.055, "RackPro", "RP-UPS6K",
                  "6kVA Tower UPS")
    m.vents_side(-w/2-0.001, h/2+0.04, 0, h*0.7, d*0.7, rows=12)
    m.vents_side(w/2+0.001, h/2+0.04, 0, h*0.7, d*0.7, rows=12)
    for sx in (-1, 1):
        for sz in (-1, 1):
            m.sphere("rubber", (sx*(w/2-0.05), 0.035, sz*(d/2-0.06)), 0.035,
                     seg=14, rings=8)
    return m

def _plug_rj45(m, x, y, z, mat):
    m.box("label", (x, y, z), (0.013, 0.012, 0.022))
    for i in range(8):
        m.quad("gold", (x-0.0042+i*0.0012, y+0.0065, z+0.006),
               0.00065, 0.006, rot=(-math.pi/2,0,0))
    m.box("port_grey", (x, y+0.008, z-0.002), (0.0045, 0.0016, 0.020),
          rot=(-0.18,0,0))
    for i in range(4):
        m.cylinder(mat, (x, y, z-0.014-i*0.005), 0.0052-i*0.0005, 0.004,
                   rot=(math.pi/2,0,0), seg=12)

def kabel_patch_terpisah():
    m = Mesh("kabel-patch-terpisah", "RackPro", "RP-Patch 2m",
             "kabel interaktif")
    # gulungan kabel patch biru, dua ujung plug bebas untuk cabut-pasang
    for k in range(3):
        r = 0.11 - k*0.018
        m.tube("cable_blue",
               [(r*math.cos(2*math.pi*j/28), 0.012+k*0.009,
                 r*math.sin(2*math.pi*j/28)) for j in range(28)],
               0.0034, seg=9, closed=True, steps=1)
    m.tube("cable_blue", [(0.11, 0.014, 0), (0.17, 0.012, 0.05),
                          (0.20, 0.014, 0.12)], 0.0034, seg=9)
    m.tube("cable_blue", [(-0.11, 0.014, 0), (-0.17, 0.012, -0.05),
                          (-0.20, 0.014, -0.12)], 0.0034, seg=9)
    _plug_rj45(m, 0.20, 0.016, 0.145, "cable_blue")
    _plug_rj45(m, -0.20, 0.016, -0.145, "cable_blue")
    m.box("accent_rackpro", (0, 0.045, 0), (0.05, 0.012, 0.03))
    m.silk(0, 0.052, 0, 0.09, 0.014, "CAT6 2m", color=(220,230,245),
           rot=(-math.pi/2,0,0))
    m.brand_plate(0, 0.014, 0.16, 0.14, 0.035, "RackPro", "RP-Patch 2m",
                  "Interactive Patch Cord")
    return m

def kabel_fiber_terpisah():
    m = Mesh("kabel-fiber-terpisah", "SeratPro", "SP-Fiber 3m",
             "kabel interaktif")
    for k in range(3):
        r = 0.10 - k*0.016
        m.tube("fiber_yellow",
               [(r*math.cos(2*math.pi*j/28), 0.010+k*0.007,
                 r*math.sin(2*math.pi*j/28)) for j in range(28)],
               0.0018, seg=8, closed=True, steps=1)
    for sx, sz in ((1, 1), (-1, -1)):
        m.tube("fiber_yellow",
               [(sx*0.10, 0.012, 0), (sx*0.16, 0.011, sz*0.05),
                (sx*0.19, 0.013, sz*0.11)], 0.0018, seg=8)
        x, z = sx*0.19, sz*0.135
        m.box("port_green", (x, 0.016, z), (0.011, 0.011, 0.026))
        m.box("port_green", (x, 0.023, z), (0.0045, 0.002, 0.018), rot=(-0.3,0,0))
        m.cylinder("label", (x, 0.016, z+sz*0.016), 0.0022, 0.006,
                   rot=(math.pi/2,0,0), seg=12)
        for i in range(3):
            m.cylinder("fiber_yellow", (x, 0.016, z-sz*(0.016+i*0.004)),
                       0.0034-i*0.0005, 0.003, rot=(math.pi/2,0,0), seg=12)
        m.silk(x, 0.030, z, 0.05, 0.009, "SC/APC", color=(255,225,225),
               rot=(-math.pi/2,0,0))
    m.box("accent_seratpro", (0, 0.038, 0), (0.045, 0.010, 0.026))
    m.silk(0, 0.044, 0, 0.085, 0.013, "SM 3m", color=(255,225,225),
           rot=(-math.pi/2,0,0))
    m.brand_plate(0, 0.014, 0.155, 0.14, 0.035, "SeratPro", "SP-Fiber 3m",
                  "Interactive Fiber Patch")
    return m

BUILDERS_ONT_RUANGAN = [ont_zetia_f663, splitter_1x4, splitter_1x8,
                        splitter_1x16, odp,
                        panel_distribusi_fiber, meja_noc, kursi_noc,
                        layar_dashboard, pdu_rack, genset, ups_tower,
                        kabel_patch_terpisah, kabel_fiber_terpisah]


BUILDERS_TAMBAHAN = [router_budget, router_smb, router_carrier,
                     switch_budget, switch_smb, switch_carrier,
                     olt_smb, olt_carrier, olt_carrier_serat,
                     ap_smb, ap_enterprise_aroeba, ap_outdoor,
                     olt_fokushis, olt_esgeku, olt_visol, olt_sidata,
                     olt_nokiya, olt_bedekom,
                     laptop_config, cable_tester, tang_crimping, obeng_set,
                     optical_power_meter, vfl_laser, splicer_fiber, multimeter,
                     rack_42u, server_rackmount, ups_rackmount, patch_panel,
                     modul_sfp, kabel_set]


BUILDERS = [router_rumahan, router_kantor, router_enterprise,
            switch_rumahan, switch_kantor, switch_enterprise,
            olt_kecil, olt_kantor, olt_enterprise,
            ap_rumahan, ap_kantor, ap_enterprise]
BUILDERS = BUILDERS + BUILDERS_TAMBAHAN + BUILDERS_ONT_RUANGAN

# -------------------------------------------------------- tekstur prosedural
def _font(size, bold=False, mono=False):
    from PIL import ImageFont
    name = ("DejaVuSansMono-Bold.ttf" if mono and bold else
            "DejaVuSansMono.ttf" if mono else
            "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf")
    for base in ("/usr/share/fonts/truetype/dejavu/", ""):
        try:
            return ImageFont.truetype(base + name, size)
        except Exception:
            continue
    return ImageFont.load_default()

def _noise_tex(size, base, amp, seed, streak=False, stripes=False):
    """Base color multi-skala: blotch halus + grain mikro + streak/gores."""
    from PIL import Image
    rng = random.Random(seed)
    # lapisan kasar (value noise) untuk variasi warna tidak rata
    cell = 32
    grid = [[rng.uniform(-1, 1) for _ in range(cell+1)]
            for _ in range(cell+1)]
    img = Image.new("RGB", (size, size), base)
    px = img.load()
    for y in range(size):
        gy = y/size*cell; iy = int(gy); fy = gy-iy
        row_off = rng.randint(-amp, amp) if streak else 0
        for x in range(size):
            gx = x/size*cell; ix = int(gx); fx = gx-ix
            coarse = (grid[iy][ix]*(1-fx)*(1-fy) + grid[iy][ix+1]*fx*(1-fy) +
                      grid[iy+1][ix]*(1-fx)*fy + grid[iy+1][ix+1]*fx*fy)
            n = coarse*amp*1.6 + rng.randint(-amp, amp) + row_off
            if streak and rng.random() < 0.0015:
                n += rng.choice((-26, 30))  # goresan brushed metal
            if stripes:
                n += 110 if (x % 9) < 2 else -16
                if (y % 7) < 1:
                    n -= 12  # anyaman fabric / sisir pin
            px[x, y] = tuple(max(0, min(255, int(base[i] + n)))
                             for i in range(3))
    return img

def _normal_from_noise(size, seed, strength=1.6):
    """Normal map dari height multi-skala (grain plastik/metal halus)."""
    from PIL import Image
    rng = random.Random(seed)
    cell = 48
    grid = [[rng.random() for _ in range(cell+1)] for _ in range(cell+1)]
    h = []
    for y in range(size):
        gy = y/size*cell; iy = int(gy); fy = gy-iy
        row = []
        for x in range(size):
            gx = x/size*cell; ix = int(gx); fx = gx-ix
            coarse = (grid[iy][ix]*(1-fx)*(1-fy) + grid[iy][ix+1]*fx*(1-fy) +
                      grid[iy+1][ix]*(1-fx)*fy + grid[iy+1][ix+1]*fx*fy)
            row.append(coarse*0.65 + rng.random()*0.35)
        h.append(row)
    img = Image.new("RGB", (size, size))
    px = img.load()
    for y in range(size):
        for x in range(size):
            dx = (h[y][(x+1) % size] - h[y][(x-1) % size]) * strength
            dy = (h[(y+1) % size][x] - h[(y-1) % size][x]) * strength
            inv = 1.0 / math.sqrt(dx*dx + dy*dy + 1.0)
            px[x, y] = (int((-dx*inv*0.5+0.5)*255),
                        int((dy*inv*0.5+0.5)*255),
                        int((inv*0.5+0.5)*255))
    return img

def _rough_metal_tex(size, rough, metal, seed):
    """Roughness bervariasi (sidik jari/gores) + metalness konstan."""
    from PIL import Image
    rng = random.Random(seed)
    cell = 24
    grid = [[rng.uniform(-1, 1) for _ in range(cell+1)]
            for _ in range(cell+1)]
    img = Image.new("RGB", (size, size))
    px = img.load()
    for y in range(size):
        gy = y/size*cell; iy = int(gy); fy = gy-iy
        for x in range(size):
            gx = x/size*cell; ix = int(gx); fx = gx-ix
            coarse = (grid[iy][ix]*(1-fx)*(1-fy) + grid[iy][ix+1]*fx*(1-fy) +
                      grid[iy+1][ix]*(1-fx)*fy + grid[iy+1][ix+1]*fx*fy)
            r = rough*255 + coarse*26 + rng.randint(-12, 12)
            px[x, y] = (0, max(0, min(255, int(r))), int(metal*255))
    return img

TEX_KINDS = {
    # kind: (base RGB, amp noise, streak, stripes, rough, metal)
    "plastic_dark":  ((62, 66, 73), 7, False, False, 0.52, 0.05),
    "plastic_white": ((238, 240, 242), 5, False, False, 0.42, 0.0),
    "metal_brushed": ((158, 165, 173), 6, True, False, 0.34, 0.88),
    "metal_dark":    ((82, 88, 97), 6, True, False, 0.42, 0.80),
    "rubber":        ((36, 36, 40), 8, False, False, 0.92, 0.0),
    "fabric":        ((232, 234, 236), 6, False, True, 0.85, 0.0),
    "gold_pins":     ((96, 74, 28), 4, False, True, 0.30, 0.90),
}

def _draw_label(spec):
    from PIL import Image, ImageDraw
    brand, model, desc = spec["brand"], spec["model"], spec["spec"]
    info = BRANDS[brand]
    W, H = 1280, 512
    img = Image.new("RGB", (W, H), info["label_bg"])
    dr = ImageDraw.Draw(img)
    accent = tuple(int(c*255) for c in info["accent"])
    dr.rectangle([0, 0, 52, H], fill=accent)
    dr.rectangle([0, H-68, W, H], fill=accent)
    fg = info["label_fg"]
    bsize = 128
    while bsize > 60 and dr.textlength(brand.upper(),
                                       font=_font(bsize, bold=True)) > 744:
        bsize -= 8
    dr.text((96, 44), brand.upper(), font=_font(bsize, bold=True), fill=fg)
    msize = 104
    while msize > 56 and dr.textlength(model,
                                       font=_font(msize, bold=True)) > 800:
        msize -= 8
    dr.text((100, 196), model, font=_font(msize, bold=True), fill=accent)
    dr.text((100, 322), desc, font=_font(62), fill=fg)
    # baris data teknis fiktif ala label perangkat asli
    rng = random.Random(hash(model) & 0xffff)
    mac = ":".join(f"{rng.randint(0,255):02X}" for _ in range(6))
    dr.text((100, 392), f"MAC {mac}   PWR 12V=1.5A   MADE FOR IT SIMS",
            font=_font(30, mono=True), fill=fg)
    dr.text((96, H-58), info["tagline"], font=_font(42, bold=True),
            fill=(255, 255, 255))
    # barcode + QR fiktif + kotak regulasi
    bx = W - 352
    while bx < W - 48:
        bw = rng.choice((4, 6, 10, 14))
        if rng.random() > 0.35:
            dr.rectangle([bx, 72, min(bx+bw, W-40), 218], fill=fg)
        bx += bw + 6
    dr.text((W-352, 232), "SN " + model.replace(" ", "")[:10] + "-2601",
            font=_font(30, mono=True), fill=fg)
    qx, qy, qs = W-352, 282, 9
    for j in range(13):
        for i in range(13):
            corner = (i < 4 and j < 4) or (i > 8 and j < 4) or (i < 4 and j > 8)
            if corner and (i in (0, 3) or j in (0, 3) or (1 <= i <= 2 and 1 <= j <= 2)
                           or (i > 8 and (i in (9, 12) or j in (0, 3)))
                           or (j > 8 and (j in (9, 12) or i in (0, 3)))):
                dr.rectangle([qx+i*qs, qy+j*qs, qx+(i+1)*qs-1, qy+(j+1)*qs-1],
                             fill=fg)
            elif rng.random() > 0.52:
                dr.rectangle([qx+i*qs, qy+j*qs, qx+(i+1)*qs-1, qy+(j+1)*qs-1],
                             fill=fg)
    for i, t in enumerate(("CE", "RoHS", "IP40")):
        x0 = W-200 + i*58
        if x0+52 < W-16:
            dr.rectangle([x0, 330, x0+52, 386], outline=fg, width=4)
            dr.text((x0+4, 344), t, font=_font(20, bold=True), fill=fg)
    return img

def _draw_silk(spec):
    from PIL import Image, ImageDraw
    text, color = spec["text"], spec["color"]
    W, H = 2048, 160
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    dr = ImageDraw.Draw(img)
    size = 104
    while size > 36:
        f = _font(size, bold=True)
        if dr.textlength(text, font=f) <= W - 48:
            break
        size -= 8
    tw = dr.textlength(text, font=f)
    x = 24 if spec.get("align") == "left" else (W - tw) / 2
    # bayangan tipis supaya silkscreen terbaca di casing terang/gelap
    dr.text((x+2, (H-size)/2 - 6), text, font=f, fill=(0, 0, 0, 90))
    dr.text((x, (H-size)/2 - 8), text, font=f, fill=color + (255,))
    return img

def _draw_screen(spec):
    from PIL import Image, ImageDraw
    W, H = 1024, 512
    img = Image.new("RGB", (W, H), (6, 18, 26))
    dr = ImageDraw.Draw(img)
    accent = tuple(int(c*255) for c in BRANDS[spec["brand"]]["accent"])
    dr.rectangle([0, 0, W, 84], fill=accent)
    dr.text((34, 16), spec["brand"].upper(), font=_font(56, bold=True),
            fill=(255, 255, 255))
    dr.ellipse([W-70, 22, W-30, 62], fill=(90, 240, 150))
    for i, line in enumerate(spec["lines"]):
        dr.text((42, 122 + i*86), line, font=_font(62, bold=True, mono=True),
                fill=(140, 230, 200))
    # grafik trafik + grid di bawah
    gy = H-108
    for gx in range(42, W-42, 62):
        dr.line([gx, gy, gx, H-24], fill=(24, 54, 66), width=2)
    dr.line([42, gy, W-42, gy], fill=(24, 54, 66), width=2)
    rng = random.Random(hash(tuple(spec["lines"])) & 0xffff)
    pts = [(42 + i*62, H-34-rng.randint(4, 62)) for i in range(16)]
    dr.line(pts, fill=(90, 220, 255), width=5)
    for px_, py_ in pts:
        dr.ellipse([px_-5, py_-5, px_+5, py_+5], fill=(160, 240, 255))
    return img

def generate_textures(meshes):
    """Buat semua PNG tekstur yang dipakai material; kembalikan peta nama."""
    try:
        from PIL import Image  # noqa
    except ImportError:
        return {}
    os.makedirs(TEXDIR, exist_ok=True)
    used = {mat for m in meshes for mat in m.parts}
    files = {}
    kinds = {MATERIALS[m]["tex"] for m in used if MATERIALS[m]["tex"]}
    for kind in sorted(kinds):
        if kind in TEX_KINDS:
            base, amp, streak, stripes, rough, metal = TEX_KINDS[kind]
            seed = abs(hash(kind)) % 100000
            _noise_tex(512, base, amp, seed, streak, stripes).save(
                os.path.join(TEXDIR, kind + ".png"))
            _rough_metal_tex(512, rough, metal, seed + 1).save(
                os.path.join(TEXDIR, kind + "_rm.png"))
            _normal_from_noise(512, seed + 2,
                               2.2 if "plastic" in kind else 1.0).save(
                os.path.join(TEXDIR, kind + "_n.png"))
            files[kind] = (kind + ".png", kind + "_rm.png", kind + "_n.png")
        elif kind in DYNAMIC_TEX:
            spec = DYNAMIC_TEX[kind]
            img = (_draw_label(spec) if spec["kind"] == "label" else
                   _draw_silk(spec) if spec["kind"] == "silk" else
                   _draw_screen(spec))
            img.save(os.path.join(TEXDIR, kind + ".png"))
            files[kind] = (kind + ".png", None, None)
    return files

# ------------------------------------------------------------------ ekspor
def write_obj(mesh, tex_files):
    path = os.path.join(OUT, mesh.name + ".obj")
    with open(path, "w") as f:
        f.write(f"# IT SIMS aset prosedural poles: {mesh.brand} {mesh.model}\n")
        f.write(f"mtllib {mesh.name}.mtl\n")
        offset = 1
        for mat, (verts, normals, uvs, faces) in mesh.parts.items():
            f.write(f"usemtl {mat}\n")
            for v in verts:
                f.write(f"v {v[0]:.6f} {v[1]:.6f} {v[2]:.6f}\n")
            for n in normals:
                f.write(f"vn {n[0]:.4f} {n[1]:.4f} {n[2]:.4f}\n")
            for t in uvs:
                f.write(f"vt {t[0]:.4f} {t[1]:.4f}\n")
            for a, b, c in faces:
                f.write(f"f {offset+a}/{offset+a}/{offset+a} "
                        f"{offset+b}/{offset+b}/{offset+b} "
                        f"{offset+c}/{offset+c}/{offset+c}\n")
            offset += len(verts)
    with open(os.path.join(OUT, mesh.name + ".mtl"), "w") as f:
        for mat in mesh.parts:
            d = MATERIALS[mat]
            rgb, emis = d["color"], d["emis"]
            f.write(f"newmtl {mat}\n")
            kd = (1, 1, 1) if d["tex"] else rgb
            f.write(f"Kd {kd[0]:.3f} {kd[1]:.3f} {kd[2]:.3f}\n")
            f.write(f"Ke {emis[0]:.3f} {emis[1]:.3f} {emis[2]:.3f}\n")
            f.write(f"Pr {d['rough']:.3f}\nPm {d['metal']:.3f}\n")
            f.write(f"Ns {max(2.0, (1-d['rough'])*200):.1f}\nillum 2\n")
            if d["tex"] and d["tex"] in tex_files:
                f.write(f"map_Kd textures/{tex_files[d['tex']][0]}\n")
                if tex_files[d["tex"]][1]:
                    f.write(f"map_Pr textures/{tex_files[d['tex']][1]}\n")
                if tex_files[d["tex"]][2]:
                    f.write(f"norm textures/{tex_files[d['tex']][2]}\n")
            if d["alpha"]:
                f.write("d 0.999\n")
            f.write("\n")
    return path

def write_gltf(mesh, tex_files):
    buf = bytearray()
    views, accessors, primitives, mats = [], [], [], []
    images, textures, mat_index, tex_index = [], [], {}, {}
    samplers = [{"wrapS": 10497, "wrapT": 10497, "magFilter": 9729,
                 "minFilter": 9987},
                {"wrapS": 33071, "wrapT": 33071, "magFilter": 9729,
                 "minFilter": 9987}]

    def add_view(data, target):
        buf.extend(b"\x00" * ((4 - len(buf) % 4) % 4))
        views.append({"buffer": 0, "byteOffset": len(buf),
                      "byteLength": len(data), "target": target})
        buf.extend(data)
        return len(views) - 1

    def texture_id(fname, clamp):
        key = (fname, clamp)
        if key not in tex_index:
            images.append({"uri": "textures/" + fname,
                           "name": fname[:-4]})
            textures.append({"source": len(images) - 1,
                             "sampler": 1 if clamp else 0})
            tex_index[key] = len(textures) - 1
        return tex_index[key]

    for mat, (verts, normals, uvs, faces) in mesh.parts.items():
        if mat not in mat_index:
            d = MATERIALS[mat]
            rgb, emis = d["color"], d["emis"]
            pbr = {"baseColorFactor": [rgb[0], rgb[1], rgb[2], 1.0],
                   "roughnessFactor": d["rough"],
                   "metallicFactor": d["metal"]}
            entry = {"name": mat, "pbrMetallicRoughness": pbr,
                     "emissiveFactor": list(emis)}
            if d["tex"] and d["tex"] in tex_files:
                base_f, rm_f, n_f = tex_files[d["tex"]]
                clamp = d["tex"] not in TEX_KINDS
                pbr["baseColorTexture"] = {"index": texture_id(base_f, clamp)}
                # tekstur prosedural sudah berwarna penuh
                pbr["baseColorFactor"] = [1.0, 1.0, 1.0, 1.0]
                if rm_f:
                    pbr["metallicRoughnessTexture"] = {
                        "index": texture_id(rm_f, False)}
                    pbr["roughnessFactor"] = 1.0
                    pbr["metallicFactor"] = 1.0
                if n_f:
                    entry["normalTexture"] = {
                        "index": texture_id(n_f, False), "scale": 0.8}
                if d["tex"] in DYNAMIC_TEX and \
                        DYNAMIC_TEX[d["tex"]]["kind"] == "screen":
                    entry["emissiveTexture"] = {
                        "index": texture_id(base_f, True)}
                    entry["emissiveFactor"] = [0.55, 0.7, 0.8]
            ext = {}
            if any(c > 0 for c in emis):
                ext["KHR_materials_emissive_strength"] = {
                    "emissiveStrength": 2.2}
            if d["metal"] < 0.2 and d["rough"] < 0.55:
                ext["KHR_materials_clearcoat"] = {
                    "clearcoatFactor": 0.35, "clearcoatRoughnessFactor": 0.28}
            if ext:
                entry["extensions"] = ext
            if d["alpha"]:
                # MASK, bukan BLEND: pass transparan + doubleSided
                # berat dan rawan di GPU mobile kelas bawah.
                entry["alphaMode"] = "MASK"
                entry["alphaCutoff"] = 0.5
            mats.append(entry)
            mat_index[mat] = len(mats) - 1
        pos = b"".join(struct.pack("<3f", *v) for v in verts)
        nor = b"".join(struct.pack("<3f", *n) for n in normals)
        uvb = b"".join(struct.pack("<2f", *t) for t in uvs)
        idx = b"".join(struct.pack("<I", i) for f in faces for i in f)
        pv = add_view(pos, 34962); nv = add_view(nor, 34962)
        tv = add_view(uvb, 34962); iv = add_view(idx, 34963)
        lo = [min(v[i] for v in verts) for i in range(3)]
        hi = [max(v[i] for v in verts) for i in range(3)]
        accessors += [
            {"bufferView": pv, "componentType": 5126, "count": len(verts),
             "type": "VEC3", "min": lo, "max": hi},
            {"bufferView": nv, "componentType": 5126, "count": len(normals),
             "type": "VEC3"},
            {"bufferView": tv, "componentType": 5126, "count": len(uvs),
             "type": "VEC2"},
            {"bufferView": iv, "componentType": 5125,
             "count": len(faces)*3, "type": "SCALAR"}]
        base = len(accessors) - 4
        primitives.append({
            "attributes": {"POSITION": base, "NORMAL": base+1,
                           "TEXCOORD_0": base+2},
            "indices": base+3, "material": mat_index[mat]})
    doc = {
        "asset": {"version": "2.0", "generator": "IT SIMS buat_aset.py",
                  "copyright": "Aset prosedural IT SIMS; merek fiktif, "
                               "bebas dipakai proyek ini"},
        "extensionsUsed": ["KHR_materials_emissive_strength",
                           "KHR_materials_clearcoat"],
        "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": f"{mesh.brand} {mesh.model}"}],
        "meshes": [{"name": mesh.name, "primitives": primitives}],
        "materials": mats, "accessors": accessors, "bufferViews": views,
        "images": images, "textures": textures, "samplers": samplers,
        "buffers": [{"byteLength": len(buf),
                     "uri": "data:application/octet-stream;base64," +
                            base64.b64encode(bytes(buf)).decode()}],
        "extras": {"brand": mesh.brand, "model": mesh.model,
                   "kelas": mesh.kelas, "fictionalBrand": True},
    }
    path = os.path.join(OUT, mesh.name + ".gltf")
    with open(path, "w") as f:
        json.dump(doc, f)
    return path

# ---------------------------------------------------------------- pratinjau
def _load_tex_arrays(tex_files):
    arrays = {}
    try:
        import numpy as np
        from PIL import Image
    except ImportError:
        return arrays
    for kind, (base_f, _, _) in tex_files.items():
        img = Image.open(os.path.join(TEXDIR, base_f)).convert("RGBA")
        arrays[kind] = np.asarray(img).astype("float32") / 255.0
    return arrays

def _render(mesh, W, H, yaw, pitch, tex_arrays):
    """Rasterizer kecil: z-buffer, tekstur, diffuse+specular+emisi."""
    import numpy as np
    from PIL import Image
    img = np.zeros((H, W, 3), dtype="float32")
    for yy in range(H):
        t = yy / H
        img[yy, :, :] = (0.10 + 0.05*t, 0.11 + 0.05*t, 0.14 + 0.06*t)
    zbuf = np.full((H, W), -1e9, dtype="float32")
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)

    def xform(v):
        x1 = v[:, 0]*cy + v[:, 2]*sy
        z1 = -v[:, 0]*sy + v[:, 2]*cy
        y2 = v[:, 1]*cp - z1*sp
        z2 = v[:, 1]*sp + z1*cp
        return np.stack([x1, y2, z2], axis=1)

    b = mesh.bounds()
    cx, cz = sum(b[0])/2, sum(b[2])/2
    # skala dari proyeksi seluruh titik
    allv = np.array([v for p in mesh.parts.values() for v in p[0]],
                    dtype="float64")
    allv[:, 0] -= cx; allv[:, 2] -= cz
    proj = xform(allv)
    span_x = proj[:, 0].max() - proj[:, 0].min()
    span_y = proj[:, 1].max() - proj[:, 1].min()
    scale = min(W*0.88/max(span_x, 1e-6), H*0.80/max(span_y, 1e-6))
    ox = W/2 - (proj[:, 0].max()+proj[:, 0].min())/2*scale
    oy = H*0.54 + (proj[:, 1].max()+proj[:, 1].min())/2*scale
    light = np.array([-0.45, 0.75, 0.65]); light /= np.linalg.norm(light)

    for mat, (verts, normals, uvs, faces) in mesh.parts.items():
        d = MATERIALS[mat]
        V = np.array(verts, dtype="float64")
        V[:, 0] -= cx; V[:, 2] -= cz
        P = xform(V)
        N = xform(np.array(normals, dtype="float64"))
        sx = ox + P[:, 0]*scale
        syy = oy - P[:, 1]*scale
        tex = tex_arrays.get(d["tex"]) if d["tex"] else None
        clamp = d["tex"] not in TEX_KINDS
        base_col = np.array(d["color"], dtype="float32")
        emis = np.array(d["emis"], dtype="float32")
        for f in faces:
            i0, i1, i2 = f
            if N[i0, 2] + N[i1, 2] + N[i2, 2] <= 0.02:
                continue
            xs = (sx[i0], sx[i1], sx[i2]); ys = (syy[i0], syy[i1], syy[i2])
            x_lo = max(0, int(math.floor(min(xs))))
            x_hi = min(W-1, int(math.ceil(max(xs))))
            y_lo = max(0, int(math.floor(min(ys))))
            y_hi = min(H-1, int(math.ceil(max(ys))))
            if x_hi < x_lo or y_hi < y_lo:
                continue
            den = ((ys[1]-ys[2])*(xs[0]-xs[2]) +
                   (xs[2]-xs[1])*(ys[0]-ys[2]))
            if abs(den) < 1e-9:
                continue
            gx, gy = np.meshgrid(np.arange(x_lo, x_hi+1),
                                 np.arange(y_lo, y_hi+1))
            w0 = ((ys[1]-ys[2])*(gx-xs[2]) + (xs[2]-xs[1])*(gy-ys[2]))/den
            w1 = ((ys[2]-ys[0])*(gx-xs[2]) + (xs[0]-xs[2])*(gy-ys[2]))/den
            w2 = 1 - w0 - w1
            inside = (w0 >= -0.001) & (w1 >= -0.001) & (w2 >= -0.001)
            if not inside.any():
                continue
            depth = w0*P[i0, 2] + w1*P[i1, 2] + w2*P[i2, 2]
            sub_z = zbuf[y_lo:y_hi+1, x_lo:x_hi+1]
            hit = inside & (depth > sub_z)
            if not hit.any():
                continue
            nrm = (w0[..., None]*N[i0] + w1[..., None]*N[i1] +
                   w2[..., None]*N[i2])
            nl = np.linalg.norm(nrm, axis=2, keepdims=True)
            nrm = nrm / np.maximum(nl, 1e-9)
            diff = np.maximum(0.0, nrm @ light)
            fill = np.maximum(0.0, nrm @ np.array([0.65, -0.15, 0.45]))
            view = np.array([0.0, 0.0, 1.0])
            hv = light + view; hv /= np.linalg.norm(hv)
            spec = np.power(np.maximum(0.0, nrm @ hv),
                            12 + (1-d["rough"])*60) * (0.12 + d["metal"]*0.5)
            if tex is not None:
                u = w0*uvs[i0][0] + w1*uvs[i1][0] + w2*uvs[i2][0]
                v = w0*uvs[i0][1] + w1*uvs[i1][1] + w2*uvs[i2][1]
                if clamp:
                    u = np.clip(u, 0, 0.999); v = np.clip(v, 0, 0.999)
                else:
                    u = u % 1.0; v = v % 1.0
                th, tw = tex.shape[0], tex.shape[1]
                tx = (u*(tw-1)).astype(int); ty = ((1-v)*(th-1)).astype(int)
                sample = tex[ty, tx]
                col = sample[:, :, :3]
                alpha = sample[:, :, 3]
            else:
                col = np.broadcast_to(base_col, gx.shape + (3,)).copy()
                alpha = np.ones(gx.shape, dtype="float32")
            fres = np.power(1.0 - np.maximum(0.0, nrm[:, :, 2]), 3.0)
            shade = (0.30 + 0.82*diff + 0.20*fill)[..., None]
            out = (col*shade + spec[..., None] +
                   fres[..., None]*0.10 + emis*1.15)
            out = np.power(np.clip(out, 0, 1.4), 0.92)
            sub_img = img[y_lo:y_hi+1, x_lo:x_hi+1]
            a = np.where(hit, alpha, 0.0)[..., None]
            img[y_lo:y_hi+1, x_lo:x_hi+1] = out*a + sub_img*(1-a)
            zbuf[y_lo:y_hi+1, x_lo:x_hi+1] = np.where(
                hit & (alpha > 0.5), depth, sub_z)
    return Image.fromarray((np.clip(img, 0, 1)*255).astype("uint8"))

def preview_grid(meshes, path, tex_arrays, cols, cw, ch, yaw, pitch, title):
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return None
    rows = math.ceil(len(meshes)/cols)
    img = Image.new("RGB", (cols*cw, rows*ch), (22, 24, 30))
    dr = ImageDraw.Draw(img)
    for k, mesh in enumerate(meshes):
        cell = _render(mesh, cw, ch-44, yaw, pitch, tex_arrays)
        ox, oy = (k % cols)*cw, (k // cols)*ch
        img.paste(cell, (ox, oy+44))
        dr.rectangle([ox, oy, ox+cw-1, oy+43], fill=(16, 18, 23))
        dr.text((ox+14, oy+6), f"{mesh.brand} {mesh.model}",
                font=_font(24, bold=True), fill=(238, 242, 248))
        dr.text((ox+14, oy+32), f"{mesh.name} - {mesh.tri_count()} segitiga",
                font=_font(17), fill=(150, 160, 175))
    img.save(path)
    return path

def before_after(path):
    """Gabung pratinjau lama (sebelum) dan baru (sesudah) bila ada."""
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return None
    old = os.path.join(OUT, "pratinjau-sebelum-detail.png")
    new = os.path.join(OUT, "pratinjau.png")
    if not (os.path.exists(old) and os.path.exists(new)):
        return None
    a, b = Image.open(old), Image.open(new)
    W = 1400
    a = a.resize((W, int(a.height*W/a.width)))
    b = b.resize((W, int(b.height*W/b.width)))
    img = Image.new("RGB", (W, a.height + b.height + 96), (18, 20, 26))
    dr = ImageDraw.Draw(img)
    dr.text((18, 10), "SEBELUM - versi poles sebelumnya",
            font=_font(30, bold=True), fill=(240, 200, 160))
    img.paste(a, (0, 48))
    dr.text((18, 48 + a.height + 8), "SESUDAH - detail halus",
            font=_font(30, bold=True), fill=(160, 235, 190))
    img.paste(b, (0, 96 + a.height))
    img.save(path)
    return path


def label_preview(meshes, path):
    """Montase label merek/model semua perangkat (3 kolom)."""
    try:
        from PIL import Image, ImageDraw
    except ImportError:
        return None
    cols, cw, ch = 4, 560, 320
    rows = (len(meshes) + cols - 1) // cols
    img = Image.new("RGB", (cols*cw, rows*ch), (18, 20, 26))
    dr = ImageDraw.Draw(img)
    for k, mesh in enumerate(meshes):
        slug = (mesh.brand + "-" + mesh.model).lower().replace(" ", "-")
        lab = Image.open(os.path.join(TEXDIR, "label_" + slug + ".png"))
        lab = lab.resize((540, 216))
        ox, oy = (k % cols)*cw + 10, (k // cols)*ch + 54
        img.paste(lab, (ox, oy))
        dr.text((ox, oy-40), f"{mesh.brand} {mesh.model}",
                font=_font(26, bold=True), fill=(238, 242, 248))
    img.save(path)
    return path

# -------------------------------------------------------------------- main
def main():
    meshes = [b() for b in BUILDERS]
    tex_files = generate_textures(meshes)
    tex_arrays = _load_tex_arrays(tex_files)
    rows = []
    for mesh in meshes:
        write_obj(mesh, tex_files)
        write_gltf(mesh, tex_files)
        b = mesh.bounds()
        dims = tuple(round((b[i][1]-b[i][0])*1000) for i in range(3))
        sizes = {ext: os.path.getsize(os.path.join(OUT, mesh.name + ext))
                 for ext in (".obj", ".gltf")}
        rows.append((mesh, dims, sizes))
        print(f"{mesh.name:20s} {mesh.brand:9s} {mesh.model:12s} "
              f"{mesh.tri_count():6d} segitiga  {dims} mm  "
              f"obj {sizes['.obj']//1024}KB gltf {sizes['.gltf']//1024}KB")
    print("tekstur:", len(tex_files), "jenis di", TEXDIR)
    print("pratinjau:", preview_grid(
        meshes, os.path.join(OUT, "pratinjau.png"), tex_arrays,
        cols=5, cw=440, ch=350, yaw=-0.62, pitch=0.40, title="iso"))
    print("pratinjau depan:", preview_grid(
        meshes, os.path.join(OUT, "pratinjau-depan.png"), tex_arrays,
        cols=4, cw=560, ch=320, yaw=0.0, pitch=0.10, title="depan"))
    hero = [meshes[44], meshes[45], meshes[46], meshes[47], meshes[48], meshes[52]]
    print("pratinjau detail:", preview_grid(
        hero, os.path.join(OUT, "pratinjau-detail.png"), tex_arrays,
        cols=3, cw=640, ch=520, yaw=-0.55, pitch=0.32, title="detail"))
    print("pratinjau label:", label_preview(
        meshes, os.path.join(OUT, "pratinjau-label.png")))
    print("sebelum/sesudah:", before_after(
        os.path.join(OUT, "pratinjau-sebelum-sesudah.png")))
    with open(os.path.join(OUT, "README.md"), "w") as f:
        f.write(
            "# Aset buatan IT SIMS (versi detail halus)\n\n"
            "Dibuat prosedural oleh `buat_aset.py` (jalankan: "
            "`python3 buat_aset.py`). Satuan meter, Y ke atas, muka +Z, "
            "origin tengah alas. Tiap model ada `.obj`+`.mtl` dan `.gltf` "
            "(buffer tertanam, tekstur PNG di `textures/`). Bebas dipakai "
            "untuk proyek IT SIMS.\n\n"
            "Detail halus: casing bevel/fillet + garis sambungan casing, "
            "tekstur PBR prosedural 512px multi-skala (base color, "
            "roughness/metalness, normal grain plastik dan brushed metal), "
            "label teks 1280px + barcode/QR/MAC fiktif, silkscreen 2048px, "
            "sekrup berwasher, ventilasi bersegmen, LED lensa emisi, pin "
            "emas RJ45 satu-satu, kandang SFP berperforasi + bail handle, "
            "konektor SC/APC ber-nut, kabel patch/fiber melengkung alami "
            "dengan boot berusuk, antena berengsel, fan grill berbilah, "
            "tombol power/WPS/reset berbezel, layar LCD bergrafik.\n\n"
            "Preset grafik: tinggi pakai model penuh; sedang turunkan "
            "tekstur ke 256px; rendah sembunyikan kabel/ventilasi mikro "
            "atau decimate di engine. Total segitiga semua model ada di "
            "tabel bawah; satu ruangan biasanya hanya sebagian model.\n\n"
            "## Merek plesetan ringan\n\n"
            "Semua merek plesetan ringan buatan proyek ini: bunyi mirip "
            "sekilas merek jaringan pasaran, ejaan/logo/identitas visual "
            "beda jelas, bukan variasi satu huruf, bukan nama dagang asli:\n\n"
            "- **TepiLink** (teal/putih, antena paddle): rumahan dan mesh; "
            "plesetan ringan merek router rumahan berawalan TP dan kata link. "
            "Seri: Pemanah AX23, SG108, Deko M4.\n"
            "- **MakroTrik** (charcoal/oranye, antena blade): SMB/kantor; "
            "plesetan ringan merek routerboard Latvia yang terkenal di ISP/WISP. "
            "Seri: hAP ac3, CRS327-24G, cAP ax.\n"
            "- **Siska** (grafit/biru, rackmount + LCD): enterprise; "
            "plesetan ringan merek enterprise Amerika berawalan Ci. "
            "Seri: XR9000, Katalis 48G, AirAP 900.\n"
            "- **Wahwei** (gelap/hijau): OLT dan akses fiber; "
            "plesetan ringan merek telekomunikasi Tiongkok pembuat OLT GPON. "
            "Seri: MA5604T, MA5612T, MA5616T.\n"
            "- **Tendara**: budget rumahan. Seri: T3R AC1200, SG5.\n"
            "- **DeLinka**: router SMB. Seri: DL-R1750.\n"
            "- **NetRoda**: switch SMB PoE. Seri: NR-GS16P.\n"
            "- **Yunikita**: AP unified SMB/outdoor. Seri: YK-AP Lite, YK-AP Outdoor 5.\n"
            "- **Aroeba**: WLAN enterprise. Seri: AB-AP635.\n"
            "- **Zetia**: OLT SMB/carrier. Seri: ZX-OLT8, ZX-OLT32.\n"
            "- **SeratRumah**: OLT carrier. Seri: SR-OLT16.\n"
            "- **Junipir**: routing/switch carrier. Seri: JR-MX900, JR-EX48.\n"
            "- **FokusHis**: OLT SMB, plesetan ringan mengarah ke merek OLT "
            "familiar berawalan His dan kata fokus. Seri: FH-OLT4.\n"
            "- **EsGeKu**: OLT SMB, plesetan fonetik merek OLT empat huruf "
            "familiar di ISP. Seri: HQ-OLT8.\n"
            "- **Nokiya**: OLT carrier broadband. Seri: NK-OLT16.\n"
            "- **BeDeKom**: OLT ISP. Seri: BD-OLT16.\n"
            "- **Visol**: OLT SMB fiber. Seri: VS-OLT8.\n"
            "- **SiData**: mini OLT. Seri: CD-OLT4.\n"
            "- **ONT pelanggan jarak jauh** (router hanya core/edge di ruang NOC): "
            "satu model aktif Zetia ZX-ONT F663, referensi kelas ONT dunia nyata "
            "F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; "
            "varian POTS/USB/konektor berbeda antar revisi, merek/logo game "
            "tetap plesetan Zetia. LED PWR/PON/LOS/LAN/WLAN, port SC/APC. "
            "Splitter PLC SeratPro SP-SPL4/SP-SPL8/SP-SPL16 membagi satu PON OLT ke banyak ONT; "
            "insertion loss nominal game 1:4 = 7,2 dB, 1:8 = 10,5 dB, 1:16 = 13,8 dB. "
            "Nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti: "
            "rentang antarprodusen/grade/konektor kira-kira 1:4 6,8-7,4 dB, "
            "1:8 10,0-10,7 dB, 1:16 13,2-14,0 dB, jadi datasheet alat asli tetap acuan. "
            "plus SP-ODP16 dan panel RackPro RP-ODF24.\n"
            "- **Ruangan NOC**: meja RP-Desk NOC, kursi TK-Chair Pro, layar "
            "dashboard TK-Wall 55, PDU RP-PDU8, genset RP-GEN20, UPS tower "
            "RP-UPS6K, kabel interaktif terpisah RP-Patch 2m dan SP-Fiber 3m.\n"
            "- Merek alat fiktif: **KabelPro** (cable tester, crimping, "
            "multimeter), **SeratPro** (OPM, VFL, splicer), **TeknoKit** "
            "(laptop config, obeng), **RackPro** (rack, server, UPS, patch "
            "panel, SFP, kabel).\n\n"
            "Tier: rumahan, kantor/SMB, enterprise, carrier/ISP, alat "
            "kerja, pendukung ruangan. Semua aset diperdetail: port, LED, "
            "label teks, ventilasi, sekrup, kabel, tekstur PBR prosedural, "
            "bentuk sesuai tier.\n\n"
            "Nama seri mengikuti pola seri pasaran yang dikenal pemain "
            "tanpa menyalin persis nama model dagang khas. Risiko merek "
            "tetap ada: cek merek wajib sebelum rilis publik.\n\n"
            "| Model | Merek | Nama model | Tier | Segitiga | Ukuran mm "
            "(P x T x D) | OBJ | glTF |\n"
            "|---|---|---|---|---:|---|---:|---:|\n")
        for mesh, dims, sizes in rows:
            f.write(f"| {mesh.name} | {mesh.brand} | {mesh.model} | "
                    f"{mesh.kelas} | {mesh.tri_count()} | "
                    f"{dims[0]} x {dims[1]} x {dims[2]} "
                    f"| {sizes['.obj']//1024} KB | {sizes['.gltf']//1024} KB |\n")
        f.write("\nUkuran termasuk antena/kabel yang terpasang. "
                "Pratinjau: `pratinjau.png`, `pratinjau-depan.png`, "
                "`pratinjau-detail.png`, `pratinjau-label.png`, "
                "`pratinjau-sebelum-sesudah.png`.\n")

if __name__ == "__main__":
    main()
