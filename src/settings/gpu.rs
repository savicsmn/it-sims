//! Deteksi kelas GPU Android (MediaTek/Mali, Snapdragon/Adreno,
//! PowerVR, lainnya) untuk memilih preset grafik aman otomatis.
//!
//! Logika murni dari nama adapter wgpu agar bisa diuji tanpa
//! perangkat: Mali-G52 (Helio G85, Oppo A58) dan Adreno kelas
//! bawah tidak boleh mulai di preset Sedang/Tinggi karena driver
//! Vulkan-nya rawan force close dan FPS sangat rendah.

use super::GraphicsPreset;

/// Kelas GPU hasil klasifikasi nama adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuClass {
    /// Mali kelas bawah: G31/G52/G57/G610 dan sekelasnya.
    MaliLow,
    /// Mali kelas menengah/atas.
    Mali,
    /// Adreno kelas bawah (<= 730 kecuali 720, mengikuti filter
    /// GPU preprocessing Bevy untuk driver Android bermasalah).
    AdrenoLow,
    /// Adreno kelas atas.
    Adreno,
    /// PowerVR (sebagian MediaTek/Dimensity lama).
    PowerVr,
    /// GPU lain / desktop / tidak dikenal.
    Other,
}

impl GpuClass {
    /// Preset awal aman untuk kelas GPU ini.
    pub const fn recommended_preset(self) -> GraphicsPreset {
        match self {
            Self::MaliLow | Self::AdrenoLow | Self::PowerVr => GraphicsPreset::Low,
            Self::Mali | Self::Adreno | Self::Other => GraphicsPreset::Medium,
        }
    }
}

/// Ambil angka model sesudah kata kunci, mis. "Mali-G52" -> 52,
/// "Adreno (TM) 642L" -> 642.
fn model_number(name: &str, keyword: &str) -> Option<u32> {
    let lower = name.to_ascii_lowercase();
    let pos = lower.find(&keyword.to_ascii_lowercase())? + keyword.len();
    let rest = &lower[pos..];
    let digits: String = rest
        .trim_start_matches(['-', ' ', '(', 't', 'm', ')'])
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

/// Klasifikasikan nama adapter wgpu, mis. "Mali-G52",
/// "Adreno (TM) 619", "PowerVR Rogue GE8320".
pub fn classify_gpu(adapter_name: &str) -> GpuClass {
    let lower = adapter_name.to_ascii_lowercase();
    if lower.contains("mali") {
        // G31/G52/G57/G610/G615: bandwidth dan driver Vulkan lemah.
        return match model_number(adapter_name, "mali-g") {
            Some(model) if model <= 615 => GpuClass::MaliLow,
            Some(_) => GpuClass::Mali,
            None => GpuClass::MaliLow,
        };
    }
    if lower.contains("adreno") {
        return match model_number(adapter_name, "adreno") {
            Some(model) if model != 720 && model <= 730 => GpuClass::AdrenoLow,
            Some(_) => GpuClass::Adreno,
            None => GpuClass::AdrenoLow,
        };
    }
    if lower.contains("powervr") || lower.contains("rogue") {
        return GpuClass::PowerVr;
    }
    GpuClass::Other
}
