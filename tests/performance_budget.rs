//! Anggaran keringanan IT SIMS: simulasi live pelanggan/tower/kantor
//! tidak boleh memakan frame, dashboard hanya dibangun ulang saat
//! revisi berubah, populasi dibatasi, dan geometri kantor memakai
//! mesh/material bersama. Angka FPS HP fisik tidak diklaim di sini;
//! benchmark lokal rinci ada di `examples/bench_live.rs`.

use std::collections::HashSet;
use std::time::Instant;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use it_sims::career::company::topology_for_company;
use it_sims::devices::catalog::DeviceCatalog;
use it_sims::devices::led::LedMaterials;
use it_sims::i18n::{Lang, Locale};
use it_sims::incidents::{ActiveIncident, DailyPlan};
use it_sims::live_network::LiveNetwork;
use it_sims::network::model::NetworkState;
use it_sims::save::model::{CareerPath, SaveData};
use it_sims::settings::{GraphicsPreset, scaled_render_size};
use it_sims::world::office_room::spawn_office_room;

fn live_for(
    company: &str,
    weather: &'static str,
    event: &'static str,
) -> (LiveNetwork, NetworkState) {
    let data = SaveData {
        company: company.to_string(),
        day: 12,
        path: if company.starts_with("kantor") {
            CareerPath::OfficeIt
        } else {
            CareerPath::Noc
        },
        ..SaveData::default()
    };
    let plan = DailyPlan {
        seed: 0x1234_5678_9abc_def0,
        day: 12,
        weather_key: weather,
        event_key: event,
        company_id: company.to_string(),
        ..DailyPlan::default()
    };
    let network = topology_for_company(company, &data.company_upgrades);
    let mut live = LiveNetwork::default();
    live.reset_for_plan(&plan, &data, &network);
    (live, network)
}

#[test]
fn populasi_live_dibatasi_kecil() {
    let (noc, _) = live_for("carrier_big", "weather.storm", "event.power");
    assert!(noc.customers.len() <= 24);
    assert!(noc.towers.len() <= 10);
    let (office, _) = live_for("kantor_besar", "weather.storm", "event.power");
    assert!(office.customers.len() <= 16);
    assert!(office.office_state.floors.len() <= 4);
    assert!(office.office_state.tickets.len() <= 8);
}

#[test]
fn anggaran_frame_simulasi_live_jauh_di_bawah_16ms() {
    // Skenario terberat: NOC besar badai+listrik dan kantor besar
    // bertingkat. 3.600 frame pada 60 FPS = 60 detik shift; tick
    // berat hanya sekali per detik, frame lain hanya akumulator.
    for (company, weather, event) in [
        ("carrier_big", "weather.storm", "event.power"),
        ("kantor_besar", "weather.storm", "event.power"),
    ] {
        let (mut live, mut network) = live_for(company, weather, event);
        let incident = ActiveIncident::default();
        // Pemanasan agar pengukuran tidak menghitung inisialisasi.
        for _ in 0..120 {
            live.tick(1.0 / 60.0, &incident, &mut network);
        }
        let mut durations = Vec::with_capacity(3600);
        let started = Instant::now();
        for _ in 0..3600 {
            let frame_started = Instant::now();
            live.tick(1.0 / 60.0, &incident, &mut network);
            durations.push(frame_started.elapsed());
        }
        let total = started.elapsed();
        durations.sort();
        let avg_us = total.as_secs_f64() * 1_000_000.0 / 3600.0;
        let p95_us = durations[(3600.0 * 0.95) as usize].as_secs_f64() * 1_000_000.0;
        let max_us = durations.last().unwrap().as_secs_f64() * 1_000_000.0;
        // Batas longgar untuk mesin CI/VM bersama; benchmark lokal
        // biasanya jauh di bawah ini. Anggaran frame 60 FPS 16,7 ms,
        // simulasi live ditargetkan <1% frame rata-rata.
        assert!(avg_us < 100.0, "{company} rata-rata {avg_us:.1} us/frame");
        assert!(p95_us < 100.0, "{company} p95 {p95_us:.1} us/frame");
        assert!(max_us < 3000.0, "{company} maks {max_us:.1} us/frame");
    }
}

#[test]
fn teks_dashboard_live_murah_dan_hanya_saat_revisi() {
    let (live, _) = live_for("kantor_besar", "weather.storm", "event.power");
    let locale = Locale::new(Lang::Id);
    let started = Instant::now();
    let mut bytes = 0usize;
    for _ in 0..600 {
        bytes += live.dashboard_text(&locale).len();
        bytes += live.hud_summary(&locale).len();
    }
    let avg_us = started.elapsed().as_secs_f64() * 1_000_000.0 / 600.0;
    assert!(bytes > 0);
    // Dashboard sungguhan hanya memanggil ini saat revisi berubah
    // (sekali per detik), bukan per frame.
    assert!(avg_us < 500.0, "dashboard+HUD rata-rata {avg_us:.1} us");
}

#[test]
fn preset_sedang_oppo_a58_anggaran_piksel_dan_sample() {
    let preset = GraphicsPreset::Medium;
    assert_eq!(preset.msaa(), Msaa::Off);
    assert!(!preset.fxaa_enabled());
    assert_eq!(preset.render_scale(), 0.65);
    assert_eq!(preset.dynamic_min_factor(), 0.60);
    assert_eq!(preset.shadow_cascades(), 1);
    assert_eq!(preset.point_lights(), 0);

    // Oppo A58 4G landscape 2400x1080, MSAA 4x lama = 10,37 juta
    // sample/frame. Sedang 0,85x tanpa MSAA = 1,87 juta piksel;
    // resolusi dinamis terendah efektif 0,6375x = 1,05 juta piksel.
    let native_msaa_samples = 2400u64 * 1080 * 4;
    let (w, h) = scaled_render_size(2400, 1080, preset.render_scale());
    assert_eq!((w, h), (1560, 702));
    let medium_pixels = u64::from(w) * u64::from(h);
    assert!(medium_pixels * 5 < native_msaa_samples);
    let (dw, dh) = scaled_render_size(
        2400,
        1080,
        preset.render_scale() * preset.dynamic_min_factor(),
    );
    assert_eq!((dw, dh), (936, 421));
    assert!(u64::from(dw) * u64::from(dh) * 9 < native_msaa_samples);
}

#[test]
fn geometri_kantor_bertingkat_terbatas_dan_berbagi_material() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<bevy::world_serialization::WorldAsset>();
    app.insert_resource(DeviceCatalog::load_or_fallback());
    app.insert_resource(LedMaterials {
        normal: Handle::default(),
        warning: Handle::default(),
        fault: Handle::default(),
        off: Handle::default(),
    });
    app.add_systems(
        Startup,
        |mut commands: Commands,
         mut meshes: ResMut<Assets<Mesh>>,
         mut materials: ResMut<Assets<StandardMaterial>>,
         asset_server: Res<AssetServer>,
         catalog: Res<DeviceCatalog>,
         led_mats: Res<LedMaterials>| {
            spawn_office_room(
                &mut commands,
                &mut meshes,
                &mut materials,
                &asset_server,
                &catalog,
                &led_mats,
            );
        },
    );
    app.update();

    let world = app.world_mut();
    let mesh_entities = world.query::<&Mesh3d>().iter(world).count();
    let asset_roots = world.query::<&WorldAssetRoot>().iter(world).count();
    let unique_materials: HashSet<_> = world
        .query::<&MeshMaterial3d<StandardMaterial>>()
        .iter(world)
        .map(|material| material.0.id())
        .collect();
    // Proksi draw call sebelum ekspansi glTF dan batching Bevy:
    // kotak ruangan berbagi mesh kubus satuan + material sewarna,
    // model katalog hanya belasan root. Batas ini menjaga tambahan
    // ruang rapat/tangga/lantai tidak meledakkan entity.
    assert!(mesh_entities <= 110, "Mesh3d kantor {mesh_entities}");
    assert!(asset_roots <= 28, "WorldAssetRoot kantor {asset_roots}");
    assert!(
        unique_materials.len() <= 40,
        "material unik kantor {}",
        unique_materials.len()
    );
}
