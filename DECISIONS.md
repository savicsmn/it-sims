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

## Milestone 1 — Fondasi gameplay & APK debug

- **Save naik ke versi 2.** Field baru: `tutorial_done`, `resolved_today`, `language`,
  `saved_at`, `shifts_worked`, `incidents_resolved`. Migrasi v1→v2 memetakan rank
  `"Junior NOC"`→`"junior_noc"` dan company kosong/`"ISP Lokal"`→`"local_isp"`.
  Lima slot `slotN.json`; simpan atomik lewat `.tmp` lalu rename; file rusak/versi tak
  dikenal tidak dihapus melainkan disalin ke `slotN.json.bak`. Lokasi data:
  `IT_SIMS_DATA_DIR` → Android `internal_data_path()/it-sims` → `$XDG_DATA_HOME/it-sims`
  → `~/.local/share/it-sims`. Pengaturan global di `settings.json` folder yang sama.
- **Katalog perangkat dibaca dari `assets/data/devices.ron`** (58 entri) memakai crate
  `ron 0.12`, di-embed dengan `include_str!` saat build agar tidak perlu file I/O saat
  runtime. Tidak ada crate baru selain `ron`.
- **Insiden DNS salah M1** memvalidasi config bebas lewat `network/` (bukan pencocokan
  string): DNS tak dikenal → `NoServer`, DNS privat di dalam subnet LAN → OK, DNS privat
  di luar LAN → `NoRoute`, DNS publik dan hulu aktif → OK. Jawaban DNS salah berubah per
  hari (ter-seed dari nomor hari).
- **Form router M1** punya field LAN & DNS dengan keypad 0-9 `.` `/`, tombol Uji
  (validasi + simulasi tanpa menerapkan), Terapkan (hanya bila valid), Hapus, Kosongkan,
  Tutup. Pesan error memakai `explain_issue` + kunci i18n `validate.*`.
- **Waktu & shift M1:** `ShiftClock` 480 detik nyata = 8 jam game (1 detik = 1 menit,
  mulai 08:00). SLA insiden 240 detik dan berhenti saat jeda/briefing. Gaji Junior
  Rp150.000/shift, XP insiden DNS 40, reputasi +1 saat berhasil dan −3 saat gagal SLA.
  XP berulang memakai pengali 0.7^n dengan lantai 20% sesuai kurva M0.
- **Preset grafik M1** (diperbarui setelah laporan HP Oppo A58 berat): preset mengatur
  `DirectionalLightShadowMap` (256/1024/2048), `PointLightShadowMap` (256/1024/1024), MSAA
  (`Off` untuk Rendah/Sedang, `Sample4` untuk Tinggi), bayangan `DirectionalLight` + jumlah
  cascade (Rendah: tanpa bayangan, 1 cascade; Sedang/Tinggi: 4 cascade), jumlah `PointLight`
  ruangan aktif (Rendah 1, Sedang/Tinggi 3), dan resolusi render 3D:
  - Preset Rendah: 0.75x ukuran fisik window. Kamera 3D (`PlayerRenderCamera`, order 0)
    menarget texture `Image::new_target_texture` (`Rgba8UnormSrgb`) yang ukurannya = ukuran
    fisik window x skala render; texture itu ditampilkan fullscreen oleh node UI `WorldPreview`
    (`NodeImageMode::Stretch`, `GlobalZIndex(-1)`, `Pickable::IGNORE`) yang digambar oleh
    kamera 2D `IsDefaultUiCamera` (order 1). Sistem `apply_render_target` (tiap frame, murah)
    mengurus resize texture dan switch preset: pada Sedang/Tinggi (skala 1.0) kamera 3D
    kembali menggambar langsung ke window dan node preview disembunyikan.
    Ini diimplementasikan di M1 (bukan ditunda ke M7) karena preset Rendah di spesifikasi
    Bagian 14 mewajibkan resolusi 0.75x dan HP kentang adalah syarat keras.
  - `MainPassResolutionOverride` sengaja tidak dipakai: komponen itu hanya mengecilkan
    viewport pass 3D, sedangkan texture utama tetap seukuran target kamera sehingga fill-rate
    tidak turun.
  - Default preset tetap Sedang (spec "Deteksi awal: pilih Sedang"). `Settings` yang sudah
    tersimpan di `settings.json` lama tidak berubah otomatis.
  - Auto-downgrade berbasis FPS masih ditunda ke M7 karena belum ada pengukuran FPS di
    perangkat; opsi auto-downgrade tetap disimpan di pengaturan.
- **Instance flags wgpu di build debug:** `RenderPlugin` dikonfigurasi dengan
  `InstanceFlags::empty().with_env()` agar build debug tidak memakai
  `InstanceFlags::debugging()` (`DEBUG | VALIDATION | VALIDATION_INDIRECT_CALL`) yang sangat
  berat di GPU HP. Validasi tetap bisa dinyalakan lewat env `WGPU_VALIDATION=1`.
- **Tes preset grafik:** `tests/graphics_preset.rs` menguji skala render per preset, ukuran
  target (0.75x, minimal 1 piksel), jumlah lampu/cascade, dan penerapan `apply_graphics_settings`
  ke resource/komponen Bevy.
- **Input orang pertama:** desktop WASD/panah + mouse look terkunci saat gameplay, Esc
  jeda/tutup overlay, E interaksi; sentuh joystick kiri + geser kanan; tombol Interaksi
  di HUD untuk sentuh. Kursor dilepas saat menu/overlay.
- **Proyek Android** disalin dari contoh `mobile/android_example` Bevy 0.20.1: Gradle
  8.6, AGP 8.4.0, games-activity 4.4.0, compileSdk/targetSdk 35, minSdk 28, landscape,
  tanpa izin INTERNET, `lib_name = it_sims`, aset dibundel dari `../../assets`. Gradle
  dijalankan dengan JDK 17 (`/usr/lib/jvm/java-17-openjdk-amd64`) karena JDK sistem 25
  belum didukung Gradle 8.6. `jniLibs` hasil cargo-ndk di-ignore git.
- **Belum ada uji di HP fisik**; checklist ada di `docs/tes-perangkat.md`.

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

## Milestone 3 — Shift penuh, task harian, XP/reputasi/gaji

- **Definisi task berbasis data** di `assets/data/incidents.ron` (32 definisi:
  8 rutin, 15 insiden Junior, 9 insiden Engineer; pool Junior diperluas
  dengan varian kategori PRD agar rotasi pengulangan XP 0,7^n tidak
  menghancurkan kurva promosi ±10–20 shift), di-embed `include_str!`
  seperti katalog perangkat. Pool Senior/Kepala + mini-game tangan tetap M4;
  jabatan di atas Engineer memakai pool Engineer agar shift tetap jalan.
- **Generator ter-seed** `hash(slot, hari, perusahaan)` (splitmix64 sendiri,
  tanpa crate baru): hari+slot sama selalu rencana sama, variabel
  subnet/VLAN/tower/pelanggan/perangkat berubah antar hari. Generator
  mengutamakan jenis task yang paling jarang diulang dalam 7 hari terakhir.
  Hari pertama selalu siang, task pertama cek dashboard, insiden pertama DNS
  salah (fondasi M1). Jumlah task: Junior siang 8 (2 rutin + 6 insiden),
  Engineer siang 9 (2 + 7), malam 5 (1 + 4, lebih berat).
- **Cara menyelesaikan task** memakai UI yang sudah ada: task dashboard
  selesai saat membuka Peta/Dashboard, task terminal lewat tombol cepat
  terminal, task config lewat form config bebas yang valid secara simulasi
  (dinilai logika, bukan template), task fisik lewat interaksi perangkat di
  ruangan (mini-game tangan M4). Task muncul bertahap, satu aktif pada satu
  waktu, SLA per definisi (malam 0,85x).
- **XP** = dasar x `0.7^n` pengulangan 7 hari (lantai 20%) x bonus pertama
  kali 1,5 x bonus alat 10%/alat (maks 30%) x bonus malam 1,25. Riwayat task
  disimpan di save (14 hari terakhir). Simulasi headless 20 shift ada di
  `incidents::simulate_shifts` dan diuji `tests/milestone3.rs`.
- **Reputasi** per definisi task (+1..+3 selesai, −2..−6 gagal SLA).
  Reputasi 0 masuk state `Fired`: layar dipecat dengan pilihan melamar lagi
  (reputasi awal 40, hari +1) atau menu utama. Pindah perusahaan penuh M5.
- **Gaji + upgrade alat:** gaji per jabatan, lembur malam 1,5x. Toko alat di
  layar rekap: Cable Tester Pro Rp400rb, OPM Pro Rp500rb, Laptop Terminal
  Rp750rb, Splicer Cepat Rp1,5jt (mata uang game). Alat memberi bonus XP
  kategori terkait; alat dasar perusahaan selalu tersedia.
- **Save naik ke versi 3:** `task_history`, `owned_tools`, `fired_count`
  (semua `#[serde(default)]`, migrasi v2→v3 dan v1→v3 diuji).
- **Skill game-ui-ux** (`gamedev-skills/awesome-gamedev-agent-skills`,
  terpasang di `.agents/skills/game-ui-ux` + `skills-lock.json`) diterapkan
  sebagai pola, bukan kode Godot/Unity mentah: HUD ter-anchor sudut dengan
  inset aman 18px, panel container, overlay sebagai tumpukan layar (hanya
  lapisan atas menerima input), dan HUD event-driven — teks HUD hanya
  dibangun ulang saat nilai tampil berubah (tanda tangan cache), bukan tiap
  frame. Syarat pemilik "game ringan, tidak ngelag": tidak ada aset/tekstur
  baru, preset grafik Rendah 0.75x dan batas lampu/bayangan M2 tidak diubah,
  generator/RNG tanpa alokasi per frame. FPS di HP fisik belum terukur.
- **Shift malam** ter-seed sekitar 1 dari 5 hari setelah dua hari pertama:
  mulai 22.00, task lebih sedikit, SLA 0,85x, XP 1,25x, gaji 1,5x.
