//! Gabung model statis jadi satu mesh per perangkat (preset Rendah/Sedang).
//!
//! Masalah terukur di Oppo A58 (Helio G85/Mali-G52): tiap model glTF
//! katalog terdiri dari 15-31 primitive, masing-masing material dan
//! tekstur PBR sendiri. Ruangan NOC awal saja menampilkan ~317
//! primitive perangkat + kotak ruangan + kabel = ~400 draw call
//! dengan shader PBR bertekstur, dan FPS bertahan di 9 walau build
//! sudah dioptimalkan dan resolusi diturunkan. Bottleneck-nya draw
//! call + fragment PBR, bukan simulasi.
//!
//! Perbaikan nyata, bukan angka preset: sesudah scene glTF ter-spawn,
//! semua primitive satu model digabung jadi SATU mesh vertex-color
//! dengan satu material unlit bersama. Warna tiap primitive diambil
//! dari base_color material, atau rata-rata warna tekstur base color
//! bila material bertekstur, lalu diberi shading arah sederhana yang
//! dibakar ke vertex color. Label/silkscreen tekstur hilang (jadi
//! plat berwarna rata-rata), bentuk/port/LED tetap. Sesudah digabung,
//! entity anak asli disembunyikan tetapi handle scene/materialnya
//! dipertahankan: membuangnya membebaskan ratusan descriptor set
//! Vulkan, dan driver Mali-G52 membalas alokasi berikutnya dengan
//! VK_ERROR_FRAGMENTED_POOL (panic wgpu-hal descriptor.rs:208,
//! terbukti dari screenshot crash pengguna sesudah merge 16 akar).
//! Tekstur asli tetap di GPU (sudah dikecilkan script optimasi),
//! ditukar dengan pool descriptor yang tidak terfragmentasi.
//!
//! Hasil: ~65 akar model ter-spawn (NOC + rack + perusahaan + kantor)
//! turun dari ~989 primitive menjadi 65 draw call; yang terlihat di
//! ruang NOC awal turun dari ~317 menjadi 19 draw call perangkat.
//! Preset Tinggi tidak digabung (detail tekstur penuh). Bila pemain
//! naik ke Tinggi sesudah penggabungan, detail kembali sesudah game
//! dibuka ulang.
//!
//! UPDATE bukti HP berikutnya: panic descriptor yang sama terjadi
//! lagi sesudah merge 17 akar walau anak asli disembunyikan. Jadi
//! memuat scene glTF asli sama sekali (30 material/tekstur PBR per
//! model) sudah memfragmentasi pool Vulkan Mali-G52; merge runtime
//! tidak bisa menyelamatkan itu. Penggabungan sekarang dilakukan
//! waktu build oleh `scripts/buat_model_gabungan.py` menjadi
//! `assets/models/merged/*.mergedbin`, dan preset Rendah/Sedang
//! hanya memuat file itu dengan satu material unlit bersama.
//! Scene glTF asli tidak pernah disentuh di preset ringan. Merge
//! runtime di bawah hanya tersisa untuk perpindahan preset
//! Tinggi -> ringan di tengah sesi.

use bevy::asset::{AssetLoader, AsyncReadExt, LoadContext, RenderAssetUsages, io::Reader};
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::player::hands::HandsRoot;
use crate::settings::{GraphicsPreset, Settings};

/// Penanda akar model yang sudah digabung jadi satu mesh.
#[derive(Component)]
pub struct MergedStatic;

/// Model yang belum dimuat: jalur scene glTF/glB menunggu giliran.
///
/// Akar penyebab force close yang tersisa sesudah pacing merge:
/// semua model (31 glTF unik + tangan/PC/printer) di-`load` saat
/// Startup, termasuk ruangan kantor, variasi perusahaan lain, dan
/// rack yang belum terbeli. AssetServer memuat dan men-decode
/// semuanya bersamaan: 141 tekstur unik model startup = ~231 MB
/// RGBA ter-decode (sebelum shrink) di RAM, sebelum merge sempat
/// membuang apa pun. Pacing merge tidak memacing loading.
///
/// Sekarang akar model di-spawn sebagai placeholder ini. Sistem
/// `load_deferred_models` memuat satu model per jeda, hanya saat
/// shift (briefing/berjalan) dan hanya bila benar-benar terlihat
/// (visibilitas warisan). Model ruangan/jalur/perusahaan lain
/// tidak pernah dimuat sesi itu.
#[derive(Component, Debug, Clone)]
pub struct DeferredModel(pub String);

/// Jeda antar load model tertunda. Mode aman lebih lambat agar
/// decode PNG + upload GPU satu model selesai sebelum berikutnya.
pub const fn load_interval_secs(crash_safe_mode: bool) -> f32 {
    // Sesudah PR #18 game masih force close di Oppo A58: pacing
    // load diperlambat lagi agar upload mesh/atlas satu model
    // benar-benar selesai sebelum alokasi berikutnya.
    if crash_safe_mode { 0.35 } else { 0.10 }
}

/// Penjadwal pacing load model tertunda.
#[derive(Resource, Debug, Default)]
pub struct LoadPacer {
    cooldown: f32,
}

impl LoadPacer {
    pub fn try_acquire(&mut self, delta_secs: f32, crash_safe_mode: bool) -> bool {
        if delta_secs.is_finite() && delta_secs > 0.0 {
            self.cooldown = (self.cooldown - delta_secs).max(0.0);
        }
        if self.cooldown > 0.0 {
            return false;
        }
        self.cooldown = load_interval_secs(crash_safe_mode);
        true
    }
}

/// Jalur mesh gabungan waktu-build untuk satu jalur scene glTF.
/// `models/router-kantor.gltf#Scene0` ->
/// `models/merged/router-kantor.mergedbin`. Tangan PSX (skinned)
/// tidak punya versi gabungan: `None`.
pub fn merged_model_path(scene_path: &str) -> Option<String> {
    let path = scene_path.split('#').next()?;
    let file = path.rsplit('/').next()?;
    let stem = file
        .strip_suffix(".gltf")
        .or_else(|| file.strip_suffix(".glb"))?;
    if stem == "tangan-psx" {
        return None;
    }
    Some(format!("models/merged/{stem}.mergedbin"))
}

/// Atlas tekstur bersama semua model gabungan (label/panel/muka
/// perangkat), dibuat waktu build oleh
/// `scripts/buat_model_gabungan.py`. Satu tekstur 2048 untuk
/// semua model preset ringan: label tetap terbaca tanpa ratusan
/// descriptor set yang memfragmentasi pool Vulkan Mali-G52.
pub const MERGED_ATLAS_PATH: &str = "models/merged/atlas.png";

/// Loader `.mergedbin`: satu mesh vertex-color + UV atlas hasil
/// gabungan waktu build. Tanpa material/tekstur per primitive,
/// jadi tidak ada descriptor set per primitive yang bisa
/// memfragmentasi pool Vulkan Mali-G52.
#[derive(bevy::reflect::TypePath)]
pub struct MergedMeshLoader;

impl AssetLoader for MergedMeshLoader {
    type Asset = Mesh;
    type Settings = ();
    type Error = std::io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Mesh, std::io::Error> {
        // Baca berbatas: file rusak/terganti raksasa tidak boleh
        // dialokasi utuh sebelum header sempat dicek (OOM).
        let max_bytes = 16 + MAX_MERGED_VERTICES * 48 + MAX_MERGED_VERTICES * 3 * 4;
        let mut bytes = Vec::new();
        let mut limited = reader.take(max_bytes as u64 + 1);
        limited.read_to_end(&mut bytes).await?;
        if bytes.len() > max_bytes {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                ".mergedbin melebihi ukuran maksimum",
            ));
        }
        parse_merged_mesh(&bytes)
    }

    fn extensions(&self) -> &[&str] {
        &["mergedbin"]
    }
}

/// Parse format .mergedbin v2 (lihat scripts/buat_model_gabungan.py).
pub fn parse_merged_mesh(bytes: &[u8]) -> Result<Mesh, std::io::Error> {
    let err = |msg: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, msg.to_string());
    if bytes.len() < 16 || bytes.get(0..4) != Some(b"ITSM".as_slice()) {
        return Err(err("magic .mergedbin salah"));
    }
    let u32_at = |off: usize| {
        bytes
            .get(off..off + 4)
            .and_then(|chunk| chunk.try_into().ok())
            .map_or(0, u32::from_le_bytes)
    };
    if u32_at(4) != 2 {
        return Err(err("versi .mergedbin tidak didukung"));
    }
    let vertex_count = u32_at(8) as usize;
    let index_count = u32_at(12) as usize;
    // Batas waras: model terbesar katalog ~36 ribu vertex.
    if vertex_count == 0
        || vertex_count > MAX_MERGED_VERTICES
        || index_count == 0
        || index_count > MAX_MERGED_VERTICES * 3
        || index_count % 3 != 0
    {
        return Err(err("ukuran .mergedbin tidak masuk akal"));
    }
    let Some(expected) = vertex_count
        .checked_mul(12 + 12 + 16 + 8)
        .and_then(|verts| {
            index_count
                .checked_mul(4)
                .and_then(|idx| verts.checked_add(idx))
        })
        .and_then(|body| body.checked_add(16))
    else {
        return Err(err("ukuran .mergedbin overflow"));
    };
    if bytes.len() != expected {
        return Err(err("panjang .mergedbin tidak cocok header"));
    }
    let mut off = 16;
    let mut take_f32 = |n: usize| -> Vec<f32> {
        let vals: Vec<f32> = bytes
            .get(off..off + n * 4)
            .unwrap_or(&[])
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        off += n * 4;
        vals
    };
    let pos = take_f32(vertex_count * 3);
    let nor = take_f32(vertex_count * 3);
    let col = take_f32(vertex_count * 4);
    let uv = take_f32(vertex_count * 2);
    if pos
        .iter()
        .chain(&nor)
        .chain(&col)
        .chain(&uv)
        .any(|v| !v.is_finite())
    {
        return Err(err("geometri .mergedbin non-finite"));
    }
    if pos.iter().any(|v| v.abs() > 1_000.0) || col.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err(err("posisi/warna .mergedbin di luar rentang"));
    }
    if uv.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err(err("UV .mergedbin di luar atlas"));
    }
    let indices: Vec<u32> = bytes
        .get(off..)
        .unwrap_or(&[])
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    if indices.iter().any(|i| (*i as usize) >= vertex_count) {
        return Err(err("indeks .mergedbin di luar rentang"));
    }
    let positions: Vec<[f32; 3]> = pos.as_chunks::<3>().0.to_vec();
    let normals: Vec<[f32; 3]> = nor.as_chunks::<3>().0.to_vec();
    let colors: Vec<[f32; 4]> = col.as_chunks::<4>().0.to_vec();
    let uvs: Vec<[f32; 2]> = uv.as_chunks::<2>().0.to_vec();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    Ok(mesh)
}

/// Muat model tertunda yang terlihat, satu per jeda, hanya di
/// shift. Di menu tidak ada model yang dimuat sama sekali.
///
/// Preset Rendah/Sedang: muat mesh gabungan waktu-build saja,
/// scene glTF asli tidak pernah disentuh (bukti panic descriptor
/// Mali sesudah merge 17 akar walau anak disembunyikan). Tangan
/// PSX tidak punya versi gabungan: preset Rendah tidak memuatnya
/// sama sekali, Sedang memuat glB-nya (satu mesh skinned).
/// Preset Tinggi: scene glTF asli seperti biasa.
#[allow(clippy::too_many_arguments)]
pub fn load_deferred_models(
    mut commands: Commands,
    settings: Res<Settings>,
    state: Res<State<crate::states::GameState>>,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pacer: ResMut<LoadPacer>,
    dir: Option<Res<crate::save::storage::DataDir>>,
    mut shared_material: Local<Option<Handle<StandardMaterial>>>,
    deferred: Query<(Entity, &DeferredModel, Option<&InheritedVisibility>)>,
) {
    if *state.get() != crate::states::GameState::Shift {
        return;
    }
    if !pacer.try_acquire(time.delta_secs(), settings.crash_safe_mode) {
        return;
    }
    for (entity, model, inherited) in &deferred {
        // Tanpa InheritedVisibility (belum dihitung Bevy) anggap
        // belum terlihat; frame berikutnya sudah ada.
        if !inherited.is_some_and(|v| v.get()) {
            continue;
        }
        // Pertahanan berlapis: GPU kelas bawah / mode aman tidak
        // PERNAH memuat scene glTF asli, apa pun preset tersimpan.
        // Bukti screenshot: tahap memuat models/kursi-noc.gltf
        // berarti preset Tinggi tersimpan lolos auto-preset lama.
        let merged = if settings.merged_models_only() {
            merged_model_path(&model.0)
        } else {
            None
        };
        if let Some(dir) = &dir {
            let stage = match &merged {
                Some(path) => format!("memuat model gabungan {path}"),
                None if settings.merged_models_only() => {
                    format!("lewati glTF {} (GPU lemah/mode aman)", model.0)
                }
                None => format!("memuat glTF asli {} (preset Tinggi)", model.0),
            };
            crate::save::storage::write_breadcrumb(&dir.0, &stage);
        }
        match merged {
            Some(path) => {
                // Satu material bersama untuk semua model gabungan:
                // atlas tekstur label/panel + alpha mask agar teks
                // silkscreen tampil di atas badan perangkat seperti
                // aslinya. Satu descriptor set untuk semua model,
                // aman untuk pool Vulkan GPU kelas bawah.
                let material = shared_material
                    .get_or_insert_with(|| {
                        materials.add(StandardMaterial {
                            base_color: Color::WHITE,
                            base_color_texture: Some(asset_server.load(MERGED_ATLAS_PATH)),
                            alpha_mode: AlphaMode::Mask(0.5),
                            unlit: true,
                            ..default()
                        })
                    })
                    .clone();
                commands
                    .entity(entity)
                    .remove::<DeferredModel>()
                    .try_insert((
                        Mesh3d(asset_server.load(path)),
                        MeshMaterial3d(material),
                        MergedStatic,
                    ));
            }
            None if settings.graphics == GraphicsPreset::Low
                || settings.crash_safe_mode
                || settings.weak_gpu =>
            {
                // Hanya tangan PSX yang sampai sini di preset
                // ringan: jangan muat glTF sama sekali. Mode aman
                // sesudah crash juga tidak memuatnya di Sedang:
                // mesh skinned + tekstur + dua klip animasi adalah
                // satu-satunya scene glTF yang tersisa di preset
                // ringan sesudah atlas bersama PR #18.
                commands
                    .entity(entity)
                    .remove::<DeferredModel>()
                    .try_insert(MergedStatic);
            }
            None => {
                commands
                    .entity(entity)
                    .remove::<DeferredModel>()
                    .try_insert(WorldAssetRoot(asset_server.load(model.0.clone())));
            }
        }
        break; // Satu model per jeda.
    }
}

/// Statistik penggabungan untuk log/tes anggaran performa.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MergeStats {
    pub roots: usize,
    pub primitives_before: usize,
    pub draws_after: usize,
}

/// Satu bagian mesh yang akan digabung: mesh sumber, transform
/// relatif terhadap akar model, dan warna linear RGBA.
pub struct MergePart<'a> {
    pub mesh: &'a Mesh,
    pub transform: Affine3A,
    pub color: [f32; 4],
}

/// Arah cahaya bakar (dari jendela kanan atas, sama seperti
/// DirectionalLight ruangan) untuk shading vertex sederhana.
const BAKE_LIGHT_DIR: Vec3 = Vec3::new(0.45, 0.75, 0.35);

/// Maksimum akar model digabung per jeda pacing. Laporan HP
/// sesudah batas 2/frame: FPS naik 9 -> 24 lalu force close,
/// pola puncak memori/driver saat banyak merge + upload GPU
/// beruntun. Sekarang satu akar per jeda waktu (lihat
/// `merge_interval_secs`), bukan per frame.
pub const MAX_MERGES_PER_FRAME: usize = 1;

/// Jeda antar merge model. Mode aman (sesudah crash/GPU bawah)
/// jauh lebih lambat agar upload GPU dan pelepasan tekstur
/// lama sempat selesai di antara dua model.
pub const fn merge_interval_secs(crash_safe_mode: bool) -> f32 {
    if crash_safe_mode { 0.25 } else { 0.08 }
}

/// Penjadwal pacing merge antar frame.
#[derive(Resource, Debug, Default)]
pub struct MergePacer {
    cooldown: f32,
}

impl MergePacer {
    /// True tepat saat satu merge boleh jalan; memanggilnya
    /// menghabiskan jatah dan memulai jeda berikutnya.
    pub fn try_acquire(&mut self, delta_secs: f32, crash_safe_mode: bool) -> bool {
        if delta_secs.is_finite() && delta_secs > 0.0 {
            self.cooldown = (self.cooldown - delta_secs).max(0.0);
        }
        if self.cooldown > 0.0 {
            return false;
        }
        self.cooldown = merge_interval_secs(crash_safe_mode);
        true
    }
}

/// Batas vertex satu mesh gabungan. Di atas ini model dibiarkan
/// apa adanya daripada mengalokasikan mesh raksasa.
pub const MAX_MERGED_VERTICES: usize = 150_000;

/// Gabung banyak primitive jadi satu mesh vertex-color.
/// Kembalikan `None` bila tidak ada geometri yang bisa digabung.
pub fn merge_parts(parts: &[MergePart<'_>]) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for part in parts {
        let Some(VertexAttributeValues::Float32x3(src_pos)) =
            part.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        // Geometri/transform rusak (NaN/inf, indeks di luar
        // rentang) dilewati utuh: mesh NaN bisa membuat driver
        // Mali crash, bukan sekadar gambar salah.
        if positions
            .len()
            .checked_add(src_pos.len())
            .is_none_or(|total| total > MAX_MERGED_VERTICES)
            || !part.transform.matrix3.is_finite()
            || !part.transform.translation.is_finite()
            || src_pos.iter().any(|p| !p.iter().all(|v| v.is_finite()))
            || !part.color.iter().all(|v| v.is_finite())
        {
            continue;
        }
        let index_ok = match part.mesh.indices() {
            Some(Indices::U16(idx)) => idx.iter().all(|i| (*i as usize) < src_pos.len()),
            Some(Indices::U32(idx)) => idx.iter().all(|i| (*i as usize) < src_pos.len()),
            None => true,
        };
        if !index_ok {
            continue;
        }
        let src_normals = match part.mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(n)) if n.len() == src_pos.len() => Some(n),
            _ => None,
        };
        let base = positions.len() as u32;
        // Matriks normal: inverse-transpose bagian linear.
        let normal_mat = part.transform.matrix3.inverse().transpose();
        let light = BAKE_LIGHT_DIR.normalize();
        for (i, pos) in src_pos.iter().enumerate() {
            let world = part.transform.transform_point3(Vec3::from_array(*pos));
            positions.push(world.to_array());
            let normal = src_normals
                .map(|n| (normal_mat * Vec3::from_array(n[i])).normalize_or_zero())
                .unwrap_or(Vec3::Y);
            normals.push(normal.to_array());
            // Shading bakar: ambient 0,55 + diffuse arah cahaya.
            let shade = 0.55 + 0.45 * normal.dot(light).max(0.0);
            colors.push([
                part.color[0] * shade,
                part.color[1] * shade,
                part.color[2] * shade,
                part.color[3],
            ]);
        }
        match part.mesh.indices() {
            Some(Indices::U16(idx)) => {
                indices.extend(idx.iter().map(|i| base + u32::from(*i)));
            }
            Some(Indices::U32(idx)) => {
                indices.extend(idx.iter().map(|i| base + *i));
            }
            None => {
                indices.extend((0..src_pos.len() as u32).map(|i| base + i));
            }
        }
    }
    if positions.is_empty() || indices.is_empty() {
        return None;
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        // Hanya render world: salinan CPU dibuang sesudah upload
        // GPU, menghemat RAM di HP.
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}

/// Rata-rata warna tekstur RGBA8 (sampel menyebar, piksel transparan
/// dilewati), dikonversi kasar sRGB -> linear. `None` bila data
/// tidak berbentuk RGBA8.
pub fn average_texture_color(image: &Image) -> Option<[f32; 4]> {
    let data = image.data.as_ref()?;
    let pixels = (image.width() as usize).checked_mul(image.height() as usize)?;
    if pixels == 0 || data.len() < pixels.checked_mul(4)? {
        return None;
    }
    // Sampel maks ~4096 piksel agar startup tidak berat.
    let stride = (pixels / 1024).max(1);
    let (mut r, mut g, mut b, mut count) = (0f64, 0f64, 0f64, 0f64);
    let mut i = 0usize;
    while i < pixels {
        let o = i * 4;
        let Some(px) = data.get(o..o + 4) else { break };
        if px[3] > 32 {
            r += f64::from(px[0]);
            g += f64::from(px[1]);
            b += f64::from(px[2]);
            count += 1.0;
        }
        i += stride;
    }
    if count == 0.0 {
        return None;
    }
    let lin = |v: f64| ((v / count) / 255.0).powf(2.2) as f32;
    Some([lin(r), lin(g), lin(b), 1.0])
}

/// Warna representatif satu material: emissive kuat menang (LED),
/// lalu rata-rata tekstur base color, lalu base_color polos.
fn material_color(
    material: &StandardMaterial,
    images: &Assets<Image>,
    touch_texture: bool,
) -> [f32; 4] {
    let emissive = material.emissive;
    if emissive.red.max(emissive.green).max(emissive.blue) > 0.25 {
        return [emissive.red, emissive.green, emissive.blue, 1.0];
    }
    // Mode aman: jangan sentuh data tekstur sama sekali saat
    // merge (tunda tekstur); warna dasar cukup dan menghindari
    // akses/upload tekstur besar di tengah puncak memori.
    if touch_texture
        && let Some(handle) = &material.base_color_texture
        && let Some(image) = images.get(handle)
        && let Some(avg) = average_texture_color(image)
    {
        let base = LinearRgba::from(material.base_color);
        return [
            avg[0] * base.red,
            avg[1] * base.green,
            avg[2] * base.blue,
            1.0,
        ];
    }
    let base = LinearRgba::from(material.base_color);
    [base.red, base.green, base.blue, base.alpha]
}

/// Sistem penggabungan: jalan tiap frame sampai semua akar model
/// ter-spawn selesai digabung, sesudah itu query kosong (murah).
/// Akar yang scene-nya belum termuat dilewati dan dicoba lagi.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn merge_static_models(
    mut commands: Commands,
    settings: Res<Settings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    images: Res<Assets<Image>>,
    mut stats: ResMut<MergeStats>,
    mut pacer: ResMut<MergePacer>,
    time: Res<Time>,
    dir: Option<Res<crate::save::storage::DataDir>>,
    asset_server: Res<AssetServer>,
    mut shared_material: Local<Option<Handle<StandardMaterial>>>,
    roots: Query<
        (
            Entity,
            &GlobalTransform,
            &WorldAssetRoot,
            Option<&InheritedVisibility>,
        ),
        (
            With<WorldAssetRoot>,
            Without<MergedStatic>,
            Without<HandsRoot>,
        ),
    >,
    children: Query<&Children>,
    parts_query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &GlobalTransform)>,
    skinned: Query<(), With<bevy::mesh::skinning::SkinnedMesh>>,
) {
    // Preset Tinggi: detail tekstur penuh, jangan digabung.
    if settings.graphics == GraphicsPreset::High {
        return;
    }
    let material = shared_material
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                // Unlit: tanpa loop lampu PBR per fragmen. Shading
                // sudah dibakar ke vertex color saat penggabungan.
                unlit: true,
                ..default()
            })
        })
        .clone();

    // Pacing waktu: satu akar per jeda, bukan per frame.
    if !pacer.try_acquire(time.delta_secs(), settings.crash_safe_mode) {
        return;
    }
    let mut merged_this_frame = 0usize;
    for (root, root_global, scene_root, visibility) in &roots {
        if merged_this_frame >= MAX_MERGES_PER_FRAME {
            break;
        }
        // Ruangan tersembunyi (kantor saat jalur NOC, variasi
        // perusahaan lain) ditunda merge-nya sampai terlihat:
        // menggabung semuanya di awal hanya menaikkan puncak
        // memori untuk model yang belum tentu dipakai sesi ini.
        // Visibilitas WARISAN: isi rack adalah anak RackRoot
        // tersembunyi dan akar modelnya sendiri tidak punya
        // Visibility, jadi cek Visibility akar saja melewatkan
        // semua isi rack yang belum terbeli.
        if !visibility.is_some_and(|v| v.get()) {
            continue;
        }
        // Scene gagal termuat (aset hilang/rusak): tandai selesai
        // dan biarkan kosong, jangan pindai ulang tiap frame.
        // Scene masih memuat: tunggu, jangan gabung separuh.
        match asset_server.get_load_state(scene_root.0.id()) {
            Some(bevy::asset::LoadState::Failed(_)) => {
                warn!(
                    "scene model gagal termuat, dilewati: {:?}",
                    scene_root.0.path()
                );
                commands.entity(root).try_insert(MergedStatic);
                continue;
            }
            Some(bevy::asset::LoadState::Loading) => continue,
            _ => {}
        }
        // Kumpulkan semua keturunan.
        let mut descendants: Vec<Entity> = Vec::new();
        let mut stack: Vec<Entity> = children
            .get(root)
            .map(|c| c.iter().collect())
            .unwrap_or_default();
        while let Some(entity) = stack.pop() {
            descendants.push(entity);
            if let Ok(c) = children.get(entity) {
                stack.extend(c.iter());
            }
        }
        if descendants.is_empty() {
            continue; // Scene belum termuat; coba frame berikutnya.
        }
        if descendants.iter().any(|e| skinned.contains(*e)) {
            commands.entity(root).try_insert(MergedStatic);
            continue;
        }
        let root_inverse = root_global.affine().inverse();
        let mut parts: Vec<(Handle<Mesh>, Affine3A, [f32; 4])> = Vec::new();
        for entity in &descendants {
            let Ok((mesh, mat, global)) = parts_query.get(*entity) else {
                continue;
            };
            let Some(material_asset) = materials.get(&mat.0) else {
                continue;
            };
            let color = material_color(material_asset, &images, !settings.crash_safe_mode);
            if color[3] < 0.1 {
                continue; // Hampir transparan penuh: buang.
            }
            parts.push((mesh.0.clone(), root_inverse * global.affine(), color));
        }
        if parts.is_empty() {
            continue;
        }
        // Semua mesh bagian harus sudah termuat; menggabung
        // separuh akan membuang sisa model permanen.
        if parts
            .iter()
            .any(|(handle, _, _)| meshes.get(handle).is_none())
        {
            continue;
        }
        let merge_input: Vec<MergePart<'_>> = parts
            .iter()
            .filter_map(|(handle, transform, color)| {
                meshes.get(handle).map(|mesh| MergePart {
                    mesh,
                    transform: *transform,
                    color: *color,
                })
            })
            .collect();
        if let Some(dir) = &dir {
            crate::save::storage::write_breadcrumb(
                &dir.0,
                &format!(
                    "merge model {:?} ({} primitive, akar ke-{})",
                    scene_root.0.path(),
                    merge_input.len(),
                    stats.roots + 1
                ),
            );
        }
        let Some(merged) = merge_parts(&merge_input) else {
            // Geometri tidak bisa digabung (rusak/terlalu besar):
            // biarkan model asli tampil, jangan coba lagi tiap frame.
            warn!("model tidak bisa digabung, dibiarkan apa adanya");
            commands.entity(root).try_insert(MergedStatic);
            continue;
        };
        let primitive_count = merge_input.len();
        let merged_handle = meshes.add(merged);
        // Sembunyikan hierarki scene asli, JANGAN despawn dan
        // jangan buang handle scene: despawn membebaskan descriptor
        // set material/tekstur tiap primitive, memfragmentasi pool
        // Vulkan Mali-G52 sampai alokasi berikutnya panic
        // VK_ERROR_FRAGMENTED_POOL di wgpu-hal. Anak tersembunyi
        // tidak digambar (draw call tetap 1), descriptor-nya tetap
        // teralokasi stabil selama sesi.
        if let Ok(direct) = children.get(root) {
            for child in direct.iter() {
                commands.entity(child).try_insert(Visibility::Hidden);
            }
        }
        commands.entity(root).try_insert(MergedStatic).with_child((
            Mesh3d(merged_handle),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
        ));
        merged_this_frame += 1;
        stats.roots += 1;
        if let Some(dir) = &dir {
            crate::save::storage::write_breadcrumb(
                &dir.0,
                &format!("merge selesai {} akar", stats.roots),
            );
        }
        stats.primitives_before += primitive_count;
        stats.draws_after += 1;
        info!(
            "model digabung: {} primitive -> 1 draw call (total {} akar, {} -> {})",
            primitive_count, stats.roots, stats.primitives_before, stats.draws_after
        );
    }
}
