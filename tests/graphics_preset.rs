//! Uji preset grafik: resolusi render 0.75x untuk preset Rendah (Bagian 14),
//! jumlah lampu sederhana, dan penerapan pengaturan ke resource/komponen Bevy.

use bevy::audio::GlobalVolume;
use bevy::camera::{ClearColorConfig, RenderTarget};
use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap, PointLightShadowMap,
};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::{PrimaryWindow, WindowResolution};

use it_sims::settings::{
    DynamicResolution, GraphicsPreset, PlayerRenderCamera, RoomLight, Settings, WorldPreview,
    WorldRenderTarget, WorldUiCamera, apply_graphics_settings, apply_render_target,
    render_target_size, scaled_render_size,
};

fn settings_app(preset: GraphicsPreset) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.init_resource::<DirectionalLightShadowMap>();
    app.init_resource::<PointLightShadowMap>();
    app.init_resource::<GlobalVolume>();
    app.insert_resource(Settings {
        graphics: preset,
        ..default()
    });
    app.add_systems(Update, apply_graphics_settings);
    app
}

#[test]
fn render_scale_follows_spec() {
    assert_eq!(GraphicsPreset::Low.render_scale(), 0.50);
    assert_eq!(GraphicsPreset::Medium.render_scale(), 0.65);
    assert_eq!(GraphicsPreset::High.render_scale(), 1.0);
}

#[test]
fn scaled_render_size_rounds_and_never_zero() {
    assert_eq!(scaled_render_size(1080, 2400, 0.75), (810, 1800));
    assert_eq!(scaled_render_size(1280, 720, 1.0), (1280, 720));
    // Ukuran transien terlalu kecil dinaikkan proporsional ke
    // minimum masuk akal, bukan target 304x216 bukti crash.
    assert_eq!(scaled_render_size(608, 432, 0.5), (512, 364));
    assert_eq!(scaled_render_size(1, 1, 0.75), (512, 512));
    assert_eq!(scaled_render_size(0, 0, 0.75), (512, 512));
    assert_eq!(scaled_render_size(2400, 1080, f32::NAN), (1200, 540));
}

#[test]
fn render_target_size_uses_window_physical_size() {
    let window = Window {
        resolution: WindowResolution::new(1080, 2400),
        ..default()
    };
    assert_eq!(
        render_target_size(&window, GraphicsPreset::Low),
        (540, 1200)
    );
    assert_eq!(
        render_target_size(&window, GraphicsPreset::Medium),
        (702, 1560)
    );
    assert_eq!(
        render_target_size(&window, GraphicsPreset::High),
        (1080, 2400)
    );
}

#[test]
fn preset_low_lights_and_shadows() {
    assert!(!GraphicsPreset::Low.shadows_enabled());
    assert_eq!(GraphicsPreset::Low.point_lights(), 0);
    assert_eq!(GraphicsPreset::Medium.point_lights(), 0);
    assert_eq!(GraphicsPreset::High.point_lights(), 3);
    assert_eq!(GraphicsPreset::Low.shadow_cascades(), 1);
    assert_eq!(GraphicsPreset::Medium.shadow_cascades(), 1);
}

#[test]
fn apply_graphics_settings_updates_runtime_resources() {
    let mut app = settings_app(GraphicsPreset::Medium);
    let dir_light = app
        .world_mut()
        .spawn((
            DirectionalLight::default(),
            CascadeShadowConfigBuilder {
                num_cascades: 4,
                ..default()
            }
            .build(),
        ))
        .id();
    let point_lights: Vec<Entity> = (0..3)
        .map(|index| {
            app.world_mut()
                .spawn((PointLight::default(), RoomLight(index)))
                .id()
        })
        .collect();

    app.update();
    assert_eq!(
        app.world().resource::<DirectionalLightShadowMap>().size,
        512
    );
    assert!(
        !app.world()
            .get::<DirectionalLight>(dir_light)
            .unwrap()
            .shadow_maps_enabled
    );
    // Sedang: tanpa PointLight (biaya PBR per piksel).
    for entity in &point_lights {
        assert_eq!(
            *app.world().get::<Visibility>(*entity).unwrap(),
            Visibility::Hidden
        );
    }
    assert_eq!(
        *app.world().get::<Visibility>(point_lights[2]).unwrap(),
        Visibility::Hidden
    );

    app.world_mut().resource_mut::<Settings>().graphics = GraphicsPreset::Low;
    app.update();
    let cascade = app.world().get::<CascadeShadowConfig>(dir_light).unwrap();
    assert_eq!(cascade.bounds.len(), 1);
    // Rendah = Sedang 512: auto-turun tidak mengalokasi ulang
    // shadow map (churn descriptor Vulkan Mali).
    assert_eq!(
        app.world().resource::<DirectionalLightShadowMap>().size,
        512
    );
    assert!(
        !app.world()
            .get::<DirectionalLight>(dir_light)
            .unwrap()
            .shadow_maps_enabled
    );
    assert_eq!(
        *app.world().get::<Visibility>(point_lights[0]).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        *app.world().get::<Visibility>(point_lights[1]).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        *app.world().get::<Visibility>(point_lights[2]).unwrap(),
        Visibility::Hidden
    );

    app.world_mut().resource_mut::<Settings>().graphics = GraphicsPreset::High;
    app.update();
    let cascade = app.world().get::<CascadeShadowConfig>(dir_light).unwrap();
    assert_eq!(cascade.bounds.len(), 4);
    assert_eq!(
        app.world().resource::<DirectionalLightShadowMap>().size,
        2048
    );
    assert!(
        app.world()
            .get::<DirectionalLight>(dir_light)
            .unwrap()
            .shadow_maps_enabled
    );
    for entity in &point_lights {
        assert_eq!(
            *app.world().get::<Visibility>(*entity).unwrap(),
            Visibility::Inherited
        );
    }
}

#[test]
fn default_settings_stay_medium_with_render_target_resource() {
    assert_eq!(Settings::default().graphics, GraphicsPreset::Medium);
    assert_eq!(
        WorldRenderTarget::default().image,
        None,
        "target texture dibuat oleh WorldPlugin saat startup"
    );
}

#[test]
fn apply_render_target_switches_target_and_preview_size() {
    let mut app = App::new();
    // Waktu manual: TimePlugin menimpa advance_by dengan waktu nyata.
    app.add_plugins(MinimalPlugins.build().disable::<bevy::time::TimePlugin>());
    app.init_resource::<Assets<Image>>();
    app.insert_resource(Settings {
        graphics: GraphicsPreset::Low,
        ..default()
    });
    app.insert_resource(WorldRenderTarget::default());
    app.init_resource::<DynamicResolution>();
    app.insert_resource(Time::<()>::default());
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(1280, 720),
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::new_target_texture(
            1280,
            720,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
    app.world_mut().resource_mut::<WorldRenderTarget>().image = Some(handle.clone());
    let camera = app
        .world_mut()
        .spawn((
            Camera::default(),
            RenderTarget::Window(bevy::window::WindowRef::Primary),
            PlayerRenderCamera,
        ))
        .id();
    let preview = app
        .world_mut()
        .spawn((
            Node::default(),
            ImageNode::new(handle.clone()),
            WorldPreview,
        ))
        .id();
    let ui_camera = app
        .world_mut()
        .spawn((
            Camera {
                clear_color: ClearColorConfig::None,
                ..default()
            },
            WorldUiCamera,
        ))
        .id();

    app.add_systems(Update, apply_render_target);

    // Preset Rendah: kamera 3D ke texture 0.5x, preview tampil, kamera UI clear.
    // Resize menunggu kandidat ukuran stabil dulu (anti churn
    // lifecycle Android), jadi majukan waktu melewati gerbangnya.
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(2));
    app.update();
    {
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&handle).unwrap();
        assert_eq!((image.width(), image.height()), (640, 360));
    }
    assert!(matches!(
        app.world().get::<RenderTarget>(camera).unwrap(),
        RenderTarget::Image(_)
    ));
    assert_eq!(
        app.world().get::<Node>(preview).unwrap().display,
        Display::Flex
    );
    assert!(matches!(
        app.world().get::<Camera>(ui_camera).unwrap().clear_color,
        ClearColorConfig::Default
    ));

    // Resize window saat preset Rendah: texture ikut menyesuaikan
    // sesudah jeda rem resize (churn descriptor Vulkan Mali).
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .resolution = WindowResolution::new(800, 600);
    app.update();
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(2));
    app.update();
    {
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&handle).unwrap();
        // 400x300 dinaikkan ke minimum masuk akal 512x384.
        assert_eq!((image.width(), image.height()), (512, 384));
    }

    // Preset Sedang: resize se-aspek direm jeda minimum (churn
    // descriptor), ukuran texture belum berubah seketika.
    app.world_mut().resource_mut::<Settings>().graphics = GraphicsPreset::Medium;
    app.update();
    {
        let images = app.world().resource::<Assets<Image>>();
        let image = images.get(&handle).unwrap();
        assert_eq!((image.width(), image.height()), (512, 384));
    }
    assert!(matches!(
        app.world().get::<RenderTarget>(camera).unwrap(),
        RenderTarget::Image(_)
    ));
    assert_eq!(
        app.world().get::<Node>(preview).unwrap().display,
        Display::Flex
    );

    // Preset Tinggi: kamera 3D langsung ke window, preview disembunyikan.
    app.world_mut().resource_mut::<Settings>().graphics = GraphicsPreset::High;
    app.update();
    assert!(matches!(
        app.world().get::<RenderTarget>(camera).unwrap(),
        RenderTarget::Window(bevy::window::WindowRef::Primary)
    ));
    assert_eq!(
        app.world().get::<Node>(preview).unwrap().display,
        Display::None
    );
    assert!(matches!(
        app.world().get::<Camera>(ui_camera).unwrap().clear_color,
        ClearColorConfig::None
    ));
}
