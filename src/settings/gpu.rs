//! Deteksi kelas GPU Android (MediaTek/Mali, Snapdragon/Adreno,
//! Samsung Exynos/Xclipse, PowerVR, lainnya) untuk memilih preset
//! grafik aman otomatis.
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
    /// Samsung Xclipse (Exynos 2200 ke atas, RDNA).
    Xclipse,
    /// GPU lain / desktop / tidak dikenal.
    Other,
}

impl GpuClass {
    /// Preset awal aman untuk kelas GPU ini.
    pub const fn recommended_preset(self) -> GraphicsPreset {
        match self {
            Self::MaliLow | Self::AdrenoLow | Self::PowerVr => GraphicsPreset::Low,
            Self::Mali | Self::Adreno | Self::Xclipse | Self::Other => GraphicsPreset::Medium,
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
    if lower.contains("xclipse") {
        // Exynos 2200+ (Xclipse 920/930/940): kelas menengah-atas.
        return GpuClass::Xclipse;
    }
    if lower.contains("immortalis") {
        // Mali-Immortalis-G715 ke atas: flagship MediaTek.
        return GpuClass::Mali;
    }
    if lower.contains("mali") {
        // Kelas bawah persis: G31/G51/G52/G57/G610/G615 (Helio G85 dan
        // sekelasnya) bandwidth dan driver Vulkan-nya lemah.
        // G68/G76/G77/G78/G710 ke atas kelas menengah, jangan
        // dihukum preset Rendah hanya karena angkanya kecil.
        return match model_number(adapter_name, "mali-g") {
            Some(31 | 51 | 52 | 57 | 610 | 615) => GpuClass::MaliLow,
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
