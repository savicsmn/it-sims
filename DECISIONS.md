# DECISIONS — IT SIMS

Catatan keputusan AI di luar hal yang sudah ditulis eksplisit di `docs/SPESIFIKASI-AI.md`.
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

Dari `docs/SPESIFIKASI-AI.md` Bagian 20, pakai default sementara berikut sampai pemilik memutuskan:

- Nama perusahaan fiktif final: default nama generik (ISP lokal, ISP kota menengah, carrier besar).
- Angka gaji persis: default mengikuti Bagian 9 (contoh Junior Rp150rb/shift game).
- Ekspor/impor save di v1.0: default opsional.
- Distribusi rilis: default APK langsung dulu (bukan Play Store).
- Cek merek "IT SIMS" dan seluruh merek plesetan wajib selesai dan disetujui pemilik
  sebelum rilis publik; catatan di `docs/cek-merek.md`.

## Konflik dokumen yang perlu diputuskan pemilik

- `docs/prd.md` identik dengan `docs/SPESIFIKASI-AI.md` kecuali Bagian 12/18/19: `docs/prd.md` memakai
  **10 modul + 30 task** dari `docs/NOC-KURIKULUM.md` dan `docs/NOC-TASK-KURIKULUM.md`, sedangkan
  `docs/SPESIFIKASI-AI.md` masih menyebut 11 modul. Untuk Milestone 4 nanti, default yang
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

## Milestone 5 — Pindah perusahaan & variasi

- **Tiga perusahaan fiktif** memakai default generik PRD Bagian 20 (nama
  final belum diputuskan pemilik): ISP Lokal (`local_isp`, kecil, 3 tower,
  1 OLT, splitter 1:4, MakroTrik dominan, gaji 1000 permille), ISP Kota
  Menengah (`city_isp`, 6 tower, 2 OLT, 1:8, Siska, 1250), Carrier Besar
  (`carrier_big`, 10 tower, 3 OLT, 1:16, Junipir, 1600, backbone cadangan).
  Topologi per perusahaan (`topology_for_company`) beda jumlah node, model
  router/switch/OLT, VLAN manajemen (100/200/300), kapasitas, dan redaman
  splitter; ketiganya lulus 15 aturan validasi. Router tetap hanya core
  ruang NOC, pelanggan ONT remote satu model Zetia ZX-ONT F663.
- **Pindah perusahaan** terbuka setelah Engineer (dipecat boleh melamar
  perusahaan lain, reputasi mulai lagi 40): resign -> lowongan -> wawancara
  3 skenario config/diagnosis dari pool perusahaan tujuan (deterministik per
  hari, anti farming reload) -> tawaran gaji = dasar perusahaan x faktor
  wawancara 90-110% x faktor reputasi 95-105% (800-2000 permille, disimpan
  sebagai `salary_permille` dan ikut saat promosi). Terima: XP/reputasi/
  jabatan/uang/alat pribadi/kurikulum ikut persis, perusahaan lama jadi
  kompetitor, anggaran + upgrade perusahaan lama tidak ikut. Tolak: tanpa
  hukuman, save tidak berubah. Berlaku mulai shift berikutnya (dari layar
  dipecat langsung briefing hari berikutnya).
- **Pool insiden per perusahaan:** definisi `incidents.ron` boleh eksklusif
  (`companies`), 6 task baru (2 per perusahaan: genset/tower badai lokal,
  VLAN korporat/PON jenuh kota, DNS anycast/BGP flap carrier), total 50
  definisi. Generator memakai `pool_for_company`; variabel task (tower,
  VLAN, perangkat dominan) mengikuti skala perusahaan.
- **Event ter-seed** cuaca buruk/listrik/DDoS/VIP/audit/penarikan jalur
  baru/kompetitor dengan bobot skala perusahaan + jabatan (dua hari pertama
  tanpa event). Task event dijamin masuk rencana menggantikan insiden
  terakhir (jumlah task/kurva XP tetap), SLA event berat 0,9x. Perusahaan
  lama hanya muncul sebagai kompetitor setelah pernah pindah.
- **Anggaran Kepala NOC:** +Rp2jt/5jt/12jt per shift sesuai skala
  perusahaan, 4 upgrade perusahaan maks level 3 (backbone +1 Gbps/level,
  OLT +128 pelanggan/level, UPS meniadakan tekanan SLA event listrik, stok
  SFP melonggarkan SLA task fisik 10%). Jabatan lain tidak menerima dan
  tidak bisa membelanjakan anggaran.
- **Save naik ke versi 5:** `previous_company`, `competitor_company`,
  `company_transfers`, `salary_permille` (default 1000), `budget_balance`,
  `company_upgrades`, `budget_spent`; migrasi v4->v5 diuji.
- **Skill game-ui-ux** diterapkan seperti layar edukasi M4: stack layar
  (overview/lowongan/wawancara/tawaran/anggaran, hanya teratas menerima
  aksi), container flex ber-anchor + panel max_width, inset aman 18px,
  tombol sentuh min_height 52, label i18n id/en, render event-driven via
  signature cache. Tanpa aset/tekstur/crate baru; FPS HP fisik belum terukur.

## Milestone 6 — Jalur IT kantor lengkap

- **Jabatan kantor sejajar NOC:** Junior/Engineer/Senior/Kepala IT Kantor
  (`junior_office`..`kepala_office`), ambang XP ujian sama (3.000/9.000/
  20.000), gaji dasar sama per tingkat, ujian promosi yang sama tanpa
  panduan dari pool jabatan berikutnya. Pemilihan jalur di buat karakter
  kini membuka kantor (sebelumnya "segera"); karakter kantor mulai di
  Kantor Kecil. Shift malam hanya NOC, kantor selalu siang.
- **Pool insiden kantor sendiri:** definisi `incidents.ron` mendapat field
  `path` (`noc` default data lama / `office`), 35 task kantor baru (rutin
  tiket/backup/UPS/dokumentasi/stok printer/sandbox; Junior PC/printer/AP/
  DNS/kabel/internet lambat; Engineer switch/VLAN/IP bentrok/DHCP/channel
  AP/server share/QoS/gateway; Senior server overload/UPS badai/lantai
  baru/loop/kapasitas; Kepala insiden mayor/audit/anggaran/jadwal/
  keamanan). Pool kedua jalur tidak pernah tercampur; event ter-seed
  dipetakan ke insiden kantor. Tiket karyawan hadir sebagai teks di HUD
  (pengirim Karyawan-XX + ruangan), tanpa NPC. Hari pertama kantor:
  cek tiket lalu tiket DNS salah, config bebas dinilai logika yang sama.
- **Tiga perusahaan kantor** (Kecil/Menengah/Besar, nama generik PRD
  Bagian 20) memakai mesin pindah perusahaan yang sama: wawancara 3
  skenario pool kantor, tawaran gaji, kompetitor, anggaran Kepala IT.
  Tujuan beda jalur (ISP<->kantor) ditolak `WrongPath`. Topologi kantor
  per skala sehat menurut 15 validasi: router tepi ruang server, switch
  kecil, server DNS/file, AP plafon (channel 1/6), PC karyawan, printer
  jaringan; tanpa OLT/ONT/splitter. ID node inti sama dengan NOC agar
  form config/terminal/peta/dashboard yang sama bekerja.
- **Ruang kantor 3D** ukuran sama dengan ruang NOC: dua baris meja
  karyawan tanpa orang + monitor PC + kursi, meja printer + printer,
  AP plafon, rak server kecil (server/UPS/switch/patch panel), router
  kantor di titik interaksi yang sama, layar dashboard, lemari arsip.
  Kedua ruangan dibangun sekali, visibilitas + collider ditukar mengikuti
  jalur karakter (event-driven, tanpa spawn ulang). Tanpa aset/tekstur/
  crate baru; model katalog yang sudah ada dipakai ulang.
- **Save tetap versi 5** (tidak ada field baru; `path: OfficeIt` sudah
  ada): migrasi menormalisasi jabatan/perusahaan yang tidak selaras
  dengan jalur tanpa mengubah progres. i18n id/en paritas untuk jabatan,
  perusahaan, tiket, dan 35 insiden kantor.
- **Skill game-ui-ux** diterapkan: kartu jalur dalam container flex
  ber-anchor, target sentuh min_height 64, pilihan ditandai border +
  label teks "Dipilih" (bukan warna saja), HUD tiket event-driven via
  signature cache yang sama, overlay stack tidak berubah. FPS HP fisik
  belum terukur; build APK hanya di Codespace.

## Milestone 7 — Poles pra-rilis (tanpa rilis v1.0)

- **Keputusan pemilik:** selesaikan sampai M7 dan poles semuanya, tetapi
  rilis v1.0 nanti saja. Tidak ada tag/release/keystore/APK release
  bertanda tangan di milestone ini; checklist-nya di
  `docs/checklist-rilis.md` berstatus belum dijalankan.
- **Bahasa desain flat console NOC:** konsep homepage buatan AI dinilai
  pemilik terlihat AI slop, jadi dilarang meniru gaya itu. Tema tunggal di
  `src/ui/theme.rs`: warna solid terbatas, panel datar border 1px, radius
  4px, spacing kelipatan 4, tombol sentuh min 54px (primer teal solid),
  header console ber-LED + status, grid latar sangat tipis dari node UI
  sendiri. Tanpa latar fotorealistik generate, glow, panel kaca, dekorasi
  ramai, aset/tekstur/crate berat baru. Diterapkan ke homepage (dua kolom:
  identitas/fitur + panel menu), slot, buat karakter, pengaturan, About,
  HUD, briefing/jeda/rekap/dipecat, dashboard/peta, terminal, form config,
  edukasi/kurikulum/sandbox/ujian, perusahaan, tutorial, dan layar kantor
  (HUD tiket + briefing kantor memakai tema yang sama). Render overlay
  tetap event-driven (signature cache edukasi/perusahaan tidak berubah).
- **About/kredit:** state About baru dari menu utama; kredit 58 model
  prosedural + merek plesetan fiktif, teknologi Rust+Bevy, status
  pra-rilis dan merek belum disetujui. `docs/cek-merek.md` diperbarui,
  status tetap belum dicek/belum disetujui pemilik.
- **Preset grafik final + auto-turun:** Rendah tanpa bayangan/AA, render
  0.75x, 1 lampu; Sedang FXAA + bayangan; Tinggi MSAA 4x + bayangan penuh.
  Auto-turun (`AutoDowngrade` murni teruji): jendela ukur 2 detik, FPS
  rata-rata <26 selama 2 jendela berurutan menurunkan satu tingkat,
  cooldown 10 detik, warmup 3 detik, hitch loading diabaikan, tidak
  pernah menaikkan sendiri, hasil disimpan + toast i18n. FPS HP fisik
  tetap belum terukur dan tidak diklaim.
- **Suara efek lengkap tanpa musik:** 10 efek (klik, konfirmasi, kembali,
  alert, sukses, gagal, config ok/error, XP, simpan) disintesis
  deterministik menjadi WAV PCM16 mono 22.050 Hz di memori (fitur Bevy
  `wav`, crate kecil hound via rodio), tanpa file audio di APK. Pemicu
  dari observer klik tombol dan transisi status insiden/form config/fase
  shift; volume pengaturan lewat GlobalVolume, volume 0 senyap.
- **Tutorial final:** 7 halaman (tambah edukasi/perusahaan/rekap dan
  jalur kantor/aturan main), indikator langkah, logika `advance()`
  teruji selesai di id/en.
- **Crash/loading yang diperbaiki:** render screenshot M7 menemukan crash
  startup nyata B0001 (query teks `refresh_value_labels` tidak disjoint,
  warisan M6); filter diperbaiki + tes regresi inisialisasi sistem.
  Aksi Kembali (GoMainMenu) dari layar
  slot/About sebelumnya tertelan handler fase shift di luar state Shift;
  kini handler fase hanya mengambilnya di Shift dan handler menu
  menanganinya di layar menu. Nilai settings suntingan/rusak disanitasi
  (NaN/rentang), nilai save dijepit saat migrasi tanpa menghapus progres.
- **Save tetap versi 5** (tidak ada field baru). i18n id/en paritas kunci
  baru About/menu/pengaturan/tutorial. Offline tanpa izin INTERNET tetap.


## Progresi panjang (1 Jan 2027)

- Atas perintah pengguna "Buat game nya nggk cepet tamat": ambang XP
  promosi naik 3.000/9.000/20.000 menjadi 5.000/16.000/38.000, ujian
  promosi mensyaratkan modul kurikulum jabatan saat ini tuntas
  (Junior 1-2, Engineer 3-7, Senior 8-10) dan berisi 6 tantangan
  (lulus minimal 4 benar), cooldown gagal +600 XP.
- Pengulangan task kurikulum tidak lagi memberi XP (sebelumnya 20%
  tanpa batas, bisa di-farming dengan klik berulang).
- 28 insiden baru lintas jabatan/perusahaan (total 113 definisi),
  termasuk eksklusif perusahaan, agar perpanjangan terasa variasi
  bukan grind. Harga alat pribadi dan rack naik mengikuti progresi
  yang lebih panjang; upgrade anggaran Kepala menjadi 5 level dengan
  harga naik 1x-5x harga dasar.
- Kegiatan akhir Kepala: tingkat penguasaan naik tiap +15.000 XP
  (diturunkan dari XP, tanpa field save baru/migrasi), targetnya
  tampil di HUD menggantikan "MAX".
- Simulasi karier sempurna hanya dari shift (`simulate_career`, tanpa
  XP kurikulum/sandbox/bonus alat): sebelum perubahan Kepala NOC
  mulai shift 58 dan Kepala kantor shift 79; sesudahnya shift 97 dan
  111, tiap jabatan 28-39 shift. Save lama tidak rusak: XP/jabatan
  tetap, yang belum tuntas modulnya cukup menuntaskan modul syarat.
- Optimisasi target ~60 FPS preset Sedang di Oppo A58 4G (Helio
  G85/Mali-G52) atas perintah pengguna: Sedang tanpa MSAA (FXAA),
  render 0,85x + resolusi dinamis turun bertahap 0,05 saat FPS
  rata-rata < 50 (batas bawah faktor 0,75) dan naik lagi saat
  >= 59, 2 cascade bayangan jarak maks 20 m, 2 lampu titik,
  anisotropi 4, far kamera 30 m, kotak ruangan berbagi satu mesh
  kubus satuan + material sewarna agar draw call ter-batch.
  Tinggi tetap MSAA 4x resolusi penuh. FPS HP belum terukur;
  angka 60 adalah target/estimasi, bukan klaim hasil ukur.

## Jaringan hidup: pelanggan, tower, cuaca, listrik (1 Jan 2027)

- Atas perintah pengguna, pelanggan ISP dan tower kini entitas hidup di
  dashboard/peta, bukan hanya nama variabel task. Populasi mengikuti
  skala perusahaan (NOC 12/18/24 pelanggan dan 3/6/10 tower; kantor
  8/12/16 PC karyawan dan 1/2/4 AP lantai), masing-masing punya status
  online/gangguan/offline/komplain/diperbaiki, sinyal, latency, trafik,
  penyebab fault, dan timer komplain.
- Cuaca dan listrik berpengaruh nyata selama shift: hujan menaikkan
  latency/loss, badai menaikkan redaman fiber dan menurunkan sinyal
  tower serta bisa memutus fiber/link, panas menaikkan suhu perangkat,
  tegangan turun me-reboot sebagian ONT, listrik padam menguras UPS dan
  baterai tower sampai genset mengambil alih atau tower/pelanggan jatuh.
  Pemain bisa menyalakan genset lebih awal, mengurangi beban, atau
  menguji/mengisi UPS dari dashboard; upgrade UPS anggaran memperlambat
  pengurasan baterai.
- Hasil simulasi disinkronkan sekali per detik ke `NetworkState`
  (status/trafik/redaman/latency link, klien aktif OLT/router, log) dan
  LED ruangan, sehingga dashboard, terminal, validasi, dan peta melihat
  keadaan yang sama. HUD menampilkan ringkasan cuaca/listrik/pelanggan/
  tower; panel dashboard diperbarui in-place saat revisi berubah, bukan
  dibangun ulang per frame.
- Insiden aktif menempel ke pelanggan/tower yang disebut variabel task.
  Perbaikan jarak jauh dari dashboard berjalan bertahap (reboot ONT,
  provisioning, reroute tower, dispatch fiber) dan memberi reputasi
  terbatas; komplain yang dibiarkan terlalu lama menurunkan reputasi
  terbatas. Task non-dashboard tidak bisa dilewati klik dashboard;
  insiden dashboard mayor bisa selesai lewat perbaikan jarak jauh.
- Save naik ke versi 7 untuk statistik pelanggan diperbaiki, komplain,
  tower dipulihkan, dan kejadian listrik ditangani. Save v1-v6
  termigrasi dengan statistik live mulai 0 tanpa menghapus progres.
  Simulasi dibatasi 24 pelanggan + 10 tower dan tick 1 detik agar tetap
  ringan; FPS HP fisik tetap belum terukur dan tidak diklaim.

## IT kantor hidup dan uji keringanan (1 Jan 2027)

- Atas perintah pengguna, jalur IT kantor kini hidup tanpa NPC 3D
  berat: 8/12/16 karyawan data+teks menurut skala, departemen,
  aktivitas bekerja/rapat/mencetak/menunggu bantuan, dan tiket teks
  berkala (WiFi, printer, rapat, server file/email, bantuan PC)
  dengan antrean maksimal 8. Tiket menua dan yang dibiarkan terlalu
  lama menurunkan reputasi terbatas.
- Kantor bertingkat 1/2/4 lantai mengikuti perusahaan. Tiap lantai
  punya AP/WiFi klien+beban, ruang rapat, dan printer antrean/
  kertas/toner. Tangga/lift dan panel lantai di ruangan memindah
  lantai aktif; geometri yang sama mewakili lantai aktif dan lantai
  lain tetap disimulasikan data agar tidak render ruangan bertumpuk.
  Dashboard menampilkan semua lantai dan aksi memprioritaskan lantai
  aktif.
- Rapat berjalan terjadwal per lantai dan kualitasnya mengikuti
  beban WiFi, loss/latency AP, dan listrik. Aksi dashboard
  melindungi rapat dengan reservasi QoS 180 detik: selama AP dan
  listrik hidup rapat terlindungi tidak putus, trafik lain
  dikorbankan. Rapat tanpa perlindungan bisa putus dan mengirim
  tiket. Printer benar-benar mengantre/mencetak, kertas/toner
  berkurang, macet/kertas habis ditangani dari dashboard.
- Server file dan email perusahaan punya status, beban, antrean,
  penyimpanan, gangguan terjadwal, dan pemulihan failover/restart
  bertahap. Keadaan lantai/layanan disinkronkan ke link/node
  `NetworkState` kantor (router, AP, server, printer, PC) dan LED.
- Keamanan siber edukatif bertahap: phishing dilaporkan karyawan;
  ditahan sebelum diklik memberi hasil aman, diabaikan menjadi klik
  lalu ransomware yang menjatuhkan server file dan reputasi.
  Penanganan wajib berurutan isolasi endpoint/server, reset
  password+cek MFA, restore dari backup bersih; tidak ada tebusan.
  Tanpa ancaman, aksi keamanan menjalankan pelatihan phishing+MFA.
  Insiden kantor printer/WiFi/rapat/email/server/keamanan menempel
  ke keadaan live terkait dan bersih saat task selesai.
- Statistik kantor (tiket ditutup, rapat dilindungi/putus, halaman
  tercetak, keamanan tertahan) masuk rekap dan save versi 7 yang
  sama; save lama memakai default 0.
- Uji keringanan: `tests/performance_budget.rs` mengunci populasi,
  anggaran frame simulasi, teks dashboard, anggaran piksel preset
  Sedang Oppo A58, dan batas entity/material geometri kantor.
  `examples/bench_live.rs` mengukur lokal 36.000 frame skenario
  terberat. Hasil ukur VM profil dev 1 Jan 2027: NOC besar rata-rata
  0,16 us/frame, p95 0,08 us, maks 44,12 us, alokasi tick
  0,001/frame; kantor besar rata-rata 0,16 us/frame, p95 0,08 us,
  maks 41,83 us, alokasi tick 0,005/frame. Dashboard+HUD hanya
  refresh sekali per detik: 12,94 us NOC dan 18,37 us kantor per
  refresh. Geometri kantor 63 Mesh3d, 23 WorldAssetRoot, 8 mesh
  unik, 22 material unik (proksi draw call sebelum ekspansi
  glTF/batch Bevy). Preset Sedang 2040x918 = 1.872.720 piksel
  tanpa MSAA, 5,54x lebih kecil dari 10.368.000 sample native
  MSAA4; resolusi dinamis terendah 1530x689 = 1.054.170 piksel.
  Ini bukti CPU simulasi sangat ringan dan anggaran GPU jauh turun,
  bukan klaim FPS Oppo A58; angka pasti tetap FPS counter HP fisik
  sesudah build Codespace.

## Perbaikan FPS 8 + force close Oppo A58 (1 Jan 2027)

- Laporan HP fisik: FPS 8 lalu force close di build terbaru.
  Penyebab dari code/build: APK debug memakai profile dev mentah
  (opt-level 1 + debug-assertions), preset Sedang masih bayangan
  directional + render 0,85x, 224 material silkscreen BLEND
  doubleSided, normal/metallic-roughness texture di 340 material,
  dan tekstur label 2048/1280px (total RGBA semua aset ~370 MB
  bila termuat semua).
- Build APK debug sekarang dioptimalkan penuh (opt-level 3,
  tanpa debug-assertions/overflow-checks, strip simbol); tanda
  tangan tetap debug. Release opt-level 3.
- Kompatibilitas MediaTek/Snapdragon: Android memakai backend
  Vulkan + GLES fallback, prioritas wgpu WebGPU (fitur/limit
  baseline aman, bukan semua fitur adapter), MemoryHints
  MemoryUsage. Adapter diklasifikasikan (Mali/Adreno/PowerVR);
  Mali-G52/G57/G610, Adreno <=730 (kecuali 720), dan PowerVR
  otomatis mulai preset Rendah sekali, pilihan manual pemain
  tidak ditimpa.
- Preset Rendah 0,60x tanpa FXAA/bayangan/MSAA, anisotropi 1;
  Sedang 0,75x tanpa bayangan directional, 1 lampu titik.
  Resolusi dinamis turun besar sekaligus saat FPS < 20.
- Aset: `scripts/optimasi_aset_mobile.py` mengubah BLEND ->
  MASK satu sisi, membuang normal/metallic-roughness texture,
  mengecilkan tekstur label; total RGBA aset 370 -> 142 MB.
- Panic dicatat ke logcat; manifest largeHeap.
- Belum teruji: FPS dan crash di HP fisik sesudah build ulang
  di Codespace; logcat diperlukan bila masih force close.

## Regresi force close langsung saat dibuka (1 Jan 2027)

- Sesudah perbaikan di atas, game langsung force close saat
  dibuka di Oppo A58. Penyebab paling mungkin dari code:
  prioritas wgpu `WebGPU` membuat Bevy meminta limit baseline
  WebGPU apa adanya ke `request_device`, yang bisa melebihi
  kemampuan Mali-G52, dan backend GL bisa terpilih dengan limit
  GLES lebih rendah; Bevy panic di `request_device().unwrap()`
  sebelum layar pertama.
- Startup Android dikembalikan ke jalur yang terbukti berhasil
  dibuka: Vulkan saja, prioritas `Functionality` (limit/fitur
  persis adapter), fitur bawaan tidak dikosongkan, memory hints
  bawaan. Optimasi tetap dari build opt-level 3, preset aman
  GPU, resolusi dinamis, dan aset ringan.
- Script optimasi aset menulis glTF/tekstur secara atomik agar
  build terputus tidak meninggalkan aset korup.
- Belum teruji di HP fisik; bila masih crash, ambil logcat
  filter `it-sims`/`AndroidRuntime` sesudah membuka game.

## FPS masih 9: gabung model statis (1 Jan 2027, belum commit)

- Profil code/aset: tiap model glTF katalog 15-31 primitive,
  masing-masing material + tekstur PBR sendiri. Ruang NOC awal
  menampilkan ~317 primitive perangkat (14 penempatan 211 +
  rack pertama 83 + perangkat perusahaan 23) ditambah kotak
  ruangan/kabel/LED = ~400 draw call PBR bertekstur. Total
  ter-spawn semua ruangan ~65 akar model, ~989 primitive.
  Bottleneck draw call + fragment PBR di Mali-G52, bukan
  simulasi (tick live terukur 0,16 mikrodetik/frame).
- Perbaikan: preset Rendah/Sedang menggabung semua primitive
  satu model jadi satu mesh vertex-color unlit bersama
  (`src/world/merge.rs`), warna dari base_color/rata-rata
  tekstur, shading dibakar ke vertex. Entity anak + handle
  scene dibuang, tekstur model terlepas dari GPU. Label
  tekstur hilang jadi plat warna rata-rata; bentuk/port/LED
  tetap. Preset Tinggi tidak digabung; naik ke Tinggi sesudah
  penggabungan butuh buka ulang game untuk detail penuh.
- Draw call perangkat terlihat NOC awal: ~317 -> 19.
  Semua akar ter-spawn: ~989 -> ~65.
- Sekalian: FXAA mati di Sedang (pass fullscreen native),
  PointLight 0 di Rendah/Sedang (ambient+directional saja),
  render Rendah 0,50x Sedang 0,65x, resolusi dinamis minimum
  faktor 0,60.
- Belum teruji FPS di Oppo A58 fisik; angka pasti dari FPS
  counter sesudah build Codespace. Jangan klaim 60 FPS.

## FPS 24 lalu force close (1 Jan 2027, belum commit)

- Laporan HP sesudah PR #14: FPS tampil 24 (naik dari 9, merge
  mesh bekerja) lalu force close. Pola puncak memori/driver saat
  merge + upload GPU beruntun, bukan simulasi.
- Merge sekarang dipacing waktu: 1 akar model per 0,08 detik,
  mode aman 0,25 detik (sebelumnya 2 per frame). Root ruangan
  tersembunyi (kantor/variasi perusahaan lain) ditunda merge-nya
  sampai terlihat. Batas vertex mesh gabungan 300k -> 150k.
- Mode aman agresif persisten (`crash_safe_mode`): aktif sesudah
  force close atau GPU kelas bawah mulai Rendah; merge lambat,
  tekstur tidak disentuh saat merge, resolusi dinamis mulai dari
  faktor terendah (efektif 0,30x di Rendah) dan naik hanya bila
  FPS >= 59. Pilihan preset manual mematikannya.
- Breadcrumb tahap terakhir (`breadcrumb.txt`) ditulis sebelum
  dan sesudah tiap merge; startup berikutnya mencatatnya di log
  bila sesi sebelumnya tidak bersih, jadi crash OOM/driver tanpa
  panic tetap ketahuan tahapnya tanpa logcat.
- Belum teruji di Oppo A58 fisik; jangan klaim sembuh/60 FPS
  sebelum build Codespace dan counter HP membuktikan.

## Force close masih ada sesudah PR #15 (1 Jan 2027, belum commit)

- Audit bukti dari code/aset: pacing merge tidak memacing
  LOADING. Semua model (31 glTF unik + tangan/PC/printer,
  termasuk kantor, variasi perusahaan lain, rack belum terbeli)
  di-load saat Startup; 141 tekstur uniknya ~231 MB RGBA
  ter-decode sebelum merge membuang apa pun. Cek visibilitas
  merge juga hanya membaca Visibility akar, padahal isi rack
  anak RackRoot tersembunyi tanpa Visibility sendiri.
- Perbaikan: model di-spawn sebagai DeferredModel, dimuat satu
  per jeda (0,05 dtk, mode aman 0,20 dtk) hanya saat shift dan
  visibilitas warisan terlihat. Merge memakai visibilitas
  warisan. Model ruangan/jalur/perusahaan lain tidak dimuat.
- Script optimasi aset: cap tekstur 512x128 label / 256 lain
  (semua tekstur model 370 -> 23 MB ter-decode, terverifikasi
  di salinan), image tak terpakai dibuang dari glTF, dan
  Pillow wajib (gagal keras) agar shrink tidak terlewat diam.
- Layar Tentang menampilkan crash terakhir (tahap + panic)
  agar bisa dilaporkan dari screenshot tanpa adb/logcat.
- Belum teruji di Oppo A58 fisik; jangan klaim sembuh sebelum
  build Codespace dan HP membuktikan. Bila masih crash, minta
  screenshot layar Tentang sesudah membuka lagi.

## Panic Vulkan descriptor sesudah PR #16 (2 Jan 2027, belum commit)

- Bukti screenshot Tentang dari Oppo A58: crash tahap "merge
  selesai 16 akar", panic wgpu-hal-30.0.2
  src/vulkan/descriptor.rs:208 unreachable code. Baris itu
  persis `VK_ERROR_FRAGMENTED_POOL => unreachable!()`: wgpu
  menganggap alokasi descriptor set dari pool se-layout tidak
  bisa gagal fragmentasi, driver Mali-G52 membalasnya juga.
- Pemicu di game: merge men-despawn hierarki asli tiap model,
  membebaskan descriptor set material/tekstur ratusan primitive
  dan memfragmentasi pool; alokasi model berikutnya panic.
  Bukan OOM saja dan bukan simulasi.
- Perbaikan: anak asli disembunyikan (Visibility::Hidden),
  handle scene/material dipertahankan selama sesi, draw call
  tetap 1 per model. Sampler default anisotropi 1. Upload aset
  GPU dibatasi 2 MB/frame (RenderAssetBytesPerFrame).
- Belum teruji di HP fisik; hipotesis ini dibuktikan/dibantah
  build Codespace berikutnya dan screenshot Tentang bila crash.

## Panic descriptor lagi sesudah PR #17: gabung waktu build (2 Jan 2027)

- Bukti screenshot Tentang berikutnya: crash tahap "merge selesai
  17 akar", panic wgpu-hal descriptor.rs:208 yang sama, walau anak
  asli sudah disembunyikan bukan dibuang. Jadi hipotesis despawn
  gugur: memuat scene glTF asli sama sekali (30 material/tekstur
  PBR per model, ratusan descriptor set) sudah memfragmentasi
  pool Vulkan Mali-G52. Merge runtime tidak bisa menyelamatkan.
- Perbaikan radikal: penggabungan dipindah ke waktu build
  (`scripts/buat_model_gabungan.py`, jalan dari build-apk.sh dan
  test.sh) menjadi `assets/models/merged/*.mergedbin` (60 model,
  total 31,6 MiB, hanya subset terlihat yang dimuat per sesi).
  Preset Rendah/Sedang hanya memuat mesh gabungan vertex-color
  itu dengan satu material unlit bersama; scene glTF asli,
  material PBR, tekstur, dan sampler-nya tidak pernah disentuh.
  Tangan PSX skinned: Rendah tidak memuatnya sama sekali, Sedang
  memuat glB-nya. Preset Tinggi tetap glTF asli.
- Belum teruji di HP fisik; ini hipotesis berbukti panic dua kali.
  Bukti berikutnya: build Codespace, main melewati titik crash
  lama; bila masih crash, screenshot Tentang lagi.

## Atlas bersama preset ringan + kompatibilitas GPU (2 Jan 2027)

- Pengguna menetapkan game harus ringan tanpa mengurangi grafik
  dan kompatibel berbagai prosesor. Mesh gabungan waktu-build
  naik format v2 dengan UV: tekstur terbaca (label silkscreen,
  panel, muka perangkat; UV 0..1) dipacking ke satu atlas
  2048x2048 bersama (179 tile unik, faktor 0,95, terisi 86%,
  file 2,0 MiB, ter-decode 16 MiB RGBA). Runtime preset
  Rendah/Sedang: satu material unlit bersama + atlas itu +
  alpha mask 0,5, jadi label tampil di atas badan perangkat
  seperti aslinya dengan satu descriptor set untuk semua model,
  bukan ratusan yang memfragmentasi pool Vulkan Mali-G52.
  Tekstur permukaan berulang (UV di luar 0..1) tetap warna
  rata-rata vertex-color. Shading bakar hemisphere+directional,
  emissive LED diperkuat 1,6x.
- Klasifikasi GPU diperluas: Samsung Xclipse (Exynos) dan
  Mali-Immortalis mulai Sedang; Mali-G68/G77/G78/G710 kelas
  menengah tidak lagi dihukum Rendah; yang Rendah persis
  G31/G52/G57/G610/G615, Adreno bawah, PowerVR. Pilihan manual
  pemain tetap tidak ditimpa.
- Belum teruji di HP fisik mana pun; VM tidak punya GPU Android.
  Bukti berikutnya build Codespace di Oppo A58 melewati titik
  crash lama, FPS counter, dan label terbaca di preset ringan.

## Masih force close sesudah PR #18: churn alokasi GPU (2 Jan 2027)

- Bukti: pengguna sudah mencoba build sesudah PR #18 (atlas
  bersama preset ringan) ter-merge main dan game masih force
  close di Oppo A58. Panic/tahap barunya belum diketahui;
  screenshot menu Tentang crash terakhir dibutuhkan bila berubah.
- Audit jalur tersisa menemukan churn alokasi/bebas tekstur +
  descriptor selain model glTF: (1) resolusi dinamis me-resize
  texture target render tiap faktor berubah (jendela 1,5 detik),
  membebaskan tekstur + depth + descriptor lama beruntun persis
  saat FPS rendah; target awal juga 1280x720 lalu di-resize ke
  resolusi HP frame pertama. (2) Auto-turun Sedang -> Rendah
  mengganti ukuran shadow map directional 512 -> 256 dan point
  shadow map, alokasi ulang di tengah shift. (3) Tangan PSX glB
  skinned + dua klip animasi masih dimuat di Sedang, satu-satunya
  scene glTF tersisa di preset ringan. (4) 19 ikon PNG di-preload
  bersamaan saat startup. (5) Komponen FXAA mati tetap terpasang
  di kamera. Material ruangan/UI dan lampu/bayangan preset
  ringan sudah bersama/terbatas; audio sintesis kecil.
- Perbaikan batch: resize render target direm (jeda minimum
  10 detik + perubahan ukuran >= 8%), ukuran awal dari window
  fisik, shadow map Rendah = Sedang 512 dan point tetap 256,
  tangan tidak dimuat di mode aman crash, preload ikon tinggal
  logo + desktop (8), komponen FXAA dihapus, pacing load model
  diperlambat (0,10 dtk, mode aman 0,35 dtk), breadcrumb tahap
  resize render target dan auto-turun preset ditambah agar
  screenshot Tentang berikutnya menunjuk tahap persisnya.
- Belum teruji di HP fisik; VM tidak punya GPU Mali-G52, ini
  hipotesis batch, bukan klaim sembuh. Bukti berikutnya build
  Codespace di Oppo A58; bila masih crash, screenshot menu
  Tentang bagian Crash terakhir wajib untuk panic/tahap baru.

## Jalur glTF kursi-noc terbukti: preset Tinggi tersimpan (2 Jan 2027)

- Bukti screenshot crash terbaru: tahap "memuat model
  models/kursi-noc.gltf#Scene0", panic descriptor.rs:208 sama.
  Jalur persisnya: `load_deferred_models` hanya memuat scene
  glTF asli bila preset Tinggi; Rendah/Sedang memuat
  kursi-noc.mergedbin (terverifikasi ada). Jadi preset Tinggi
  tersimpan di HP pengguna, dan auto-preset GPU lama hanya
  jalan sekali (`graphics_auto_applied`) sehingga tidak pernah
  mengoreksinya. Bukan fallback mergedbin gagal dan bukan spawn
  ruangan memakai glTF langsung (semua DeferredModel).
- Perbaikan: `weak_gpu` persisten diisi ulang tiap startup dari
  nama adapter; GPU kelas bawah (Mali-G52 sekelasnya) preset
  Tinggi tersimpan diturunkan ke Rendah + mode aman, siklus
  manual Rendah <-> Sedang tidak bisa masuk Tinggi, dan jalur
  load model pertahanan berlapis tidak pernah memuat glTF asli
  bila weak_gpu/mode aman apa pun preset tersimpan. Breadcrumb
  membedakan "memuat model gabungan ..." vs "memuat glTF asli
  ... (preset Tinggi)" vs "lewati glTF ... (GPU lemah)".
  Script model gabungan gagal keras bila mergedbin/atlas
  hilang atau kosong, karena runtime GPU lemah tidak punya
  fallback glTF.
- Belum teruji di HP fisik. Bukti berikutnya: build Codespace,
  buka game (preset harus turun sendiri), main melewati muat
  kursi-noc; bila masih crash screenshot Tentang lagi.

## Panic RecreationAttempt + audit semua panic (2 Jan 2027)

- Bukti screenshot crash terbaru: tahap "resize render target
  304x216 -> 720x324", panic bevy_winit-0.20.1 src/lib.rs:137
  "Failed to build event loop: RecreationAttempt". Artinya
  event loop Winit kedua dicoba dibuat di proses yang sama
  (activity dibuat ulang/dibuka lagi saat proses lama hidup);
  Winit menolak dan Bevy mengubahnya jadi panic. Resize adalah
  tahap terakhir tercatat, bukan penyebab langsungnya.
- Perbaikan: App/event loop hanya dibangun sekali seumur
  proses (guard atomik di main); pemanggilan main kedua di
  Android mengakhiri proses agar pembukaan berikutnya mulai
  proses segar, dan sesudah run() selesai Android exit dengan
  kode sesuai AppExit. Keluar normal menghapus penanda
  crash-loop sesudah run() kembali (bukan sistem Update yang
  bisa kelewat race).
- Render target: ukuran awal hanya dari window fisik masuk
  akal (landscape, aspek 1,2-2,8, batas piksel), selain itu
  fallback 1280x720; target minimum 512x288 proporsional
  sehingga 304x216 tidak terulang; resize menunggu kandidat
  sama stabil 1 detik + window fokus + ukuran masuk akal,
  tetap direm jeda 10 detik/perubahan 8%. Dunia dibangun
  sesudah settings/crash-safe termuat.
- Audit semua panic atas perintah pengguna: produksi tanpa
  unwrap/expect/panic eksplisit; katalog/i18n/insiden RON/JSON
  rusak jatuh ke fallback tercatat; ID asing tidak panic;
  parser mergedbin checked arithmetic + batas indeks; Rng
  pick Option; indexing UI/generator/rack/migrasi memakai
  get/fallback; insert entity memakai try_insert; save
  dinormalisasi/dijepit dan file save/settings dibatasi
  2 MiB, breadcrumb/crash log 64 KiB. Error penting tetap
  dicatat (eprintln/warn/breadcrumb), bukan ditelan diam.
- Belum teruji di HP fisik. Panic dari library/driver/OOM
  tetap mungkin; bukti berikutnya build Codespace, keluar
  normal lalu buka lagi, masuk shift melewati resize dan muat
  model, catat FPS counter. Bila masih crash, screenshot
  Tentang bagian Crash terakhir wajib.

## Resize render target panic descriptor (2 Jan 2027, sesudah PR #20)

- Bukti screenshot crash terbaru: tahap yang sama "resize
  render target 304x216 -> 720x324", tetapi panic-nya kembali
  wgpu-hal vulkan descriptor.rs:208 unreachable
  (VK_ERROR_FRAGMENTED_POOL di Mali-G52). Jadi resize texture
  target itu sendiri pemicunya: membebaskan tekstur + depth +
  descriptor set lama lalu mengalokasi baru memfragmentasi
  pool driver. Rem jeda 10 detik + kandidat stabil 1 detik
  tidak cukup; satu resize saja bisa panic.
- Perbaikan: GPU kelas bawah / mode aman memakai texture
  target tetap seumur sesi (`fixed_render_target`). Ukuran
  dipilih sekali saat startup dari skala preset (window fisik
  masuk akal, selain itu asumsi layar HP 1920x1080: Rendah
  960x540, Sedang 1248x702) dan tidak pernah di-resize.
  Resolusi dinamis mati total di jalur ini; ganti preset
  manual/auto-turun baru mengubah ukuran target pada startup
  berikutnya. Jalur GPU kuat tetap resolusi dinamis + resize
  bergerbang seperti sebelumnya.
- Churn descriptor lain yang ikut dimatikan: kamera pemain
  di-spawn Msaa::Off (bawaan Camera3d Sample4 dialokasi lalu
  dibebaskan frame pertama di preset ringan), dan resource
  shadow map diinisialisasi langsung 512/256 (bawaan Bevy
  lebih besar lalu dikecilkan frame pertama). Atlas model
  gabungan satu material bersama dan ikon preload 8 handle
  dipertahankan seumur sesi; kabel hanya di-spawn saat
  startup. Audit: tidak ada resize Image lain di produksi.
- Belum teruji di HP fisik; hipotesis berbukti screenshot.
  Bukti berikutnya: build Codespace, main melewati titik
  resize lama tanpa breadcrumb resize baru, catat FPS.
  Bila masih crash, screenshot Tentang bagian Crash terakhir.
