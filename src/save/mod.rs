//! Sistem simpan progres lokal berversi (SPESIFIKASI-AI.md Bagian 14).

use bevy::prelude::*;

pub mod migrate;
pub mod model;
pub mod storage;

use model::SaveData;
use storage::{DataDir, save_slot};

/// Plugin simpan: menyiapkan direktori data aplikasi dan resource slot aktif.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DataDir::resolve())
            .init_resource::<ActiveGame>();
    }
}

/// Slot yang sedang dimainkan. `slot` 1-based, `None` bila belum memilih slot.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct ActiveSlot {
    pub slot: Option<usize>,
}

/// Karakter aktif yang sedang dimainkan beserta datanya.
#[derive(Resource, Debug, Default, Clone)]
pub struct ActiveGame {
    pub slot: Option<usize>,
    pub data: SaveData,
}

impl ActiveGame {
    /// Tandai karakter aktif, mis. setelah memuat slot atau membuat karakter baru.
    pub fn set(&mut self, slot: usize, data: SaveData) {
        self.slot = Some(slot);
        self.data = data;
    }

    /// True bila ada karakter aktif yang siap dimainkan.
    pub fn is_ready(&self) -> bool {
        self.slot.is_some()
    }

    /// Simpan karakter aktif ke slot-nya, perbarui cap waktu.
    pub fn save(&mut self, dir: &DataDir) -> Result<(), String> {
        let slot = self
            .slot
            .ok_or_else(|| "belum ada slot aktif".to_string())?;
        self.data.touch_saved_at();
        save_slot(&dir.0, slot, &self.data)
    }
}
