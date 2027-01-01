//! Gerak dan lihat orang pertama: sentuh dua tangan dan keyboard + mouse.

use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::player::touch::TouchControls;
use crate::settings::Settings;
use crate::states::{ActiveOverlay, GameState, ShiftPhase, gameplay_input_enabled};
use crate::ui::actions::{PendingAction, UiAction};
use crate::world::noc_room::{
    Aabb2, PLAYER_RADIUS, PLAYER_START, ROOM_HALF_D, ROOM_HALF_W, room_colliders,
};

/// Yaw/pitch pemain pada kamera.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Player {
    pub yaw: f32,
    pub pitch: f32,
}

pub const WALK_SPEED: f32 = 2.2;
pub const SPRINT_SPEED: f32 = 3.6;
const MOUSE_SENS: f32 = 0.0022;
const TOUCH_SENS: f32 = 0.0042;
const PITCH_LIMIT: f32 = 1.32;

/// Kunci/lepas kursor mouse di desktop sesuai mode input.
pub fn update_cursor_grab(
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let enabled = gameplay_input_enabled(state.get(), phase.get(), &overlay);
    let Ok(mut options) = cursor.single_mut() else {
        return;
    };
    let want_grab = enabled && !cfg!(target_os = "android");
    let want_mode = if want_grab {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if options.grab_mode != want_mode {
        options.grab_mode = want_mode;
    }
    if options.visible == want_grab {
        options.visible = !want_grab;
    }
}

/// Lihat dengan mouse dan sentuh.
#[allow(clippy::too_many_arguments)]
pub fn look_system(
    mut motion: MessageReader<MouseMotion>,
    settings: Res<Settings>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    edu: Res<crate::ui::education_screens::EduScreen>,
    touch: Res<TouchControls>,
    mut player: Query<(&mut Player, &mut Transform)>,
) {
    let enabled = gameplay_input_enabled(state.get(), phase.get(), &overlay) && !edu.is_open();
    let mut mouse_delta = Vec2::ZERO;
    for event in motion.read() {
        mouse_delta += event.delta;
    }
    if !enabled {
        return;
    }
    let Ok((mut look, mut transform)) = player.single_mut() else {
        return;
    };
    let sens = settings.sensitivity.clamp(0.2, 2.5);
    if !cfg!(target_os = "android") {
        look.yaw -= mouse_delta.x * MOUSE_SENS * sens;
        look.pitch -= mouse_delta.y * MOUSE_SENS * sens;
    }
    look.yaw -= touch.look_delta.x * TOUCH_SENS * sens;
    look.pitch -= touch.look_delta.y * TOUCH_SENS * sens;
    look.pitch = look.pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT);
    let rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
    let translation = transform.translation;
    *transform = Transform::from_translation(translation).with_rotation(rotation);
}

fn push_out_of_aabbs(pos: &mut Vec3, colliders: &[Aabb2]) {
    for c in colliders {
        if !c.intersects_circle(Vec2::new(pos.x, pos.z), PLAYER_RADIUS) {
            continue;
        }
        let dx = pos.x - c.center.x;
        let dz = pos.z - c.center.y;
        let overlap_x = c.half.x + PLAYER_RADIUS - dx.abs();
        let overlap_z = c.half.y + PLAYER_RADIUS - dz.abs();
        if overlap_x < overlap_z {
            pos.x += if dx >= 0.0 { overlap_x } else { -overlap_x };
        } else {
            pos.z += if dz >= 0.0 { overlap_z } else { -overlap_z };
        }
    }
}

/// Gerak pemain dengan tabrakan AABB sederhana, tanpa lompat.
#[allow(clippy::too_many_arguments)]
pub fn movement_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    keys_pressed: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    touch: Res<TouchControls>,
    interaction: Res<crate::player::interact::InteractionState>,
    edu: Res<crate::ui::education_screens::EduScreen>,
    active: Res<crate::save::ActiveGame>,
    mut pending: ResMut<PendingAction>,
    mut player: Query<(&Player, &mut Transform)>,
) {
    let enabled = gameplay_input_enabled(state.get(), phase.get(), &overlay) && !edu.is_open();
    if !enabled {
        return;
    }
    let Ok((look, mut transform)) = player.single_mut() else {
        return;
    };

    // Interaksi lewat tombol E di desktop.
    if keys_pressed.just_pressed(KeyCode::KeyE) && interaction.in_range() {
        pending.push(UiAction::Interact);
    }
    let mut forward_input = touch.move_vec.y;
    let mut strafe_input = touch.move_vec.x;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward_input += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward_input -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        strafe_input += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        strafe_input -= 1.0;
    }
    let input = Vec2::new(strafe_input, forward_input);
    if input.length_squared() < 1e-6 {
        return;
    }
    let input = input.normalize();
    let sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let speed = if sprinting { SPRINT_SPEED } else { WALK_SPEED };

    // Arah horizontal dari yaw.
    let forward = Vec3::new(-look.yaw.sin(), 0.0, -look.yaw.cos());
    let right = Vec3::new(look.yaw.cos(), 0.0, -look.yaw.sin());

    let delta = (forward * input.y + right * input.x) * speed * time.delta_secs();
    let mut pos = transform.translation;
    pos.y = crate::world::noc_room::EYE_HEIGHT;

    // Gerak per sumbu agar bisa meluncur di dinding.
    // Collider mengikuti ruangan jalur karakter (M6).
    let colliders = if active.data.path == crate::save::model::CareerPath::OfficeIt {
        crate::world::office_room::office_colliders()
    } else {
        // Collider rack mengikuti penempatan bebas di save.
        let mut colliders = room_colliders();
        colliders.retain(|c| !(c.center.x > 1.0 && c.center.y < 0.4 && c.half.x > 0.4));
        for place in crate::career::racks::placements(&active.data) {
            let rotated = place.yaw_deg.abs() % 180.0 > 45.0;
            colliders.push(Aabb2::new(
                place.x,
                place.z,
                if rotated { 0.42 } else { 0.44 },
                if rotated { 0.44 } else { 0.50 },
            ));
        }
        colliders
    };
    let limit_x = ROOM_HALF_W - PLAYER_RADIUS - 0.05;
    let limit_z = ROOM_HALF_D - PLAYER_RADIUS - 0.05;

    let mut test_x = pos;
    test_x.x = (test_x.x + delta.x).clamp(-limit_x, limit_x);
    if !colliders
        .iter()
        .any(|c| c.intersects_circle(Vec2::new(test_x.x, test_x.z), PLAYER_RADIUS))
    {
        pos.x = test_x.x;
    }

    let mut test_z = pos;
    test_z.z = (test_z.z + delta.z).clamp(-limit_z, limit_z);
    if !colliders
        .iter()
        .any(|c| c.intersects_circle(Vec2::new(test_z.x, test_z.z), PLAYER_RADIUS))
    {
        pos.z = test_z.z;
    }

    push_out_of_aabbs(&mut pos, &colliders);
    pos.x = pos.x.clamp(-limit_x, limit_x);
    pos.z = pos.z.clamp(-limit_z, limit_z);
    pos.y = crate::world::noc_room::EYE_HEIGHT;
    transform.translation = pos;
}

/// Tombol Esc: tutup overlay, buka jeda, atau lanjut dari jeda.
pub fn escape_system(
    keys_pressed: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    mut pending: ResMut<PendingAction>,
) {
    if !keys_pressed.just_pressed(KeyCode::Escape) {
        return;
    }
    if *state.get() != GameState::Shift {
        return;
    }
    if *overlay != ActiveOverlay::None {
        pending.push(UiAction::CloseOverlay);
    } else if *phase.get() == ShiftPhase::Working {
        pending.push(UiAction::ShiftPause);
    } else if *phase.get() == ShiftPhase::Paused {
        pending.push(UiAction::Resume);
    }
}

/// Reset posisi pemain ke titik awal ruangan, hanya saat shift
/// baru dimulai dari briefing. Dulu OnEnter(Working) juga jalan
/// saat resume dari jeda, pemain terlempar balik ke titik awal.
pub fn reset_player_on_shift_start(
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    mut previous: Local<Option<(GameState, ShiftPhase)>>,
    mut player: Query<(&mut Player, &mut Transform)>,
) {
    let current = (*state.get(), *phase.get());
    let entered_working =
        current == (GameState::Shift, ShiftPhase::Working) && *previous != Some(current);
    let from_briefing = matches!(
        *previous,
        None | Some((_, ShiftPhase::Briefing)) | Some((GameState::Tutorial, _))
    );
    *previous = Some(current);
    if !entered_working || !from_briefing {
        return;
    }
    reset_player(&mut player);
}

fn reset_player(player: &mut Query<(&mut Player, &mut Transform)>) {
    if let Ok((mut look, mut transform)) = player.single_mut() {
        look.yaw = 0.0;
        look.pitch = 0.0;
        *transform = Transform::from_translation(PLAYER_START).looking_to(Vec3::NEG_Z, Vec3::Y);
    }
}
