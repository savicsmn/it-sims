//! Uji alur shift end-to-end di Bevy (tanpa GPU/audio): briefing -> insiden DNS
//! -> config bebas lewat form -> shift selesai -> rekap -> hari berikutnya,
//! plus interaksi router dan simpan/muat slot.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bevy::audio::GlobalVolume;
use bevy::ecs::error::{FallbackErrorHandler, panic as panic_on_error};
use bevy::light::{DirectionalLightShadowMap, PointLightShadowMap};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use it_sims::config_ui::forms::{RouterForm, handle_form_actions};
use it_sims::devices::led::NetworkStatus;
use it_sims::i18n::{I18nPlugin, Lang};
use it_sims::incidents::{ActiveIncident, IncidentStatus, IncidentsPlugin};
use it_sims::network::NetworkPlugin;
use it_sims::network::model::RouterConfig;
use it_sims::player::interact::{DeviceTarget, InteractionState};
use it_sims::save::model::{CareerPath, SaveData};
use it_sims::save::storage::{DataDir, SlotLoad, read_slot};
use it_sims::save::{ActiveGame, SavePlugin};
use it_sims::settings::{Settings, SettingsPlugin};
use it_sims::shift::ShiftPlugin;
use it_sims::shift::clock::{SHIFT_SECONDS, ShiftClock};
use it_sims::states::{ActiveOverlay, GameState, ShiftPhase};
use it_sims::tutorial::TutorialState;
use it_sims::ui::actions::{PendingAction, UiAction};
use it_sims::ui::dialogs::{handle_interact_action, handle_phase_actions};
use it_sims::ui::hud::Toast;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("it-sims-loop-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn test_app(dir: &Path, slot: usize) -> App {
    let mut app = App::new();
    // Tampilkan nama sistem saat error agar kegagalan tes mudah dibaca.
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        I18nPlugin,
        SavePlugin,
        SettingsPlugin,
        NetworkPlugin,
        IncidentsPlugin,
        ShiftPlugin,
    ));
    app.insert_resource(FallbackErrorHandler(panic_on_error));
    // Resource grafis/audio yang biasanya dipasang DefaultPlugins.
    app.init_resource::<DirectionalLightShadowMap>();
    app.init_resource::<PointLightShadowMap>();
    app.init_resource::<GlobalVolume>();
    app.insert_resource(DataDir(dir.to_path_buf()));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<ActiveOverlay>();
    app.init_resource::<PendingAction>();
    app.init_resource::<RouterForm>();
    app.init_resource::<Toast>();
    app.init_resource::<TutorialState>();
    app.init_resource::<InteractionState>();
    app.init_resource::<NetworkStatus>();
    app.insert_resource(Time::<()>::default());
    app.add_systems(
        Update,
        (
            handle_phase_actions,
            handle_interact_action,
            handle_form_actions,
        ),
    );
    let mut data = SaveData::new_character("Raka", CareerPath::Noc, Lang::Id);
    data.tutorial_done = true;
    app.world_mut().resource_mut::<ActiveGame>().set(slot, data);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Shift);
    app.update();
    app.update();
    app
}

fn push(app: &mut App, action: UiAction) {
    app.world_mut().resource_mut::<PendingAction>().push(action);
    app.update();
    app.update();
}

/// Majukan waktu game per potongan 0,25 detik (batas `max_delta` Bevy).
fn step_time(app: &mut App, seconds: f32) {
    let step = 0.25_f32;
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f32(step),
    ));
    let steps = (seconds / step).ceil() as usize;
    for _ in 0..steps {
        app.update();
        if *app.world().resource::<State<ShiftPhase>>().get() == ShiftPhase::Recap {
            break;
        }
    }
    app.insert_resource(bevy::time::TimeUpdateStrategy::Automatic);
}

#[test]
fn full_shift_flow_resolves_dns_incident_and_recap() {
    let dir = temp_dir("full");
    let mut app = test_app(&dir, 1);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Briefing
    );

    // Mulai shift -> fase Working. M3: task pertama cek dashboard rutin,
    // insiden pertama hari pertama adalah DNS salah (spawn detik ke-20).
    push(&mut app, UiAction::ShiftStart);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Working
    );
    let incident = app.world().resource::<ActiveIncident>().clone();
    assert_eq!(incident.status, IncidentStatus::Active);
    assert_eq!(incident.definition_id.as_deref(), Some("check_dashboard"));
    // Buka peta/dashboard menyelesaikan task rutin pertama: XP 10 x1,5
    // bonus pertama kali = 15, reputasi +1.
    push(&mut app, UiAction::OpenMap);
    assert_eq!(app.world().resource::<ActiveGame>().data.xp, 15);
    assert_eq!(app.world().resource::<ActiveGame>().data.reputation, 71);
    push(&mut app, UiAction::CloseOverlay);
    // Majukan waktu sampai insiden DNS muncul.
    step_time(&mut app, 21.0);
    let incident = app.world().resource::<ActiveIncident>().clone();
    assert_eq!(incident.status, IncidentStatus::Active);
    assert_eq!(incident.definition_id.as_deref(), Some("dns_misconfig"));
    let router = app.world().resource::<RouterConfig>().clone();
    assert_ne!(router.dns, std::net::Ipv4Addr::new(10, 77, 3, 53));
    assert_eq!(
        *app.world().resource::<NetworkStatus>(),
        NetworkStatus::DnsFailure
    );

    // Dekati router -> tombol Interaksi membuka overlay form dengan config rusak.
    app.world_mut().resource_mut::<InteractionState>().target = Some(DeviceTarget::Router);
    push(&mut app, UiAction::Interact);
    assert_eq!(
        *app.world().resource::<ActiveOverlay>(),
        ActiveOverlay::RouterConfig
    );
    let form = app.world().resource::<RouterForm>();
    assert_eq!(form.dns, router.dns.to_string());
    assert_eq!(form.focus, it_sims::config_ui::forms::FormField::Lan);

    // Isi LAN bebas yang logis + DNS publik ISP lewat keypad (bukan template).
    push(&mut app, UiAction::FormFocusLan);
    push(&mut app, UiAction::FormClear);
    for ch in "172.16.44.1/24".chars() {
        push(&mut app, UiAction::FormKey(ch));
    }
    push(&mut app, UiAction::FormFocusDns);
    push(&mut app, UiAction::FormClear);
    for ch in "198.51.100.53".chars() {
        push(&mut app, UiAction::FormKey(ch));
    }

    // Tombol Uji: valid & simulasi sukses, belum menerapkan.
    push(&mut app, UiAction::FormTest);
    let form = app.world().resource::<RouterForm>();
    let fb = form.feedback.as_ref().expect("ada hasil uji");
    assert!(
        fb.entries.iter().all(|e| e.ok),
        "uji harus lolos: {:?}",
        fb.entries
    );
    assert_eq!(
        app.world().resource::<ActiveIncident>().status,
        IncidentStatus::Active
    );

    // Terapkan: insiden selesai, XP DNS 50 x1,5 = 75 (total 90),
    // reputasi +2 (total 73), jaringan sehat, autosave.
    push(&mut app, UiAction::FormApply);
    assert_eq!(
        app.world().resource::<ActiveIncident>().status,
        IncidentStatus::Resolved
    );
    assert_eq!(
        *app.world().resource::<NetworkStatus>(),
        NetworkStatus::Healthy
    );
    let game = app.world().resource::<ActiveGame>().clone();
    assert_eq!(game.data.xp, 90);
    assert_eq!(game.data.reputation, 73);
    assert!(game.data.resolved_today);
    assert_eq!(game.data.incidents_resolved, 1);
    let applied = app.world().resource::<RouterForm>();
    assert!(applied.applied);
    match read_slot(&dir, 1) {
        SlotLoad::Loaded(saved) => {
            assert_eq!(saved.xp, 90);
            assert_eq!(saved.reputation, 73);
            assert!(saved.resolved_today);
        }
        other => panic!("autosave harus ada di slot 1, dapat {other:?}"),
    }

    // Tutup overlay, habiskan waktu shift -> Recap dan gaji masuk.
    push(&mut app, UiAction::CloseOverlay);
    assert_eq!(
        *app.world().resource::<ActiveOverlay>(),
        ActiveOverlay::None
    );
    let elapsed = app.world().resource::<ShiftClock>().elapsed;
    step_time(&mut app, SHIFT_SECONDS - elapsed + 1.0);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Recap
    );
    let recap = app
        .world()
        .resource::<it_sims::shift::recap::LastRecap>()
        .clone();
    // Task lain yang tidak dikerjakan gagal SLA / belum selesai di akhir
    // shift; yang pasti: dashboard + DNS selesai (2), total rencana 8
    // task, XP shift 90, gaji Junior siang masuk.
    assert_eq!(recap.resolved, 2);
    assert!(recap.failed >= 1, "task terabaikan harus gagal: {recap:?}");
    assert_eq!(recap.total_tasks, 8);
    assert!(!recap.night);
    assert_eq!(recap.salary, 150_000);
    assert_eq!(recap.xp, 90);
    let game = app.world().resource::<ActiveGame>().clone();
    assert_eq!(game.data.money, 150_000);
    assert_eq!(game.data.shifts_worked, 1);

    // Hari berikutnya: day + 1, resolved_today reset, kembali Briefing, save valid.
    push(&mut app, UiAction::NextDay);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Briefing
    );
    let game = app.world().resource::<ActiveGame>().clone();
    assert_eq!(game.data.day, 2);
    assert!(!game.data.resolved_today);
    match read_slot(&dir, 1) {
        SlotLoad::Loaded(saved) => {
            assert_eq!(saved.day, 2);
            assert_eq!(saved.money, 150_000);
            assert!(saved.tutorial_done);
        }
        other => panic!("slot harus termuat, dapat {other:?}"),
    }
}

#[test]
fn wrong_dns_form_is_rejected_and_incident_stays_active() {
    let dir = temp_dir("wrong");
    let mut app = test_app(&dir, 2);
    push(&mut app, UiAction::ShiftStart);
    app.world_mut().resource_mut::<InteractionState>().target = Some(DeviceTarget::Router);
    push(&mut app, UiAction::Interact);

    // DNS yang tidak melayani resolusi (alamat privat di luar LAN) ditolak.
    push(&mut app, UiAction::FormFocusDns);
    push(&mut app, UiAction::FormClear);
    for ch in "10.99.0.53".chars() {
        push(&mut app, UiAction::FormKey(ch));
    }
    push(&mut app, UiAction::FormApply);

    assert_eq!(
        app.world().resource::<ActiveIncident>().status,
        IncidentStatus::Active
    );
    let form = app.world().resource::<RouterForm>();
    let fb = form.feedback.as_ref().expect("ada penjelasan mentor");
    assert!(fb.entries.iter().any(|e| !e.ok));
    assert!(!form.applied);
    let game = app.world().resource::<ActiveGame>();
    assert_eq!(game.data.xp, 0);
    assert_eq!(game.data.reputation, 70);
    assert_eq!(
        *app.world().resource::<NetworkStatus>(),
        NetworkStatus::DnsFailure
    );
}

#[test]
fn pause_saves_progress_and_resume_continues() {
    let dir = temp_dir("pause");
    let mut app = test_app(&dir, 3);
    push(&mut app, UiAction::ShiftStart);
    push(&mut app, UiAction::ShiftPause);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Paused
    );
    // Timer berhenti saat jeda.
    let before = app.world().resource::<ShiftClock>().elapsed;
    step_time(&mut app, 5.0);
    assert_eq!(app.world().resource::<ShiftClock>().elapsed, before);

    push(&mut app, UiAction::PauseSave);
    assert!(
        app.world().resource::<Toast>().message
            == app
                .world()
                .resource::<it_sims::i18n::Locale>()
                .t("pause.saved")
    );
    push(&mut app, UiAction::Resume);
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Working
    );
    // Simpan saat jeda tetap menulis slot yang benar.
    let _ = app.world().resource::<Settings>();
    match read_slot(&dir, 3) {
        SlotLoad::Loaded(saved) => assert_eq!(saved.name, "Raka"),
        other => panic!("slot 3 harus termuat, dapat {other:?}"),
    }
}

#[test]
fn tutorial_flow_sets_flag_and_resumes_from_pause() {
    use it_sims::tutorial::{TUTORIAL_PAGES, TutorialPlugin};

    let dir = temp_dir("tutorial");
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        I18nPlugin,
        SavePlugin,
        SettingsPlugin,
        NetworkPlugin,
        IncidentsPlugin,
        ShiftPlugin,
        TutorialPlugin,
    ));
    app.insert_resource(FallbackErrorHandler(panic_on_error));
    app.init_resource::<DirectionalLightShadowMap>();
    app.init_resource::<PointLightShadowMap>();
    app.init_resource::<GlobalVolume>();
    app.insert_resource(DataDir(dir.clone()));
    app.init_state::<GameState>();
    app.init_state::<ShiftPhase>();
    app.init_resource::<ActiveOverlay>();
    app.init_resource::<PendingAction>();
    app.init_resource::<RouterForm>();
    app.init_resource::<Toast>();
    app.init_resource::<InteractionState>();
    app.init_resource::<NetworkStatus>();
    app.add_systems(Update, handle_phase_actions);
    let mut data = SaveData::new_character("Sinta", CareerPath::Noc, Lang::Id);
    data.tutorial_done = false;
    app.world_mut().resource_mut::<ActiveGame>().set(4, data);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Tutorial);
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Tutorial
    );
    assert!(!app.world().resource::<ActiveGame>().data.tutorial_done);

    // Lewati tutorial -> flag tersimpan, masuk Shift fase Briefing.
    push(&mut app, UiAction::TutorialSkip);
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Shift
    );
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Briefing
    );
    assert!(app.world().resource::<ActiveGame>().data.tutorial_done);
    match read_slot(&dir, 4) {
        SlotLoad::Loaded(saved) => assert!(saved.tutorial_done),
        other => panic!("slot 4 harus termuat, dapat {other:?}"),
    }

    // Mulai shift, buka tutorial ulang dari jeda, lalu selesaikan semua halaman.
    push(&mut app, UiAction::ShiftStart);
    push(&mut app, UiAction::ShiftPause);
    push(&mut app, UiAction::PauseTutorial);
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Tutorial
    );
    assert_eq!(app.world().resource::<TutorialState>().page, 0);
    for _ in 0..TUTORIAL_PAGES {
        push(&mut app, UiAction::TutorialNext);
    }
    // Kembali ke Shift dan fase Paused (bukan mulai shift baru).
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::Shift
    );
    assert_eq!(
        *app.world().resource::<State<ShiftPhase>>().get(),
        ShiftPhase::Paused
    );
    assert!(!app.world().resource::<TutorialState>().from_pause);
}

#[test]
fn ui_activate_observer_queues_action() {
    use bevy::ui_widgets::Activate;
    use it_sims::ui::theme::{button_i18n, on_activate};

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, I18nPlugin));
    app.init_resource::<PendingAction>();
    app.add_observer(on_activate);
    let entity = app
        .world_mut()
        .spawn(button_i18n(UiAction::GoSlotSelect, "menu.play", 320.0))
        .id();
    app.world_mut().trigger(Activate { entity });
    app.update();
    app.world_mut().trigger(Activate { entity });
    let actions = app
        .world_mut()
        .resource_mut::<PendingAction>()
        .take_where(|_| true);
    assert_eq!(
        actions,
        vec![UiAction::GoSlotSelect, UiAction::GoSlotSelect]
    );
}
