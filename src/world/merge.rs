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
//! entity anak dan handle scene dibuang sehingga tekstur model ikut
//! terlepas dari GPU.
//!
//! Hasil: ~65 akar model ter-spawn (NOC + rack + perusahaan + kantor)
//! turun dari ~989 primitive menjadi 65 draw call; yang terlihat di
//! ruang NOC awal turun dari ~317 menjadi 19 draw call perangkat.
//! Preset Tinggi tidak digabung (detail tekstur penuh). Bila pemain
//! naik ke Tinggi sesudah penggabungan, detail kembali sesudah game
//! dibuka ulang.

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use crate::player::hands::HandsRoot;
use crate::settings::{GraphicsPreset, Settings};

/// Penanda akar model yang sudah digabung jadi satu mesh.
#[derive(Component)]
pub struct MergedStatic;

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
        RenderAssetUsages::default(),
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
    if pixels == 0 || data.len() < pixels * 4 {
        return None;
    }
    // Sampel maks ~4096 piksel agar startup tidak berat.
    let stride = (pixels / 4096).max(1);
    let (mut r, mut g, mut b, mut count) = (0f64, 0f64, 0f64, 0f64);
    let mut i = 0usize;
    while i < pixels {
        let o = i * 4;
        if data[o + 3] > 32 {
            r += f64::from(data[o]);
            g += f64::from(data[o + 1]);
            b += f64::from(data[o + 2]);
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
fn material_color(material: &StandardMaterial, images: &Assets<Image>) -> [f32; 4] {
    let emissive = material.emissive;
    if emissive.red.max(emissive.green).max(emissive.blue) > 0.25 {
        return [emissive.red, emissive.green, emissive.blue, 1.0];
    }
    if let Some(handle) = &material.base_color_texture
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
    mut shared_material: Local<Option<Handle<StandardMaterial>>>,
    roots: Query<
        (Entity, &GlobalTransform),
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

    for (root, root_global) in &roots {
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
            commands.entity(root).insert(MergedStatic);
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
            let color = material_color(material_asset, &images);
            if color[3] < 0.1 {
                continue; // Hampir transparan penuh: buang.
            }
            parts.push((mesh.0.clone(), root_inverse * global.affine(), color));
        }
        if parts.is_empty() {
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
        let Some(merged) = merge_parts(&merge_input) else {
            continue;
        };
        let primitive_count = merge_input.len();
        let merged_handle = meshes.add(merged);
        // Buang hierarki scene asli + handle scene agar mesh,
        // material, dan tekstur model terlepas dari GPU.
        if let Ok(direct) = children.get(root) {
            for child in direct.iter() {
                commands.entity(child).despawn();
            }
        }
        commands
            .entity(root)
            .remove::<WorldAssetRoot>()
            .insert(MergedStatic)
            .with_child((
                Mesh3d(merged_handle),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
            ));
        stats.roots += 1;
        stats.primitives_before += primitive_count;
        stats.draws_after += 1;
        info!(
            "model digabung: {} primitive -> 1 draw call (total {} akar, {} -> {})",
            primitive_count, stats.roots, stats.primitives_before, stats.draws_after
        );
    }
}
