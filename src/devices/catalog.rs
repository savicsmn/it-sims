//! Katalog 58 perangkat dari `assets/data/devices.ron`.
//!
//! Data ditanam saat kompilasi agar katalog selalu tersedia offline, termasuk
//! di APK. Nama file glTF tidak diubah: `models/{id}.gltf#Scene0`.

use bevy::prelude::Resource;
use serde::Deserialize;

const DEVICES_RON: &str = include_str!("../../assets/data/devices.ron");

/// Isi satu entri katalog.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceSpec {
    pub id: String,
    pub brand: String,
    pub model: String,
    pub tier: String,
    pub category: String,
    pub ports: u32,
    pub throughput_mbps: u32,
    pub max_clients: u32,
    pub pon_ports: u32,
    pub price: u32,
    pub power_watts: u32,
    pub features: Vec<String>,
}

impl DeviceSpec {
    /// Jalur aset untuk `AssetServer`.
    pub fn scene_path(&self) -> String {
        format!("models/{}.gltf#Scene0", self.id)
    }

    /// Label tampilan singkat; nama merek/model adalah nama properti fiktif.
    pub fn display_name(&self) -> String {
        format!("{} {}", self.brand, self.model)
    }

    pub fn has_feature(&self, feature: &str) -> bool {
        self.features.iter().any(|f| f == feature)
    }
}

/// Katalog lengkap 58 model, diurutkan sesuai data.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DeviceCatalog {
    pub devices: Vec<DeviceSpec>,
}

impl DeviceCatalog {
    /// Muat dari data tertanam. Gagal hanya bila data repo rusak (tertangkap tes).
    pub fn embedded() -> Result<Self, String> {
        ron::from_str(DEVICES_RON).map_err(|err| err.to_string())
    }

    /// Katalog untuk plugin; data dianggap konstan dan sudah diuji.
    pub fn load_or_panic() -> Self {
        Self::embedded().expect("assets/data/devices.ron harus valid")
    }

    pub fn get(&self, id: &str) -> Option<&DeviceSpec> {
        self.devices.iter().find(|spec| spec.id == id)
    }

    pub fn require(&self, id: &str) -> &DeviceSpec {
        self.get(id)
            .unwrap_or_else(|| panic!("katalog tidak punya perangkat {id}"))
    }

    pub fn len(&self) -> usize {
        self.devices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.devices.is_empty()
    }
}
