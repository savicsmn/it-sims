//! Input sentuh landscape dua tangan.
//!
//! - Zona kiri (x < 38% lebar, y > 35% tinggi): joystick gerak.
//! - Zona kanan (x >= 38% lebar, y 12%..68% tinggi): geser untuk lihat.

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;

use crate::states::{ActiveOverlay, GameState, ShiftPhase, gameplay_input_enabled};

/// Radius joystick penuh dalam piksel logis.
pub const JOYSTICK_RADIUS: f32 = 78.0;

/// State kontrol sentuh yang dibaca sistem gerak/lihat dan HUD joystick.
#[derive(Resource, Debug, Default, Clone)]
pub struct TouchControls {
    /// x = strafe (-1..1), y = maju (+1..1).
    pub move_vec: Vec2,
    /// Akumulasi delta geser lihat (piksel logis) sejak frame lalu.
    pub look_delta: Vec2,
    /// Offset knob joystick (-1..1) untuk visual HUD.
    pub knob: Vec2,
    pub joystick_active: bool,
    /// True setelah perangkat pernah mengirim event sentuh.
    pub used_touch: bool,
}

#[derive(Default)]
pub struct TouchState {
    move_id: Option<u64>,
    move_origin: Vec2,
    move_current: Vec2,
    look_id: Option<u64>,
    look_last: Vec2,
}

/// Baca event sentuh dan perbarui `TouchControls`.
#[allow(clippy::too_many_arguments)]
pub fn read_touch(
    window: Query<&Window>,
    mut touch_inputs: MessageReader<TouchInput>,
    state: Res<State<GameState>>,
    phase: Res<State<ShiftPhase>>,
    overlay: Res<ActiveOverlay>,
    edu: Res<crate::ui::education_screens::EduScreen>,
    mut controls: ResMut<TouchControls>,
    mut internal: Local<TouchState>,
) {
    controls.look_delta = Vec2::ZERO;
    // Sentuhan mini-game/edukasi tidak boleh ikut menggerakkan
    // joystick/lihat di belakang overlay.
    let enabled = gameplay_input_enabled(state.get(), phase.get(), &overlay) && !edu.is_open();

    let Ok(window) = window.single() else {
        touch_inputs.clear();
        return;
    };
    let width = window.width();
    let height = window.height();

    if !enabled {
        for _ in touch_inputs.read() {}
        internal.move_id = None;
        internal.look_id = None;
        controls.move_vec = Vec2::ZERO;
        controls.knob = Vec2::ZERO;
        controls.joystick_active = false;
        return;
    }

    for touch in touch_inputs.read() {
        controls.used_touch = true;
        let pos = touch.position;
        let left_zone = pos.x < width * 0.38 && pos.y > height * 0.35;
        let right_zone = pos.x >= width * 0.38 && pos.y > height * 0.12 && pos.y < height * 0.68;

        match touch.phase {
            TouchPhase::Started => {
                if left_zone && internal.move_id.is_none() {
                    internal.move_id = Some(touch.id);
                    internal.move_origin = pos;
                    internal.move_current = pos;
                } else if right_zone && internal.look_id.is_none() {
                    internal.look_id = Some(touch.id);
                    internal.look_last = pos;
                }
            }
            TouchPhase::Moved => {
                if internal.move_id == Some(touch.id) {
                    internal.move_current = pos;
                } else if internal.look_id == Some(touch.id) {
                    controls.look_delta += pos - internal.look_last;
                    internal.look_last = pos;
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if internal.move_id == Some(touch.id) {
                    internal.move_id = None;
                }
                if internal.look_id == Some(touch.id) {
                    internal.look_id = None;
                }
            }
        }
    }

    if let Some(_id) = internal.move_id {
        let delta = (internal.move_current - internal.move_origin) / JOYSTICK_RADIUS;
        let clamped = delta.clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
        controls.knob = clamped;
        controls.move_vec = Vec2::new(clamped.x, -clamped.y);
        controls.joystick_active = true;
    } else {
        controls.knob = Vec2::ZERO;
        controls.move_vec = Vec2::ZERO;
        controls.joystick_active = false;
    }
}
