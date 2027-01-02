//! Lokasi dan IO file save.
//!
//! Slot disimpan sebagai `slot1.json`..`slot5.json` di direktori data aplikasi:
//! Android memakai `internal_data_path()/it-sims`, desktop memakai
//! `$IT_SIMS_DATA_DIR`, `$XDG_DATA_HOME/it-sims`, atau `~/.local/share/it-sims`.
//! Save yang rusak atau gagal dimigrasi dicadangkan ke `slotN.json.bak`.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use bevy::prelude::Resource;
use serde_json::Value;

use super::migrate::{MigrateError, migrate_value};
use super::model::{MAX_SLOTS, SaveData};
use crate::settings::Settings;

/// Direktori data aplikasi. Ditentukan sekali saat plugin dibangun.
#[derive(Resource, Debug, Clone)]
pub struct DataDir(pub PathBuf);

impl DataDir {
    pub fn resolve() -> Self {
        if let Ok(custom) = std::env::var("IT_SIMS_DATA_DIR")
            && !custom.trim().is_empty()
        {
            return Self(PathBuf::from(custom));
        }

        #[cfg(target_os = "android")]
        {
            if let Some(app) = bevy::android::ANDROID_APP.get() {
                if let Some(path) = app.internal_data_path() {
                    return Self(path.join("it-sims"));
                }
            }
        }

        if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
            && !xdg.trim().is_empty()
        {
            return Self(PathBuf::from(xdg).join("it-sims"));
        }
        if let Ok(home) = std::env::var("HOME")
            && !home.trim().is_empty()
        {
            return Self(PathBuf::from(home).join(".local/share/it-sims"));
        }
        Self(PathBuf::from("it-sims-data"))
    }
}

/// Batas ukuran file save/settings yang mau dibaca. Save sah
/// jauh di bawah ini; file raksasa rusak/sengaja tidak boleh
/// membuat startup OOM saat dibaca utuh.
pub const MAX_SAVE_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_LOG_FILE_BYTES: u64 = 64 * 1024;

fn read_text_capped(path: &Path, max_bytes: u64) -> std::io::Result<String> {
    let file = fs::File::open(path)?;
    if file.metadata()?.len() > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "file terlalu besar",
        ));
    }
    let mut raw = String::new();
    file.take(max_bytes + 1).read_to_string(&mut raw)?;
    if raw.len() as u64 > max_bytes {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "file terlalu besar",
        ));
    }
    Ok(raw)
}

/// Hasil membaca satu slot.
#[derive(Debug, Clone)]
pub enum SlotLoad {
    Empty,
    Loaded(Box<SaveData>),
    Broken {
        message: String,
        backup: Option<PathBuf>,
    },
}

/// Jalur file slot (1-based). Mengembalikan None bila nomor slot di luar 1..=5.
pub fn slot_path(dir: &Path, slot: usize) -> Option<PathBuf> {
    if (1..=MAX_SLOTS).contains(&slot) {
        Some(dir.join(format!("slot{slot}.json")))
    } else {
        None
    }
}

fn migrate_error_message(err: &MigrateError) -> String {
    match err {
        MigrateError::UnsupportedVersion(v) => {
            format!("versi save {v} tidak didukung aplikasi ini")
        }
        MigrateError::InvalidFormat(msg) => format!("format save tidak valid: {msg}"),
    }
}

fn backup_broken(path: &Path) -> Option<PathBuf> {
    // fs::copy streaming: file rusak raksasa tetap ter-backup
    // tanpa dimuat ke RAM.
    let backup = path.with_extension("json.bak");
    match fs::copy(path, &backup) {
        Ok(_) => Some(backup),
        Err(err) => {
            eprintln!("backup file rusak {} gagal: {err}", path.display());
            None
        }
    }
}

/// Baca satu slot tanpa pernah menghapus data lama.
pub fn read_slot(dir: &Path, slot: usize) -> SlotLoad {
    let Some(path) = slot_path(dir, slot) else {
        return SlotLoad::Broken {
            message: format!("nomor slot {slot} tidak valid"),
            backup: None,
        };
    };

    let raw = match read_text_capped(&path, MAX_SAVE_FILE_BYTES) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return SlotLoad::Empty,
        Err(err) => {
            return SlotLoad::Broken {
                message: format!("gagal membaca file: {err}"),
                backup: backup_broken(&path),
            };
        }
    };

    let value: Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(err) => {
            return SlotLoad::Broken {
                message: format!("JSON rusak: {err}"),
                backup: backup_broken(&path),
            };
        }
    };

    match migrate_value(value) {
        Ok(data) => SlotLoad::Loaded(Box::new(data)),
        Err(err) => SlotLoad::Broken {
            message: migrate_error_message(&err),
            backup: backup_broken(&path),
        },
    }
}

/// Daftar semua slot 1..=5 untuk layar pilih slot.
pub fn list_slots(dir: &Path) -> Vec<(usize, SlotLoad)> {
    (1..=MAX_SLOTS)
        .map(|slot| (slot, read_slot(dir, slot)))
        .collect()
}

/// Tulis save secara atomik (tulis file sementara lalu rename).
pub fn save_slot(dir: &Path, slot: usize, data: &SaveData) -> Result<(), String> {
    let path = slot_path(dir, slot).ok_or_else(|| format!("nomor slot {slot} tidak valid"))?;
    fs::create_dir_all(dir).map_err(|err| format!("gagal membuat folder data: {err}"))?;

    let json = serde_json::to_string_pretty(data)
        .map_err(|err| format!("gagal serialisasi save: {err}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|err| format!("gagal menulis save sementara: {err}"))?;
    fs::rename(&tmp, &path).map_err(|err| format!("gagal memindahkan save: {err}"))?;
    Ok(())
}

fn settings_path(dir: &Path) -> PathBuf {
    dir.join("settings.json")
}

/// Muat pengaturan global; None bila belum ada atau rusak.
pub fn load_settings(dir: &DataDir) -> Option<Settings> {
    let path = settings_path(&dir.0);
    let raw = match read_text_capped(&path, MAX_SAVE_FILE_BYTES) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return None,
        Err(err) => {
            eprintln!("settings.json gagal dibaca: {err}");
            let _ = backup_broken(&path);
            return None;
        }
    };
    match serde_json::from_str(&raw) {
        Ok(settings) => Some(settings),
        Err(err) => {
            eprintln!("settings.json rusak, memakai default: {err}");
            let _ = backup_broken(&path);
            None
        }
    }
}

/// Simpan pengaturan global secara atomik.
pub fn save_settings(dir: &DataDir, settings: &Settings) -> Result<(), String> {
    fs::create_dir_all(&dir.0).map_err(|err| format!("gagal membuat folder data: {err}"))?;
    let json = serde_json::to_string_pretty(settings)
        .map_err(|err| format!("gagal serialisasi pengaturan: {err}"))?;
    let path = settings_path(&dir.0);
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|err| format!("gagal menulis pengaturan: {err}"))?;
    fs::rename(&tmp, &path).map_err(|err| format!("gagal memindahkan pengaturan: {err}"))?;
    Ok(())
}

/// Penanda sesi berjalan untuk pemutus crash-loop: ditulis saat
/// startup dan saat masuk shift, dihapus sesudah sesi stabil.
/// Bila file ini masih ada di startup berikutnya, sesi sebelumnya
/// berakhir tidak bersih (force close/OOM/driver), jadi game
/// masuk mode aman preset Rendah alih-alih mengulang crash yang sama.
fn startup_guard_path(dir: &Path) -> PathBuf {
    dir.join("startup-guard.txt")
}

/// True bila sesi sebelumnya tidak sempat menghapus penanda stabil.
pub fn previous_run_unclean(dir: &DataDir) -> bool {
    startup_guard_path(&dir.0).exists()
}

/// Tulis penanda sesi berjalan. Kegagalan IO tidak boleh crash.
pub fn arm_startup_guard(dir: &DataDir) {
    if fs::create_dir_all(&dir.0).is_ok() {
        let _ = fs::write(startup_guard_path(&dir.0), "berjalan\n");
    }
}

/// Hapus penanda sesudah sesi terbukti stabil.
pub fn clear_startup_guard(dir: &DataDir) {
    let _ = fs::remove_file(startup_guard_path(&dir.0));
}

/// Catat panic terakhir ke file agar bisa dibaca di startup
/// berikutnya tanpa adb/logcat. Kegagalan IO diabaikan.
pub fn write_crash_log(dir: &Path, message: &str) {
    if fs::create_dir_all(dir).is_ok() {
        let _ = fs::write(dir.join("crash-log.txt"), message);
    }
}

/// Breadcrumb tahap terakhir sebelum crash (mis. model yang sedang
/// digabung). Ditulis sebelum operasi berisiko agar force close
/// tanpa panic (OOM/driver) tetap meninggalkan jejak tahapnya.
pub fn write_breadcrumb(dir: &Path, message: &str) {
    if fs::create_dir_all(dir).is_ok() {
        let _ = fs::write(dir.join("breadcrumb.txt"), message);
    }
}

/// Breadcrumb terakhir sesi sebelumnya, bila ada.
pub fn read_breadcrumb(dir: &DataDir) -> Option<String> {
    let raw = read_text_capped(&dir.0.join("breadcrumb.txt"), MAX_LOG_FILE_BYTES).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Isi log panic sesi sebelumnya, bila ada dan tidak kosong.
pub fn read_crash_log(dir: &DataDir) -> Option<String> {
    let raw = read_text_capped(&dir.0.join("crash-log.txt"), MAX_LOG_FILE_BYTES).ok()?;
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}
