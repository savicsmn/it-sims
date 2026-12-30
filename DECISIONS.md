# DECISIONS — IT SIMS

Catatan keputusan AI di luar hal yang sudah ditulis eksplisit di `SPESIFIKASI-AI.md`.
Jika dokumen spesifikasi berubah, entri di bawah ditinjau ulang.

## Milestone 0 — Persiapan repo & Codespace

- **Versi Bevy dikunci `=0.20.1`.** Diverifikasi 30 Des 2026 dengan `cargo search bevy`
  dan `cargo info bevy`; 0.20.1 adalah rilis stabil terbaru dan butuh Rust >= 1.97.1.
  `Cargo.lock` ikut di-commit.
- **Toolchain dikunci ke Rust 1.101.0** di `rust-toolchain.toml` (stable terverifikasi
  30 Des 2026, memenuhi syarat minimal 1.97.1). Komponen `rustfmt`, `clippy`, dan target
  `aarch64-linux-android` ikut dikunci.
- **Fitur Bevy untuk M0:** `default-features = false` dengan fitur `3d`, `ui`, `audio`,
  `android-game-activity`. Fitur lain ditambah hanya bila milestone membutuhkannya dan
  dicatat di sini agar ukuran APK tetap kecil.
- **Dependensi M0 minimal:** `serde`, `serde_json` untuk save berversi. Crate lain dari
  tabel stack (`thiserror`, `anyhow`, `rand`, `rand_chacha`) ditambahkan saat mulai
  dipakai di milestone terkait agar tidak ada dependensi menganggur.
- **Aset di `assets/models/`:** hanya 58 file `.gltf` + folder `textures/` yang disalin
  dari `assets-buatan/`. File `.obj/.mtl` cadangan tetap di `assets-buatan/` dan tidak
  diduplikasi agar repo/APK tidak membengkak. Nama file tidak diubah.
- **Android SDK dipasang ke `/opt/android-sdk`** oleh `scripts/setup.sh` (idempoten),
  berisi platform 35, build-tools 35.0.0, platform-tools, dan NDK 27.2.12479018.
  `SKIP_ANDROID=1` melewati bagian Android untuk CI cepat.
- **CI:** GitHub Actions menjalankan `scripts/setup.sh` (SKIP_ANDROID=1) lalu
  `scripts/test.sh` (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`).
- **Kerangka kode M0:** modul di `src/` dibuat sesuai struktur Bagian 4 dan masih berupa
  stub, kecuali fondasi kecil: `GameState`/`ShiftPhase`, `SaveData` versi 1 + migrasi
  penolakan versi tak dikenal, konstanta kurva XP, dan daftar 15 kode validasi jaringan.
  Belum ada gameplay yang diimplementasikan di M0.
- **Pembersih `scripts/build-apk.sh`:** sudah menyiapkan NDK dan memanggil `cargo-ndk`,
  tetapi proyek Gradle `android/` sengaja belum dibuat di M0 (bagian Milestone 1);
  script berhenti dengan pesan jelas bila `android/gradlew` belum ada.

## Keputusan pemilik yang belum final (jangan dikarang AI)

Dari `SPESIFIKASI-AI.md` Bagian 20, pakai default sementara berikut sampai pemilik memutuskan:

- Nama perusahaan fiktif final: default nama generik (ISP lokal, ISP kota menengah, carrier besar).
- Angka gaji persis: default mengikuti Bagian 9 (contoh Junior Rp150rb/shift game).
- Ekspor/impor save di v1.0: default opsional.
- Distribusi rilis: default APK langsung dulu (bukan Play Store).
- Cek merek "IT SIMS" dan seluruh merek plesetan wajib selesai dan disetujui pemilik
  sebelum rilis publik; catatan di `docs/cek-merek.md`.

## Konflik dokumen yang perlu diputuskan pemilik

- `prd.md` identik dengan `SPESIFIKASI-AI.md` kecuali Bagian 12/18/19: `prd.md` memakai
  **10 modul + 30 task** dari `NOC-KURIKULUM.md` dan `NOC-TASK-KURIKULUM.md`, sedangkan
  `SPESIFIKASI-AI.md` masih menyebut 11 modul. Untuk Milestone 4 nanti, default yang
  dipakai adalah 10 modul + 30 task karena selaras dengan file kurikulum yang ada.
