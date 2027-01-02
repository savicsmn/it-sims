//! Tangan orang pertama PSX (Drillimpact, CC0) menempel di kamera.
//!
//! Animasi bawaan aset: `relax` untuk idle, `grab.R` saat interaksi
//! perangkat/mini-game, dirangkai capai -> pegang -> colok/tarik ->
//! lepas dengan offset transform tangan. Tangan hanya terlihat saat shift;
//! di menu disembunyikan. Satu mesh 1.176 segitiga, tekstur 512.

use bevy::prelude::*;

use crate::states::{GameState, ShiftPhase};
use crate::ui::actions::{PendingAction, UiAction};

/// Indeks klip animasi di `tangan-psx.glb` (urutan ekspor aset).
const CLIP_GRAB_R: usize = 5;
const CLIP_RELAX: usize = 16;

/// Penanda entity akar tangan.
#[derive(Component)]
pub struct HandsRoot;

/// Fase rangkaian gerak tangan saat interaksi/mini-game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandPhase {
    Idle,
    Reach,
    Grab,
    Plug,
    Release,
}

/// Durasi total rangkaian capai-pegang-colok-lepas (detik).
pub const HAND_SEQUENCE_SECS: f32 = 1.15;

/// Pose tangan pada waktu `t` detik sejak rangkaian mulai:
/// (offset posisi dari pose idle, klip grab aktif). Murni, teruji.
/// Capai: tangan maju; pegang: diam di depan; colok: dorong lebih
/// jauh lalu tahan; lepas: mundur kembali idle.
pub fn hand_sequence_pose(t: f32) -> (Vec3, bool, HandPhase) {
    fn smooth(a: f32, b: f32, x: f32) -> f32 {
        let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    }
    if t < 0.0 || t >= HAND_SEQUENCE_SECS {
        return (Vec3::ZERO, false, HandPhase::Idle);
    }
    if t < 0.30 {
        let u = smooth(0.0, 0.30, t);
        (
            Vec3::new(0.03 * u, 0.05 * u, -0.16 * u),
            false,
            HandPhase::Reach,
        )
    } else if t < 0.55 {
        (Vec3::new(0.03, 0.05, -0.16), true, HandPhase::Grab)
    } else if t < 0.85 {
        let u = smooth(0.55, 0.75, t);
        (
            Vec3::new(0.03, 0.05 + 0.02 * u, -0.16 - 0.10 * u),
            true,
            HandPhase::Plug,
        )
    } else {
        let u = smooth(0.85, HAND_SEQUENCE_SECS, t);
        (
            Vec3::new(0.03 * (1.0 - u), 0.07 * (1.0 - u), -0.26 * (1.0 - u)),
            false,
            HandPhase::Release,
        )
    }
}

/// Pose idle tangan (posisi spawn awal).
pub const HANDS_IDLE_POS: Vec3 = Vec3::new(0.0, -1.02, -0.45);

/// State animasi tangan: waktu rangkaian gerak berjalan.
#[derive(Resource, Debug, Default)]
pub struct HandsState {
    sequence_t: Option<f32>,
    player_entity: Option<Entity>,
    relax_node: Option<AnimationNodeIndex>,
    grab_node: Option<AnimationNodeIndex>,
    playing_grab: bool,
}

/// Spawn tangan sebagai anak kamera pemain. Dipanggil WorldPlugin
/// setelah kamera dibuat.
pub fn spawn_hands(commands: &mut Commands, asset_server: &AssetServer, camera: Entity) {
    let _ = asset_server;
    let hands = commands
        .spawn((
            crate::world::merge::DeferredModel("models/tangan-psx.glb#Scene0".to_string()),
            // Model berpose di ruang karakter (y sekitar 1,2-1,65);
            // geser turun-mundur agar tangan masuk bingkai bawah kamera.
            Transform::from_translation(HANDS_IDLE_POS).with_scale(Vec3::splat(0.55)),
            HandsRoot,
            Visibility::Hidden,
        ))
        .id();
    commands.entity(camera).add_child(hands);
}

/// Pasang AnimationGraph ke AnimationPlayer bawaan scene tangan begitu
/// muncul, lalu mainkan idle relax.
fn setup_hands_animation(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut state: ResMut<HandsState>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    hands_roots: Query<Entity, With<HandsRoot>>,
    parents: Query<&ChildOf>,
) {
    for (entity, mut player) in &mut players {
        // Hanya AnimationPlayer di bawah HandsRoot.
        let mut current = entity;
        let mut under_hands = hands_roots.contains(entity);
        while !under_hands {
            match parents.get(current) {
                Ok(child_of) => {
                    current = child_of.parent();
                    under_hands = hands_roots.contains(current);
                }
                Err(_) => break,
            }
        }
        if !under_hands {
            continue;
        }
        let relax: Handle<AnimationClip> =
            asset_server.load(format!("models/tangan-psx.glb#Animation{CLIP_RELAX}"));
        let grab: Handle<AnimationClip> =
            asset_server.load(format!("models/tangan-psx.glb#Animation{CLIP_GRAB_R}"));
        let (graph, nodes) = AnimationGraph::from_clips([relax, grab]);
        let handle = graphs.add(graph);
        player.play(nodes[0]).repeat();
        commands
            .entity(entity)
            .try_insert(AnimationGraphHandle(handle));
        state.player_entity = Some(entity);
        state.relax_node = Some(nodes[0]);
        state.grab_node = Some(nodes[1]);
        state.playing_grab = false;
    }
}

/// Tampilkan tangan hanya saat shift berjalan; aksi Interaksi/
/// mini-game memicu rangkaian capai-pegang-colok-lepas, lalu idle.
fn update_hands(
    time: Res<Time>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    pending: Res<PendingAction>,
    mut hands: ResMut<HandsState>,
    mut roots: Query<(&mut Visibility, &mut Transform), With<HandsRoot>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let visible = *state.get() == GameState::Shift && *phase.get() == ShiftPhase::Working;
    if pending.has_interact_or_minigame() && visible {
        hands.sequence_t = Some(0.0);
    }
    if let Some(t) = hands.sequence_t {
        let next = t + time.delta_secs();
        hands.sequence_t = if next >= HAND_SEQUENCE_SECS {
            None
        } else {
            Some(next)
        };
    }
    let (offset, want_grab, _phase) = match hands.sequence_t {
        Some(t) => hand_sequence_pose(t),
        None => (Vec3::ZERO, false, HandPhase::Idle),
    };
    for (mut visibility, mut transform) in &mut roots {
        let want = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
        let pos = HANDS_IDLE_POS + offset;
        if transform.translation != pos {
            transform.translation = pos;
        }
    }
    if want_grab != hands.playing_grab
        && let (Some(entity), Some(relax), Some(grab)) =
            (hands.player_entity, hands.relax_node, hands.grab_node)
        && let Ok(mut player) = players.get_mut(entity)
    {
        if want_grab {
            player.play(grab);
        } else {
            player.play(relax).repeat();
        }
        hands.playing_grab = want_grab;
    }
}

pub struct HandsPlugin;

impl Plugin for HandsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HandsState>()
            .add_systems(Update, (setup_hands_animation, update_hands));
    }
}

// Aksi yang memicu pose grab, dicek tanpa mengambil antrean.
impl PendingAction {
    pub fn has_interact_or_minigame(&self) -> bool {
        self.peek_any(|action| {
            matches!(
                action,
                UiAction::Interact | UiAction::MinigameStep(_) | UiAction::MinigameOpen(_)
            )
        })
    }
}
