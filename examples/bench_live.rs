//! Benchmark lokal keringanan simulasi live + geometri kantor.
//!
//! Jalankan: `cargo run --example bench_live`
//! atau optimasi penuh: `cargo run --release --example bench_live`
//!
//! Angka ini ukur CPU lokal VM, bukan FPS HP. Estimasi Oppo A58
//! hanya dari anggaran piksel/sample preset Sedang dan biaya CPU
//! simulasi; FPS pasti tetap dari FPS counter di HP fisik.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashSet;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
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

static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);

struct CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        ALLOC_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        ALLOC_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn live_for(company: &str) -> (LiveNetwork, NetworkState) {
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
        weather_key: "weather.storm",
        event_key: "event.power",
        company_id: company.to_string(),
        ..DailyPlan::default()
    };
    let network = topology_for_company(company, &data.company_upgrades);
    let mut live = LiveNetwork::default();
    live.reset_for_plan(&plan, &data, &network);
    (live, network)
}

fn bench_scenario(company: &str) {
    let (mut live, mut network) = live_for(company);
    let incident = ActiveIncident::default();
    let locale = Locale::new(Lang::Id);
    // Pemanasan 10 detik shift.
    for _ in 0..600 {
        black_box(live.tick(1.0 / 60.0, &incident, &mut network));
    }

    const FRAMES: usize = 36_000; // 10 menit pada 60 FPS.
    let mut durations_us = Vec::with_capacity(FRAMES);
    ALLOC_COUNT.store(0, Ordering::Relaxed);
    ALLOC_BYTES.store(0, Ordering::Relaxed);
    let started = Instant::now();
    for _ in 0..FRAMES {
        let frame_started = Instant::now();
        black_box(live.tick(1.0 / 60.0, &incident, &mut network));
        durations_us.push(frame_started.elapsed().as_secs_f64() * 1_000_000.0);
    }
    let total = started.elapsed();
    let alloc_count = ALLOC_COUNT.load(Ordering::Relaxed);
    let alloc_bytes = ALLOC_BYTES.load(Ordering::Relaxed);
    durations_us.sort_by(|a, b| a.total_cmp(b));
    let avg = total.as_secs_f64() * 1_000_000.0 / FRAMES as f64;
    let p50 = durations_us[FRAMES / 2];
    let p95 = durations_us[(FRAMES as f64 * 0.95) as usize];
    let p99 = durations_us[(FRAMES as f64 * 0.99) as usize];
    let max = *durations_us.last().unwrap();
    println!(
        "{company}: frame avg {avg:.2} us | p50 {p50:.2} us | p95 {p95:.2} us | p99 {p99:.2} us | max {max:.2} us"
    );
    println!(
        "  alokasi tick {alloc_count} ({:.3}/frame), {:.1} KiB total ({:.1} B/frame)",
        alloc_count as f64 / FRAMES as f64,
        alloc_bytes as f64 / 1024.0,
        alloc_bytes as f64 / FRAMES as f64,
    );
    // Dashboard/HUD sungguhan hanya refresh saat revisi berubah,
    // yaitu sekali per detik, bukan tiap frame; ukur terpisah.
    ALLOC_COUNT.store(0, Ordering::Relaxed);
    ALLOC_BYTES.store(0, Ordering::Relaxed);
    let dashboard_started = Instant::now();
    let mut dashboard_bytes = 0usize;
    for _ in 0..600 {
        dashboard_bytes += black_box(live.dashboard_text(&locale)).len();
        dashboard_bytes += black_box(live.hud_summary(&locale)).len();
    }
    let dashboard_avg_us = dashboard_started.elapsed().as_secs_f64() * 1_000_000.0 / 600.0;
    println!(
        "  dashboard+HUD {dashboard_avg_us:.2} us/refresh, {:.1} alokasi/refresh, {:.0} B/refresh, teks {dashboard_bytes} B/600 refresh",
        ALLOC_COUNT.load(Ordering::Relaxed) as f64 / 600.0,
        ALLOC_BYTES.load(Ordering::Relaxed) as f64 / 600.0,
    );
    println!(
        "  populasi {} endpoint, {} tower/AP, {} lantai, {} tiket terbuka",
        live.customers.len(),
        live.towers.len(),
        live.office_state.floors.len(),
        live.office_state.tickets.len()
    );
}

fn bench_office_geometry() {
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
    let unique_meshes: HashSet<_> = world
        .query::<&Mesh3d>()
        .iter(world)
        .map(|mesh| mesh.0.id())
        .collect();
    let unique_materials: HashSet<_> = world
        .query::<&MeshMaterial3d<StandardMaterial>>()
        .iter(world)
        .map(|material| material.0.id())
        .collect();
    println!(
        "geometri kantor: {mesh_entities} Mesh3d, {asset_roots} WorldAssetRoot, {} mesh unik, {} material unik",
        unique_meshes.len(),
        unique_materials.len()
    );
    println!(
        "  proksi draw call sebelum ekspansi glTF/batch Bevy; kotak ruangan berbagi mesh kubus satuan + material sewarna"
    );
}

fn main() {
    println!("Benchmark lokal IT SIMS (CPU VM, bukan FPS HP)");
    bench_scenario("carrier_big");
    bench_scenario("kantor_besar");
    bench_office_geometry();

    let preset = GraphicsPreset::Medium;
    let native_samples = 2400u64 * 1080 * 4;
    let (w, h) = scaled_render_size(2400, 1080, preset.render_scale());
    let medium_pixels = u64::from(w) * u64::from(h);
    let (dw, dh) = scaled_render_size(
        2400,
        1080,
        preset.render_scale() * preset.dynamic_min_factor(),
    );
    let dynamic_pixels = u64::from(dw) * u64::from(dh);
    println!(
        "preset Sedang Oppo A58 2400x1080: render {w}x{h} = {medium_pixels} piksel, FXAA, MSAA mati"
    );
    println!(
        "  native MSAA4 lama {native_samples} sample ({:.2}x lebih besar)",
        native_samples as f64 / medium_pixels as f64
    );
    println!(
        "  resolusi dinamis terendah {dw}x{dh} = {dynamic_pixels} piksel ({:.2}x lebih kecil dari native MSAA4)",
        native_samples as f64 / dynamic_pixels as f64
    );
    println!(
        "  bayangan {} cascade, {} lampu titik, anisotropi {}",
        preset.shadow_cascades(),
        preset.point_lights(),
        preset.anisotropy()
    );
}
