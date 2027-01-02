//! Uji penggabungan model statis: primitive glTF banyak menjadi
//! satu mesh vertex-color per perangkat (draw call turun drastis
//! di Mali-G52), preset Tinggi tidak digabung.

use bevy::asset::AssetPlugin;
use bevy::math::Affine3A;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use it_sims::settings::{GraphicsPreset, Settings};
use it_sims::world::merge::{
    DeferredModel, LoadPacer, MERGED_ATLAS_PATH, MergePacer, MergePart, MergeStats,
    average_texture_color, load_deferred_models, load_interval_secs, merge_interval_secs,
    merge_parts, merge_static_models, merged_model_path, parse_merged_mesh,
};

#[test]
fn gabung_primitive_jadi_satu_mesh_vertex_color() {
    let a: Mesh = Cuboid::new(1.0, 1.0, 1.0).into();
    let b: Mesh = Cuboid::new(0.5, 0.5, 0.5).into();
    let parts = [
        MergePart {
            mesh: &a,
            transform: Affine3A::IDENTITY,
            color: [0.2, 0.2, 0.2, 1.0],
        },
        MergePart {
            mesh: &b,
            transform: Affine3A::from_translation(Vec3::new(2.0, 0.0, 0.0)),
            color: [0.1, 0.9, 0.3, 1.0],
        },
    ];
    let merged = merge_parts(&parts).expect("geometri harus tergabung");
    let Some(VertexAttributeValues::Float32x3(pos)) = merged.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("posisi hilang");
    };
    let Some(VertexAttributeValues::Float32x4(colors)) = merged.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("vertex color hilang");
    };
    assert_eq!(pos.len(), 48);
    assert_eq!(colors.len(), 48);
    assert_eq!(merged.indices().map(|i| i.len()), Some(72));
    // Bagian kedua bergeser +2 di x.
    assert!(pos.iter().any(|p| p[0] > 2.0));
}

#[test]
fn rata_rata_tekstur_melewati_piksel_transparan() {
    let mut image = Image::new_target_texture(
        2,
        1,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.data = Some(vec![255, 0, 0, 255, 0, 0, 255, 0]);
    let avg = average_texture_color(&image).expect("RGBA8 harus terbaca");
    assert!(avg[0] > 0.9 && avg[2] < 0.1, "{avg:?}");
}

fn app_dengan_scene(preset: GraphicsPreset) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<Image>();
    app.init_asset::<bevy::world_serialization::WorldAsset>();
    app.insert_resource(Settings {
        graphics: preset,
        ..default()
    });
    app.init_resource::<MergeStats>();
    app.init_resource::<MergePacer>();
    app.add_systems(Update, merge_static_models);

    let (mesh_a, mesh_b, mat) = {
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        let a = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        let b = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
        let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let m = materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.2, 0.25),
            ..default()
        });
        (a, b, m)
    };
    let root = app
        .world_mut()
        .spawn((
            WorldAssetRoot(Handle::default()),
            Transform::IDENTITY,
            GlobalTransform::IDENTITY,
            InheritedVisibility::VISIBLE,
        ))
        .with_children(|parent| {
            for mesh in [mesh_a, mesh_b] {
                parent.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(mat.clone()),
                    Transform::IDENTITY,
                    GlobalTransform::IDENTITY,
                ));
            }
        })
        .id();
    (app, root)
}

#[test]
fn sistem_menggabung_akar_scene_jadi_satu_draw() {
    let (mut app, root) = app_dengan_scene(GraphicsPreset::Low);
    app.update();
    let stats = *app.world().resource::<MergeStats>();
    assert_eq!(stats.roots, 1);
    assert_eq!(stats.primitives_before, 2);
    assert_eq!(stats.draws_after, 1);
    let children: Vec<Entity> = app
        .world()
        .get::<Children>(root)
        .map(|c| c.iter().collect())
        .unwrap_or_default();
    // Anak asli disembunyikan, bukan di-despawn: membebaskan
    // descriptor set-nya memfragmentasi pool Vulkan Mali-G52
    // (VK_ERROR_FRAGMENTED_POOL). Yang terlihat hanya mesh
    // gabungan (anak terakhir, tanpa Visibility::Hidden).
    assert_eq!(children.len(), 3, "2 anak asli tersembunyi + 1 gabungan");
    for child in &children[..2] {
        assert_eq!(
            app.world().get::<Visibility>(*child),
            Some(&Visibility::Hidden)
        );
    }
    assert!(app.world().get::<Mesh3d>(children[2]).is_some());
    assert!(
        app.world().get::<WorldAssetRoot>(root).is_some(),
        "handle scene dipertahankan agar descriptor tidak dibebaskan"
    );
}

#[test]
fn preset_tinggi_tidak_digabung() {
    let (mut app, _root) = app_dengan_scene(GraphicsPreset::High);
    app.update();
    assert_eq!(app.world().resource::<MergeStats>().roots, 0);
}

#[test]
fn geometri_nan_dilewati_bukan_menghasilkan_mesh_rusak() {
    let mut rusak: Mesh = Cuboid::new(1.0, 1.0, 1.0).into();
    rusak.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    );
    let parts = [MergePart {
        mesh: &rusak,
        transform: Affine3A::IDENTITY,
        color: [1.0, 1.0, 1.0, 1.0],
    }];
    assert!(merge_parts(&parts).is_none());
}

#[test]
fn merge_dibatasi_per_frame() {
    // Tiga akar sekaligus: satu frame hanya menggabung batasnya,
    // sisanya frame berikutnya (anti lonjakan alokasi/GPU).
    let (mut app, _root) = app_dengan_scene(GraphicsPreset::Low);
    for _ in 0..2 {
        let (mesh, mat) = {
            let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
            let m = meshes.add(Cuboid::new(0.5, 0.5, 0.5));
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            let mat = materials.add(StandardMaterial::default());
            (m, mat)
        };
        app.world_mut()
            .spawn((
                WorldAssetRoot(Handle::default()),
                Transform::IDENTITY,
                GlobalTransform::IDENTITY,
                InheritedVisibility::VISIBLE,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(mat),
                    Transform::IDENTITY,
                    GlobalTransform::IDENTITY,
                ));
            });
    }
    app.update();
    assert_eq!(
        app.world().resource::<MergeStats>().roots,
        it_sims::world::merge::MAX_MERGES_PER_FRAME
    );
    // Frame berikutnya langsung: pacing waktu menahan merge
    // berikutnya (anti puncak memori beruntun).
    app.update();
    assert_eq!(app.world().resource::<MergeStats>().roots, 1);
}

#[test]
fn pacing_merge_mode_aman_lebih_lambat() {
    assert!(merge_interval_secs(true) > merge_interval_secs(false));
    let mut pacer = MergePacer::default();
    assert!(pacer.try_acquire(0.016, true));
    assert!(!pacer.try_acquire(0.016, true), "jeda mode aman menahan");
    assert!(pacer.try_acquire(0.30, true), "sesudah jeda boleh lagi");
}

#[test]
fn root_tersembunyi_ditunda_merge_sampai_terlihat() {
    let (mut app, root) = app_dengan_scene(GraphicsPreset::Low);
    app.world_mut()
        .entity_mut(root)
        .insert(InheritedVisibility::HIDDEN);
    app.update();
    assert_eq!(
        app.world().resource::<MergeStats>().roots,
        0,
        "ruangan tersembunyi tidak digabung di awal"
    );
}

#[test]
fn model_tertunda_hanya_dimuat_saat_shift_dan_terlihat() {
    // Regresi force close: model tidak boleh di-load semua saat
    // startup/menu, dan model ruangan tersembunyi tidak dimuat.
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::state::app::StatesPlugin,
    ));
    app.init_asset::<bevy::world_serialization::WorldAsset>();
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    // Material gabungan memakai atlas tekstur bersama.
    app.init_asset::<bevy::image::Image>();
    app.insert_resource(Settings::default());
    app.init_resource::<LoadPacer>();
    app.init_state::<it_sims::states::GameState>();
    app.add_systems(Update, load_deferred_models);
    let terlihat = app
        .world_mut()
        .spawn((
            DeferredModel("models/router-kantor.gltf#Scene0".to_string()),
            InheritedVisibility::VISIBLE,
        ))
        .id();
    let tersembunyi = app
        .world_mut()
        .spawn((
            DeferredModel("models/olt-carrier.gltf#Scene0".to_string()),
            InheritedVisibility::HIDDEN,
        ))
        .id();
    // Di menu: tidak ada yang dimuat.
    app.update();
    assert!(app.world().get::<DeferredModel>(terlihat).is_some());
    // Masuk shift: yang terlihat dimuat, yang tersembunyi tidak.
    app.world_mut()
        .resource_mut::<NextState<it_sims::states::GameState>>()
        .set(it_sims::states::GameState::Shift);
    app.update();
    app.update();
    assert!(
        app.world().get::<DeferredModel>(terlihat).is_none(),
        "model terlihat dimuat saat shift"
    );
    // Preset bawaan Sedang: mesh gabungan waktu-build, scene glTF
    // asli TIDAK dimuat (panic descriptor Vulkan Mali-G52).
    assert!(
        app.world().get::<Mesh3d>(terlihat).is_some(),
        "mesh gabungan terpasang"
    );
    assert!(
        app.world().get::<WorldAssetRoot>(terlihat).is_none(),
        "scene glTF asli tidak disentuh preset ringan"
    );
    assert!(
        app.world().get::<DeferredModel>(tersembunyi).is_some(),
        "model tersembunyi tetap tertunda"
    );
}

#[test]
fn pacing_load_mode_aman_lebih_lambat() {
    assert!(load_interval_secs(true) > load_interval_secs(false));
    let mut pacer = LoadPacer::default();
    assert!(pacer.try_acquire(0.016, true));
    assert!(!pacer.try_acquire(0.016, true));
    assert!(pacer.try_acquire(0.25, true));
}

#[test]
fn jalur_model_gabungan_dan_parse_mergedbin() {
    assert_eq!(
        merged_model_path("models/router-kantor.gltf#Scene0").as_deref(),
        Some("models/merged/router-kantor.mergedbin")
    );
    assert_eq!(
        merged_model_path("models/pc-kantor-vinish.glb#Scene0").as_deref(),
        Some("models/merged/pc-kantor-vinish.mergedbin")
    );
    // Tangan skinned tidak punya versi gabungan.
    assert_eq!(merged_model_path("models/tangan-psx.glb#Scene0"), None);

    assert_eq!(MERGED_ATLAS_PATH, "models/merged/atlas.png");

    // Satu segitiga: header + posisi + normal + warna + UV + indeks.
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"ITSM");
    for v in [2u32, 3, 3] {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    for p in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for c in p {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    for _ in 0..3 {
        for c in [0.0f32, 0.0, 1.0] {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    for _ in 0..3 {
        for c in [0.5f32, 0.25, 0.125, 1.0] {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    for uv in [[0.1f32, 0.2], [0.3, 0.2], [0.1, 0.4]] {
        for c in uv {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    for i in [0u32, 1, 2] {
        bytes.extend_from_slice(&i.to_le_bytes());
    }
    let mesh = parse_merged_mesh(&bytes).expect("mergedbin valid harus terparse");
    assert_eq!(mesh.indices().map(|i| i.len()), Some(3));
    // UV atlas ikut terparse agar label/panel tampil di preset ringan.
    assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_0).is_some());
    // Data rusak ditolak, bukan panic.
    assert!(parse_merged_mesh(&bytes[..20]).is_err());
    assert!(parse_merged_mesh(b"bukan mergedbin sama sekali.....").is_err());
}
