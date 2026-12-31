//! Suara efek lengkap (M7): efek saja, tanpa musik, tanpa file aset.
//!
//! Tiap efek disintesis deterministik menjadi WAV PCM16 mono 22.050 Hz di
//! memori saat startup lalu didaftarkan sebagai `AudioSource` Bevy.
//! Volume mengikuti pengaturan lewat `GlobalVolume`. Pemicu: klik tombol
//! (observer Activate), transisi status insiden, hasil form config, dan
//! perubahan fase shift — semuanya event/transisi, bukan polling bunyi.

use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::config_ui::forms::RouterForm;
use crate::incidents::{ActiveIncident, IncidentStatus};
use crate::states::ShiftPhase;

/// Semua suara efek game. Tidak ada musik latar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    Click,
    Confirm,
    Back,
    Alert,
    Success,
    Fail,
    ConfigOk,
    ConfigError,
    Xp,
    Save,
}

impl Sfx {
    pub const ALL: [Sfx; 10] = [
        Sfx::Click,
        Sfx::Confirm,
        Sfx::Back,
        Sfx::Alert,
        Sfx::Success,
        Sfx::Fail,
        Sfx::ConfigOk,
        Sfx::ConfigError,
        Sfx::Xp,
        Sfx::Save,
    ];

    /// (frekuensi awal Hz, frekuensi akhir Hz, durasi detik, amplitudo).
    pub const fn spec(self) -> (f32, f32, f32, f32) {
        match self {
            Sfx::Click => (880.0, 660.0, 0.06, 0.35),
            Sfx::Confirm => (660.0, 990.0, 0.14, 0.40),
            Sfx::Back => (520.0, 380.0, 0.10, 0.32),
            Sfx::Alert => (1180.0, 1180.0, 0.22, 0.42),
            Sfx::Success => (784.0, 1175.0, 0.24, 0.42),
            Sfx::Fail => (330.0, 196.0, 0.30, 0.40),
            Sfx::ConfigOk => (988.0, 1319.0, 0.16, 0.38),
            Sfx::ConfigError => (262.0, 220.0, 0.20, 0.38),
            Sfx::Xp => (1047.0, 1568.0, 0.18, 0.36),
            Sfx::Save => (587.0, 880.0, 0.12, 0.34),
        }
    }
}

pub const SAMPLE_RATE: u32 = 22_050;

/// Sintesis WAV PCM16 mono untuk satu efek (deterministik, teruji).
/// Envelope decay eksponensial agar tidak klik kasar di ujung.
pub fn synth_wav(sfx: Sfx) -> Vec<u8> {
    let (f0, f1, secs, amp) = sfx.spec();
    let samples = (SAMPLE_RATE as f32 * secs) as usize;
    let data_len = (samples * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // ukuran chunk fmt
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits/sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    let mut phase = 0.0f32;
    for i in 0..samples {
        let t = i as f32 / samples.max(1) as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SAMPLE_RATE as f32;
        // Alert berdenyut dua kali agar beda dari bunyi sukses.
        let pulse = if sfx == Sfx::Alert && (t * 4.0) as i32 % 2 == 1 {
            0.25
        } else {
            1.0
        };
        let env = (-3.0 * t).exp() * pulse;
        let value = (phase.sin() * amp * env * i16::MAX as f32) as i16;
        out.extend_from_slice(&value.to_le_bytes());
    }
    out
}

/// Antrean efek yang menunggu dimainkan sistem audio.
#[derive(Resource, Debug, Default, Clone)]
pub struct SfxQueue {
    queue: Vec<Sfx>,
}

impl SfxQueue {
    pub fn push(&mut self, sfx: Sfx) {
        // Batasi antrean agar klik beruntun tidak menumpuk bunyi.
        if self.queue.len() < 8 {
            self.queue.push(sfx);
        }
    }

    pub fn drain(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.queue)
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

/// Handle AudioSource terdaftar untuk tiap efek.
#[derive(Resource, Debug, Default, Clone)]
pub struct SfxBank {
    handles: Vec<(Sfx, Handle<AudioSource>)>,
}

impl SfxBank {
    pub fn get(&self, sfx: Sfx) -> Option<Handle<AudioSource>> {
        self.handles
            .iter()
            .find(|(kind, _)| *kind == sfx)
            .map(|(_, handle)| handle.clone())
    }

    pub fn registered(&self) -> usize {
        self.handles.len()
    }
}

fn register_sfx(mut bank: ResMut<SfxBank>, mut sources: ResMut<Assets<AudioSource>>) {
    if bank.registered() == Sfx::ALL.len() {
        return;
    }
    bank.handles = Sfx::ALL
        .iter()
        .map(|sfx| {
            (
                *sfx,
                sources.add(AudioSource {
                    bytes: synth_wav(*sfx).into(),
                }),
            )
        })
        .collect();
}

fn play_queued(
    mut commands: Commands,
    mut queue: ResMut<SfxQueue>,
    bank: Res<SfxBank>,
    settings: Res<crate::settings::Settings>,
) {
    if queue.is_empty() || settings.effective_volume() <= 0.0 {
        queue.drain();
        return;
    }
    for sfx in queue.drain() {
        if let Some(handle) = bank.get(sfx) {
            commands.spawn((AudioPlayer(handle), PlaybackSettings::DESPAWN));
        }
    }
}

/// Klik tombol apa pun berbunyi Click (observer global Activate).
fn click_on_activate(_activate: On<Activate>, mut queue: ResMut<SfxQueue>) {
    queue.push(Sfx::Click);
}

/// Transisi status insiden -> Alert/Success/Fail (+Xp saat selesai).
fn watch_incident(
    incident: Option<Res<ActiveIncident>>,
    mut queue: ResMut<SfxQueue>,
    mut last: Local<Option<IncidentStatus>>,
) {
    let Some(incident) = incident else { return };
    let status = incident.status;
    if *last == Some(status) {
        return;
    }
    let first = last.is_none();
    *last = Some(status);
    if first {
        return;
    }
    match status {
        IncidentStatus::Active => queue.push(Sfx::Alert),
        IncidentStatus::Resolved => {
            queue.push(Sfx::Success);
            queue.push(Sfx::Xp);
        }
        IncidentStatus::Failed => queue.push(Sfx::Fail),
        IncidentStatus::Inactive => {}
    }
}

/// Hasil form config: applied -> ConfigOk; feedback berisi error -> ConfigError.
fn watch_form(
    form: Option<Res<RouterForm>>,
    mut queue: ResMut<SfxQueue>,
    mut last: Local<Option<String>>,
) {
    let Some(form) = form else { return };
    let sig = match &form.feedback {
        Some(feedback) => format!(
            "{}:{}:{}",
            form.applied,
            feedback.entries.len(),
            feedback.entries.iter().filter(|e| !e.ok).count()
        ),
        None => String::new(),
    };
    if *last == Some(sig.clone()) {
        return;
    }
    let first = last.is_none();
    *last = Some(sig);
    if first || form.feedback.is_none() {
        return;
    }
    if form.applied {
        queue.push(Sfx::ConfigOk);
    } else if form
        .feedback
        .as_ref()
        .is_some_and(|f| f.entries.iter().any(|e| !e.ok))
    {
        queue.push(Sfx::ConfigError);
    }
}

/// Perubahan fase shift: mulai -> Confirm, jeda/rekap -> Back/Save.
fn watch_phase(
    phase: Option<Res<State<ShiftPhase>>>,
    mut queue: ResMut<SfxQueue>,
    mut last: Local<Option<ShiftPhase>>,
) {
    let Some(phase) = phase else { return };
    let current = *phase.get();
    if *last == Some(current) {
        return;
    }
    let first = last.is_none();
    *last = Some(current);
    if first {
        return;
    }
    match current {
        ShiftPhase::Working => queue.push(Sfx::Confirm),
        ShiftPhase::Paused => queue.push(Sfx::Back),
        ShiftPhase::Recap => queue.push(Sfx::Save),
        ShiftPhase::Briefing => {}
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SfxQueue>()
            .init_resource::<SfxBank>()
            .add_observer(click_on_activate)
            .add_systems(Startup, register_sfx)
            .add_systems(
                Update,
                (watch_incident, watch_form, watch_phase, play_queued).chain(),
            );
    }
}
