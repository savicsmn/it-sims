# IT SIMS — Spesifikasi Implementasi untuk AI Coding di GitHub Codespace

> **Cara pakai dokumen ini:** tempel/simpan file ini di root repo sebagai `SPESIFIKASI-AI.md`, lalu perintahkan AI coding: “Baca SPESIFIKASI-AI.md sampai habis, kerjakan Milestone 0 saja, jangan lompat milestone, laporkan kriteria selesai dan hasil tes.” Dokumen ini adalah sumber kebenaran tunggal. Jika ada konflik antara dokumen ini dan asumsi AI, dokumen ini menang. Jika ada hal yang tidak tertulis, pilih opsi paling sederhana yang tidak melanggar Aturan Keras, catat keputusan di `DECISIONS.md`, jangan berhenti hanya untuk bertanya hal kecil.

Dokumen sumber yang digabungkan: `BRIEF.md`, `KERANGKA.md`, `NOC-DETAIL.md`, `NOC-INSIDEN.md`, `ALUR-PENGERJAAN.md`, `assets-buatan/README.md` (hasil wawancara pemilik 29 Desember 2026).

---

## 1. Visi game

**IT SIMS** adalah game Android 3D orang pertama (first-person), landscape dua tangan, simulator menjadi staf IT sungguhan — bukan bos perusahaan, bukan game klik asal, bukan template hafalan.

Dua jalur karier terpisah, dipilih di awal pembuatan karakter, dan keduanya harus lengkap pada rilis 1.0:

1. **NOC perusahaan WiFi/ISP** — fokus pengembangan pertama. Pemain memonitor tower/backbone/server/trafik pelanggan, menerima alert, diagnosis dengan ping/traceroute/log/peta jaringan, berjalan ke rack, memperbaiki fiber/SFP/kabel lewat mini-game tangan, dan mengonfigurasi IP/gateway/DNS/VLAN/routing/bandwidth/OLT/AP secara bebas seperti dunia nyata.
2. **IT kantor** — tiket keluhan karyawan, insiden langsung di ruangan kantor, kelola server dan jaringan kantor. Dikerjakan setelah pola NOC terbukti enak dimainkan (Milestone 6), memakai sistem yang sama.

Inti pengalaman yang harus terasa:

- **Edukasi nyata menuju expert.** Pemain yang rajin harus benar-benar paham subnetting, VLAN, routing, NAT, DHCP/DNS, wireless, fiber/OLT, monitoring, keamanan, failover, QoS, dan troubleshooting OSI 1–7. Config **bebas sesuka pemain** (IP tidak wajib 192.168.1.1); game menilai logika jaringan, bukan mencocokkan satu jawaban template.
- **Kerja harian yang berulang tapi tidak hafalan.** Task berulang tiap hari/shift, variabelnya berubah (IP, VLAN, tower, pelanggan, penyebab, alat). XP naik **lama dan sulit di semua tingkat**, bukan cuma junior, supaya promosi terasa berharga.
- **Karier panjang.** Mulai staf junior, gaji naik tiap promosi untuk upgrade alat, reputasi habis bisa dipecat, nanti bisa **pindah perusahaan** (resign, melamar, wawancara, gaji/reputasi/XP ikut, topologi dan alat perusahaan baru berbeda, perusahaan lama bisa jadi kompetitor).
- **Tanpa NPC.** Fokus insiden dan config. Tiket karyawan/pelanggan hadir sebagai teks/alert, bukan karakter orang.
- **Satu shift = satu hari.** Ada jam masuk, jam kerja, dan pulang dengan rekap. Ada shift malam untuk NOC.
- **Visual semi-realistis sederhana, jangan terlihat AI slop.** Aset perangkat detail (port, LED, label, ventilasi, kabel) dengan merek plesetan ringan. Tekstur seperlunya, pencahayaan ruangan yang benar lebih penting daripada efek mahal.
- **Gratis tanpa iklan, offline penuh**, progres tersimpan di HP, bahasa Indonesia dan Inggris, suara efek saja tanpa musik, grafik bisa diatur (rendah/sedang/tinggi), banyak slot simpan untuk beberapa karakter, tutorial langkah demi langkah di awal.

## 2. Aturan keras (tidak boleh dilanggar AI)

1. Bahasa pemrograman **Rust**, engine **Bevy**. Jangan ganti Unity/Godot/Flutter/web.
2. Target **Android** (APK), landscape, kontrol sentuh dua tangan. Desktop hanya untuk pengembangan/tes cepat, bukan target rilis.
3. **Offline penuh.** Tidak ada server, login, analitik, iklan, pembelian dalam aplikasi, atau panggilan jaringan apa pun dari game.
4. **Tanpa NPC** dan tanpa dialog karakter. Jangan tambah orang berjalan.
5. **Config bebas, bukan template.** Dilarang menilai jawaban dengan membandingkan string/IP persis ke satu kunci jawaban. Penilaian wajib lewat mesin validasi logika jaringan (Bagian 11).
6. **XP lama dan sulit di semua tingkat.** Dilarang membuat promosi tercapai dalam 1–2 shift. Angka acuan ada di Bagian 9; boleh dituning ±20%, tidak boleh dipercepat drastis.
7. Task **berulang tiap hari** dengan variabel acak ter-seed; XP task yang sama mengecil pada pengulangan.
8. Merek perangkat hanya merek plesetan ringan yang ada di Bagian 13. **Dilarang** memakai nama/logo dagang asli (TP-Link, MikroTik, Cisco, Huawei, ZTE, Ubiquiti, Ruijie, Totolink, Tenda, D-Link, Netgear, Aruba, FiberHome, Hisfokus/HSGQ, Juniper, Nokia, dll.) di kode, aset, teks, maupun ikon.
9. Nama game “IT SIMS” dekat seri The Sims: sebelum rilis publik wajib ada catatan cek merek di `docs/cek-merek.md`. Jangan publish sebelum pemilik menyetujui.
10. Jangan commit keystore, password, token, atau file `.env` ke repo. Keystore disimpan di luar repo / GitHub Secrets.
11. Kerjakan **satu milestone sekali jalan** sesuai urutan Bagian 18. Setiap milestone harus lulus kriteria selesai + tes sebelum lanjut. Jangan menulis semua fitur sekaligus dalam satu commit raksasa.
12. Semua teks UI/tutorial/edukasi lewat sistem lokalisasi (id/en), tidak ada string bahasa yang di-hardcode di sistem gameplay.
13. Simpan progres lokal berversi (ada field `save_version` + migrasi). Save lama tidak boleh rusak diam-diam; jika migrasi gagal, buat backup file lama dan beri pesan.
14. Performa HP kentang adalah syarat, bukan bonus: preset Rendah wajib jalan mulus (target 30 FPS stabil) di HP kelas bawah RAM 3–4 GB.
15. Jangan menambah crate besar tanpa alasan tertulis di `DECISIONS.md`. Utamakan fitur bawaan Bevy.

## 3. Stack yang disarankan

Versi acuan saat dokumen ditulis (29 Des 2026): **Bevy 0.20.1** adalah rilis stabil terbaru, butuh **Rust 1.97.1+**. AI wajib memverifikasi ulang versi stabil terbaru saat mulai (`cargo info bevy`), lalu **mengunci satu versi Bevy** di `Cargo.toml` + commit `Cargo.lock`. Semua plugin pihak ketiga harus cocok dengan versi Bevy yang dikunci; jika tidak ada versi cocok, jangan pakai plugin itu — tulis sendiri yang sederhana.

| Kebutuhan | Pilihan | Catatan |
|---|---|---|
| Engine | `bevy = "=0.20.1"` (atau stabil terbaru terverifikasi) | Fitur: 3D, UI, audio, glTF. Matikan fitur tak perlu untuk APK kecil |
| Bahasa | Rust stable, edition 2024 | `rust-toolchain.toml` mengunci toolchain |
| Serialisasi save/data | `serde` + `serde_json` (atau `ron` untuk data konten) | Save JSON agar mudah di-debug; konten insiden/kurikulum RON/JSON di `assets/data/` |
| Acak ter-seed | `rand` + `rand_chacha` | Seed per hari+slot agar task harian konsisten |
| Error | `thiserror` (library) / `anyhow` (binary) | Jangan `unwrap()` di jalur gameplay; log + pulih |
| Log | bawaan Bevy (`bevy_log`) | Level info rilis, debug saat dev |
| Fisika/tabrak | **Tulis sendiri** AABB sederhana | Ruangan kotak; tidak butuh physics engine. Jangan tambah avian/rapier kecuali terbukti perlu |
| Audio | bawaan Bevy | Suara efek pendek .ogg |
| i18n | Tulis sendiri: tabel kunci→teks dari JSON | Hindari crate i18n berat |
| Android build | `cargo-ndk` + Gradle wrapper tipis + GameActivity | Lihat Bagian 17 |
| JDK / SDK / NDK | JDK 17, Android SDK platform 35, NDK 27 | Kunci di devcontainer + `android/gradle.properties` |

Devcontainer Codespace (`.devcontainer/devcontainer.json`) harus memasang: Rust stable + target `aarch64-linux-android`, `cargo-ndk`, JDK 17, Android SDK 35, NDK 27, dan ekstensi rust-analyzer. Sediakan `scripts/setup.sh` idempoten dan `scripts/build-apk.sh`.

## 4. Struktur folder repo

```text
it-sims/
├─ SPESIFIKASI-AI.md          # dokumen ini
├─ DECISIONS.md               # keputusan AI di luar spesifikasi
├─ Cargo.toml  Cargo.lock  rust-toolchain.toml
├─ .devcontainer/devcontainer.json
├─ scripts/ setup.sh  build-apk.sh  test.sh
├─ src/
│  ├─ main.rs                 # App Bevy, plugin, state awal
│  ├─ lib.rs                  # agar logika bisa di-unit-test
│  ├─ states.rs               # GameState
│  ├─ save/        mod.rs model.rs migrate.rs storage.rs
│  ├─ i18n/        mod.rs
│  ├─ settings/    mod.rs     # preset grafik, bahasa, volume
│  ├─ player/      mod.rs controller.rs touch.rs interact.rs
│  ├─ world/       mod.rs noc_room.rs office_room.rs lighting.rs props.rs
│  ├─ devices/     mod.rs catalog.rs spawn.rs led.rs   # katalog 58 aset
│  ├─ career/      mod.rs xp.rs reputation.rs salary.rs promotion.rs company.rs
│  ├─ shift/       mod.rs clock.rs schedule.rs recap.rs
│  ├─ incidents/   mod.rs generator.rs definitions.rs sla.rs
│  ├─ network/     mod.rs model.rs validate.rs simulate.rs explain.rs  # inti edukasi
│  ├─ config_ui/   mod.rs forms.rs terminal.rs map.rs dashboard.rs
│  ├─ minigames/   mod.rs fiber.rs sfp.rs cable.rs psu.rs
│  ├─ education/   mod.rs curriculum.rs glossary.rs sandbox.rs exam.rs
│  ├─ tutorial/    mod.rs
│  ├─ ui/          mod.rs hud.rs menus.rs dialogs.rs theme.rs
│  └─ audio/       mod.rs
├─ assets/
│  ├─ models/      *.gltf + textures/     # 58 aset dari assets-buatan
│  ├─ data/        incidents.ron curriculum.ron glossary.json devices.ron companies.ron
│  ├─ i18n/        id.json en.json
│  ├─ audio/       *.ogg
│  └─ fonts/
├─ android/        # proyek Gradle tipis, AndroidManifest, GameActivity
├─ docs/           cek-merek.md  tes-perangkat.md
└─ tests/          validate_network.rs save_migrate.rs xp_curve.rs
```

Aturan struktur: `network/` tidak boleh bergantung pada Bevy UI (murni logika, bisa di-unit-test). `incidents/` menghasilkan definisi insiden dari data + seed, bukan hardcode per insiden di kode UI.

## 5. Arsitektur ECS dan state

Plugin per modul: `SavePlugin, SettingsPlugin, PlayerPlugin, WorldPlugin, DevicesPlugin, CareerPlugin, ShiftPlugin, IncidentsPlugin, ConfigUiPlugin, MinigamesPlugin, EducationPlugin, TutorialPlugin, UiPlugin, AudioPlugin`. `main.rs` hanya merakit plugin dan resource awal.

`GameState` (Bevy `States`):

```text
Boot -> MainMenu -> SlotSelect -> CharacterCreate (nama, jalur NOC/Kantor, bahasa)
     -> Tutorial -> Shift (sub-state: Briefing, Working, Paused, Recap)
     -> Sandbox / Glossary / Settings (bisa dibuka dari menu & pause)
     -> PromotionExam -> CompanyTransfer (resign/lamar/wawancara)
     -> Fired (reputasi habis) -> MainMenu
```

Komponen inti: `Player`, `Interactable { id, kind, radius }`, `Device { catalog_id, network_node }`, `LedIndicator { device, port, state }`, `IncidentMarker`, `NpcFree` tidak ada. Resource inti: `SaveData`, `Settings`, `Career`, `ShiftClock`, `IncidentQueue`, `NetworkState`, `Locale`. Event: `IncidentSpawned, IncidentResolved, IncidentFailed, ConfigApplied, XpGained, ReputationChanged, ShiftEnded, PromotionReady`.

Sistem berjalan per state dengan `run_if(in_state(...))`; sistem simulasi jaringan berjalan di `FixedUpdate` (mis. 4 Hz untuk trafik/alert), render dan input di `Update`.

## 6. Kontrol orang pertama (landscape dua tangan)

- Kiri bawah: joystick virtual untuk jalan (maju/mundur/strafe), kecepatan jalan 2,2 m/detik, lari opsional tombol tahan 3,6 m/detik (tidak ada stamina).
- Kanan layar: geser untuk melihat (yaw + pitch terbatas ±80°), sensitivitas bisa diatur.
- Tengah: crosshair kecil; objek interaktif dalam jarak ≤2,2 m dan di tengah pandangan menampilkan prompt (“Ketuk: periksa OLT”, kunci i18n).
- Kanan bawah: tombol **Interaksi** besar; tombol sekunder **Alat** (pilih alat kerja) dan **Peta/Terminal** (buka dashboard/peta jaringan).
- Tabrak dinding/perabot: AABB sederhana, pemain tidak bisa menembus rack/meja/dinding; tinggi mata 1,65 m; tidak ada lompat (tidak dibutuhkan, hindari bug).
- Saat form config/terminal terbuka: kontrol jalan mati, UI mengambil input sentuh; tombol tutup selalu terlihat; game pause untuk timer SLA? **Tidak** — timer tetap jalan saat config (tekanan nyata), tetapi pause menu menghentikan semuanya.
- Dukung juga keyboard+mouse di desktop untuk tes (WASD + mouse), di belakang `#[cfg(not(target_os = "android"))]` atau runtime check.

## 7. Ruangan NOC (dan kantor)

Ruang NOC contoh v0.1 (ukuran ±10×7 m): pintu masuk, meja NOC 2 kursi, layar monitoring dinding (dashboard hidup: grafik trafik, status tower/backbone/server/UPS/suhu), 2 rack 42U berisi router/switch/OLT/server/UPS/patch panel dari katalog aset, cable tray, AC, tabung pemadam, rak alat kerja (laptop, cable tester, OPM, VFL, splicer, multimeter, tang crimping, obeng). LED perangkat berubah warna/kedip mengikuti `NetworkState` (hijau normal, kuning peringatan, merah LOS/down). Alert visual muncul di peta jaringan dan LED, bukan cuma teks.

Pencahayaan: satu directional/ambient lembut + lampu ruangan; bayangan hanya preset Tinggi (dan sebagian Sedang). Material PBR dari glTF; hindari post-processing mahal di Rendah. Siang/malam mengubah cahaya jendela dan lampu (shift malam lebih gelap, layar lebih menonjol).

Ruang kantor (Milestone 6): meja karyawan tanpa orang, PC, printer, AP plafon, switch kecil, ruang server kecil; tiket masuk sebagai teks.

## 8. Satu shift, insiden, dan task harian

Alur shift wajib persis ini:

1. **Briefing masuk:** jam, perusahaan, jabatan, target hari ini, insiden tertunda.
2. **Cek dashboard awal** (task rutin, XP kecil).
3. **Alert/tiket masuk bertahap**, prioritas ringan→mayor, tiap insiden punya timer SLA dan dampak reputasi.
4. **Diagnosis:** peta jaringan, ping, traceroute, log, grafik trafik, status LED, alat ukur (OPM untuk redaman, cable tester untuk kabel).
5. **Tindakan:** jalan ke perangkat, mini-game tangan bila fisik (fiber/SFP/kabel/PSU), lalu config bebas bila logis.
6. **Verifikasi:** simulasi menunjukkan trafik pulih/pelanggan online; pemain menutup tiket.
7. **Pulang:** rekap shift (insiden selesai/gagal, XP, gaji hari itu, reputasi, catatan mentor), lalu hari berikutnya / ujian promosi / pindah perusahaan bila syarat terpenuhi.

Jam shift: 1 hari game = 1 shift; durasi nyata target 8–15 menit per shift (jam game berjalan dipercepat, mis. 1 detik nyata = 1 menit game untuk shift 8 jam ≈ 8 menit). Shift malam: alert lebih sedikit tapi lebih berat, gaji lembur lebih besar.

**Generator task harian:** seed = hash(slot_id, hari_ke, perusahaan_id). Dari seed dihasilkan: daftar insiden (jenis dari pool sesuai jabatan, variabel acak: subnet, VLAN ID, tower, nama pelanggan fiktif, penyebab, alat/merek), cuaca, kejadian khusus (VIP, audit, listrik). Hari yang sama di slot yang sama selalu menghasilkan task yang sama (anti save-scumming XP), hari berbeda variabel berubah.

**Jaringan hidup:** pelanggan/ONT dan tower adalah entitas berstatus di dashboard/peta (online/gangguan/offline/komplain/diperbaiki, sinyal, latency, trafik, penyebab). Cuaca hujan/badai/panas dan listrik tegangan turun/padam berpengaruh nyata ke redaman fiber, sinyal/loss tower, suhu perangkat, UPS/genset, dan komplain pelanggan selama shift; hasilnya disinkronkan ke `NetworkState`. Pemain memperbaiki pelanggan/tower jarak jauh dan menangani genset/UPS dari dashboard; insiden aktif menempel ke pelanggan/tower terkait dan reputasi berubah dari komplain/perbaikan.

**IT kantor hidup:** karyawan adalah data+tiket teks tanpa NPC 3D, bertingkat 1/2/4 lantai menurut perusahaan. Tiap lantai punya WiFi/AP, rapat terjadwal, dan printer antrean/kertas/toner; tangga/lift memindah lantai aktif tanpa render ruangan bertumpuk. Rapat dilindungi reservasi QoS agar tidak putus selama AP/listrik hidup. Server file/email punya beban, antrean, gangguan, dan pemulihan bertahap. Phishing yang diabaikan bisa menjadi ransomware; penanganan edukatifnya isolasi, reset password+MFA, lalu restore backup. Semua keadaan disinkronkan ke `NetworkState`, dashboard/HUD/rekap, dan save; simulasi tick 1 detik dengan populasi/tiket dibatasi agar ringan.

Pool insiden per jabatan (minimal, dari NOC-INSIDEN.md):

- **Junior NOC:** monitor dashboard+catat alert+buat tiket; ping/traceroute pelanggan putus; ONT pelanggan hang/LOS (restart & diagnosis jarak jauh dari NOC; router hanya core/edge di ruang NOC); AP offline (cek PoE/kabel); DNS salah (ping IP bisa, web tidak bisa); kabel LAN longgar LED mati; eskalasi dengan catatan diagnosis.
- **NOC Engineer:** OLT LOS merah (redaman/konektor); VLAN salah; IP bentrok; gateway di luar subnet; bandwidth penuh jam sibuk (QoS); SFP rusak; latency tinggi (cari hop); DHCP pool habis; channel AP bertabrakan.
- **Senior NOC:** backbone putus + failover; routing loop; DDoS (filter/rate-limit); listrik padam (UPS/genset, hemat daya); cuaca buruk link beruntun; kapasitas OLT penuh (rencana PON baru); penarikan jalur baru pelanggan korporat.
- **Kepala NOC:** insiden mayor multi-tower; audit config seluruh jaringan; anggaran upgrade alat (pilih model sesuai skala); jadwal shift & pembagian insiden; negosiasi pindah perusahaan.
- **Task rutin harian:** cek dashboard awal, rekap akhir, backup config, cek suhu/UPS/stok SFP-kabel, update dokumentasi topologi/IP, latihan sandbox/glosarium (XP edukasi).

Tiap definisi insiden di `assets/data/incidents.ron` berisi: id, jabatan_min, kategori, gejala (kunci i18n), penyebab_mungkin[], langkah_diagnosis_benar[], jenis_perbaikan (fisik/config/campuran), validasi yang dipakai, xp_dasar, sla_menit, dampak_reputasi, penjelasan_mentor (kunci i18n), kurikulum_terkait.

## 9. XP, reputasi, gaji, promosi, dipecat, pindah perusahaan

- **XP lama dan sulit semua tingkat.** Acuan kurva (total XP kumulatif untuk *siap ujian* promosi, diperpanjang 1 Jan 2027 agar tidak cepat tamat): Junior→Engineer 5.000 XP; Engineer→Senior 16.000 XP; Senior→Kepala 38.000 XP. XP per task: rutin 5–15, junior 20–50, engineer 60–120, senior 150–300, mayor 400+. Simulasi karier sempurna hanya dari shift: Kepala NOC mulai shift 97 dan Kepala kantor shift 111 (sebelumnya 58/79), tiap jabatan 28-39 shift. Itu disengaja, dengan variasi insiden tiap jabatan/perusahaan agar tidak grind task yang sama.
- **Pengulangan mengecil:** XP task jenis sama dalam 7 hari terakhir dikali `0.7^n` (n = jumlah pengulangan), minimum 20% XP dasar. Task sulit/config benar tanpa bantuan/pertama kali jenis itu: bonus ×1,5. Gagal SLA: XP 0 untuk task itu.
- **Reputasi** 0–100, mulai 70. Selesai sebelum SLA +1..+3 (sesuai berat), lewat SLA −3..−8, insiden mayor gagal −15, config merusak jaringan lain −5. Reputasi 0 = **dipecat** (state Fired; karakter bisa melamar perusahaan lain dengan reputasi awal lebih rendah, atau slot dihapus pemain).
- **Gaji** per shift sesuai jabatan+perusahaan (mis. Junior Rp150rb/shift game, naik tiap promosi; angka mata uang game, bukan klaim dunia nyata). Gaji untuk upgrade alat pribadi (OPM lebih akurat, splicer lebih cepat, laptop config membuka fitur terminal) dan biaya ujian/kursus. Alat perusahaan dasar selalu tersedia agar pemain tidak terkunci.
- **Promosi = XP cukup + modul kurikulum jabatan saat ini tuntas (Junior modul 1-2, Engineer 3-7, Senior 8-10) + lulus ujian promosi** 6 tantangan, minimal 4 benar (Bagian 12). Pengulangan task kurikulum adalah latihan tanpa XP agar tidak bisa di-farming. Gagal ujian: tetap jabatan lama, reputasi −2, boleh ujian lagi setelah +600 XP. Sesudah Kepala, tingkat penguasaan naik tiap +15.000 XP dan upgrade anggaran perusahaan punya 5 level berharga naik, jadi kegiatan akhir tetap ada.
- **Pindah perusahaan** (terbuka setelah Engineer): resign → daftar lowongan (3 perusahaan fiktif berbeda skala: ISP lokal kecil, ISP kota menengah, carrier besar) → wawancara berupa 3 skenario config/diagnosis → tawaran gaji sesuai hasil+reputasi → terima: XP/reputasi/gaji dasar ikut, topologi, merek alat dominan, dan pool insiden berubah; perusahaan lama bisa muncul sebagai kompetitor di event. Menolak tawaran tidak dihukum.

## 10. Model jaringan yang disimulasikan

`NetworkState` adalah graf node (router, switch, OLT, AP, server, pelanggan, tower, backbone, internet) dan link (media: LAN/fiber/wireless; kapasitas Mbps; status up/down/degraded; redaman dB untuk fiber; channel untuk wireless). Tiap node punya config: interface[] { ip/prefix, vlan, mode access/trunk, gateway, dns[], dhcp_pool, nat, routes[], qos, ssid/channel/daya (AP), pon_profile (OLT) }.

Simulasi (deterministik, tanpa jaringan sungguhan):

- `ping(src, dst)` → berhasil/gagal + alasan (no route, gateway salah, link down, VLAN beda, IP bentrok, DNS bukan urusan ping IP).
- `traceroute(src, dst)` → daftar hop, berhenti di hop bermasalah.
- `resolve_dns(name)` → berhasil hanya jika DNS terjangkau dan benar.
- `traffic()` → pemakaian per link; link >90% = latency naik, >100% = packet loss.
- Pelanggan “online” jika jalur fisik up + IP valid + gateway benar + route ke internet ada + DNS jalan (untuk status web).

## 11. Config bebas dan aturan validasi (inti edukasi)

Form config per perangkat: IP/prefix, gateway, DNS, VLAN ID + mode port, DHCP pool, route statis, NAT on/off, bandwidth/QoS, SSID/channel/daya AP, profil PON/redaman OLT. Pemain bebas mengisi nilai apa pun yang formatnya valid. Tombol **Terapkan** menjalankan validasi; tombol **Uji** menjalankan ping/traceroute/DNS simulasi sebelum/sesudah.

Aturan validasi wajib (tiap pelanggaran menghasilkan kode error + penjelasan mentor id/en: apa yang salah, gejala, cara memperbaiki):

| Kode | Aturan | Contoh salah | Contoh benar (bebas) |
|---|---|---|---|
| IP_FORMAT | IPv4 valid, prefix /8–/30 untuk LAN | `192.168.1.300/24` | `10.20.30.1/24` |
| IP_CONFLICT | Tidak ada dua interface aktif IP sama di broadcast domain sama | dua router `192.168.1.1` | `172.16.5.1` dan `172.16.5.2` |
| SUBNET_OVERLAP | Subnet interface berbeda di router sama tidak tumpang tindih | `192.168.1.0/24` + `192.168.1.128/25` di router sama | `192.168.1.0/24` + `192.168.2.0/24` |
| GATEWAY_IN_SUBNET | Gateway harus di dalam subnet host dan bukan IP host itu | host `10.0.0.10/24`, gw `10.0.1.1` | host `10.0.0.10/24`, gw `10.0.0.254` |
| GATEWAY_REACHABLE | Gateway harus IP perangkat yang ada & link up | gw menunjuk IP kosong | gw = IP router |
| DNS_REACHABLE | DNS harus terjangkau lewat route | DNS `8.8.8.8` tanpa route internet | DNS server lokal / publik dengan route |
| VLAN_MATCH | Port access pelanggan dan VLAN di switch/router harus konsisten; trunk membawa VLAN yang dipakai | pelanggan VLAN 20, port access VLAN 10 | keduanya VLAN 20 (ID bebas 1–4094) |
| DHCP_POOL | Pool di dalam subnet, tidak mencakup IP statis/gateway, awal<akhir | pool mencakup gateway | pool `.100–.200`, gw `.1` |
| ROUTE_NEXT_HOP | Next-hop route statis harus terjangkau (satu subnet/link up) | next-hop di jaringan asing | next-hop = router tetangga |
| ROUTING_LOOP | Tidak ada loop route A→B→A untuk tujuan sama | dua route saling menunjuk | route mengarah ke backbone |
| NAT_REQUIRED | LAN privat ke internet butuh NAT di router tepi (kecuali perusahaan pakai IP publik, ditandai di data) | LAN `192.168.x` tanpa NAT tidak bisa internet | NAT aktif di router tepi |
| QOS_LIMIT | Total jaminan QoS ≤ kapasitas link | jamin 200 Mbps di link 100 Mbps | total ≤100 Mbps |
| AP_CHANNEL | AP berdekatan tidak satu channel tumpang tindih (2.4GHz pakai 1/6/11) | tiga AP channel 6 berdekatan | channel 1, 6, 11 |
| FIBER_ATTENUATION | Redaman total ≤ batas profil PON (mis. ≤28 dB), konektor bersih | 31 dB / konektor kotor | 22 dB setelah dibersihkan |
| DEVICE_CAPACITY | Jumlah pelanggan/port/throughput ≤ kapasitas model alat | 200 pelanggan di router rumahan | upgrade ke model kantor/carrier |

Penilaian insiden config: **lulus jika simulasi tujuan tercapai** (pelanggan online, trafik pulih, tidak merusak node lain), berapa pun IP/VLAN yang dipilih pemain. Nilai tambah: rapi (dokumentasi IP terisi), hemat (tidak over-provision), cepat. Setiap kegagalan menampilkan penjelasan mentor, bukan sekadar “salah”.

Unit test wajib di `tests/validate_network.rs` untuk tiap kode di atas: satu kasus salah, satu kasus benar dengan IP non-template (mis. `10.77.3.0/24`, VLAN 777).

## 12. Kurikulum edukasi, sandbox, ujian, glosarium

Kurikulum bertahap memakai 10 modul di `NOC-KURIKULUM.md` dan task implementasi detail di `NOC-TASK-KURIKULUM.md` (30 task, 3 per modul). Tiap modul: teori singkat 1 layar, contoh, latihan terbimbing, insiden shift, ujian/sandbox variasi, kuis 3 soal. Setiap task wajib menyebut tujuan belajar, ID file aset persis dari katalog 58 model, zona ruangan, langkah pemain orang pertama, config bebas, validasi logika jaringan, kesalahan umum/penjelasan mentor, kriteria lulus, XP, dan variabel pengulangan. Alat yang belum ada modelnya harus ditandai sebagai node/UI atau kebutuhan aset berikutnya, bukan dianggap aset fisik tersedia.

1. Dasar jaringan 2. IP & subnetting 3. Switching & VLAN 4. Routing & NAT
5. Wireless 6. Fiber & OLT/GPON 7. Monitoring & troubleshooting
8. Keamanan & DDoS 9. Kapasitas & QoS 10. Redundansi & insiden mayor

Modul/task karier terbuka sesuai jabatan (Junior: Modul 1–2; Engineer: Modul 3–7; Senior: Modul 8–10; Kepala: semua + audit/anggaran/insiden mayor). Teori modul berikutnya boleh dibaca lebih awal, tetapi insiden kariernya tetap terkunci jabatan. **Sandbox bebas:** topologi kecil bisa diubah, config bebas tanpa timer/SLA, tombol ping/traceroute/trafik, reset kapan saja; tidak memengaruhi karier kecuali XP edukasi harian dibatasi. **Ujian promosi:** 3–5 insiden campuran tanpa panduan/mentor, dinilai kecepatan, ketepatan diagnosis (langkah tidak relevan mengurangi nilai), config valid, tidak merusak jaringan lain; lulus ≥70. **Glosarium** dua bahasa bisa dibuka kapan saja saat shift (pause), istilah: subnet, gateway, VLAN, trunk, PON, redaman, SLA, failover, QoS, dll.

## 13. Aset: 58 model, katalog, cara memuat glTF

Aset ada di `assets-buatan/` proyek pemilik (zip `it-sims-aset-model.zip`): tiap model `.gltf` (buffer tertanam, tekstur PNG di `textures/`) + `.obj/.mtl` cadangan. Satuan meter, Y ke atas, muka +Z, origin tengah alas. Salin ke repo `assets/models/` apa adanya; jangan ubah nama file. Muat dengan `AssetServer::load("models/router-carrier.gltf#Scene0")`, spawn sebagai `SceneRoot` (sesuaikan API versi Bevy terkunci), skala 1.0 (sudah meter), rotasi muka menghadap pemain/koridor.

Splitter PLC 1:4/1:8/1:16 memakai insertion loss nominal game 7,2/10,5/13,8 dB; nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti, rentang antarprodusen/grade/konektor kira-kira 1:4 6,8–7,4 dB, 1:8 10,0–10,7 dB, 1:16 13,2–14,0 dB. ONT aktif hanya satu: Zetia ZX-ONT F663 (`ont-zetia-f663`), referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia, ditangani remote dari NOC.

Katalog wajib di `assets/data/devices.ron` + `src/devices/catalog.rs`: id file, merek, nama model, tier, kategori, kapasitas (port, throughput Mbps, pelanggan maks, PON), harga game, konsumsi daya, fitur config yang didukung. Pemilihan alat dinilai sesuai skala (DEVICE_CAPACITY).

| File | Merek | Model | Tier |
|---|---|---|---|
| router-rumahan | TepiLink | Pemanah AX23 | rumahan |
| router-budget | Tendara | T3R AC1200 | rumahan |
| router-kantor | MakroTrik | hAP ac3 | kantor |
| router-smb | DeLinka | DL-R1750 | kantor/SMB |
| router-enterprise | Siska | XR9000 | enterprise |
| router-carrier | Junipir | JR-MX900 | carrier/ISP |
| switch-rumahan | TepiLink | SG108 | rumahan |
| switch-budget | Tendara | SG5 | rumahan |
| switch-kantor | MakroTrik | CRS327-24G | kantor |
| switch-smb | NetRoda | NR-GS16P | kantor/SMB |
| switch-enterprise | Siska | Katalis 48G | enterprise |
| switch-carrier | Junipir | JR-EX48 | carrier/ISP |
| olt-sidata | SiData | CD-OLT4 | rumahan |
| olt-kecil | Wahwei | MA5604T | kecil |
| olt-fokushis | FokusHis | FH-OLT4 | kantor/SMB |
| olt-esgeku | EsGeKu | HQ-OLT8 | kantor/SMB |
| olt-visol | Visol | VS-OLT8 | kantor/SMB |
| olt-smb | Zetia | ZX-OLT8 | kantor/SMB |
| olt-kantor | Wahwei | MA5612T | kantor |
| olt-enterprise | Wahwei | MA5616T | enterprise |
| olt-carrier-serat | SeratRumah | SR-OLT16 | carrier/ISP |
| olt-nokiya | Nokiya | NK-OLT16 | carrier/ISP |
| olt-bedekom | BeDeKom | BD-OLT16 | carrier/ISP |
| olt-carrier | Zetia | ZX-OLT32 | carrier/ISP |
| ap-rumahan | TepiLink | Deko M4 | rumahan |
| ap-kantor | MakroTrik | cAP ax | kantor |
| ap-smb | Yunikita | YK-AP Lite | kantor/SMB |
| ap-enterprise | Siska | AirAP 900 | enterprise |
| ap-enterprise-aroeba | Aroeba | AB-AP635 | enterprise |
| ap-outdoor | Yunikita | YK-AP Outdoor 5 | carrier/ISP |
| laptop-config | TeknoKit | TK-Book 14 | alat kerja |
| cable-tester | KabelPro | KP-CT200 | alat kerja |
| tang-crimping | KabelPro | KP-CR45 | alat kerja |
| obeng-set | TeknoKit | TK-OB12 | alat kerja |
| optical-power-meter | SeratPro | SP-OPM60 | alat kerja |
| vfl-laser | SeratPro | SP-VFL30 | alat kerja |
| splicer-fiber | SeratPro | SP-FS60 | alat kerja |
| multimeter | KabelPro | KP-MM87 | alat kerja |
| rack-42u | RackPro | RP-R42U | pendukung |
| server-rackmount | RackPro | RP-SV2U | pendukung |
| ups-rackmount | RackPro | RP-UPS3K | pendukung |
| patch-panel | RackPro | RP-PP24 | pendukung |
| modul-sfp | RackPro | RP-SFP10G | pendukung |
| kabel-set | RackPro | RP-Kabel Kit | pendukung |
| ont-zetia-f663 | Zetia | ZX-ONT F663 | pelanggan jarak jauh |
| splitter-1x4 | SeratPro | SP-SPL4 | distribusi fiber |
| splitter-1x8 | SeratPro | SP-SPL8 | distribusi fiber |
| splitter-1x16 | SeratPro | SP-SPL16 | distribusi fiber |
| odp | SeratPro | SP-ODP16 | distribusi fiber |
| panel-distribusi-fiber | RackPro | RP-ODF24 | distribusi fiber |
| meja-noc | RackPro | RP-Desk NOC | pendukung ruangan |
| kursi-noc | TeknoKit | TK-Chair Pro | pendukung ruangan |
| layar-dashboard | TeknoKit | TK-Wall 55 | pendukung ruangan |
| pdu-rack | RackPro | RP-PDU8 | pendukung ruangan |
| genset | RackPro | RP-GEN20 | pendukung ruangan |
| ups-tower | RackPro | RP-UPS6K | pendukung ruangan |
| kabel-patch-terpisah | RackPro | RP-Patch 2m | kabel interaktif |
| kabel-fiber-terpisah | SeratPro | SP-Fiber 3m | kabel interaktif |

Catatan jujur aset: tekstur PBR prosedural (bukan scan foto), kabel bawaan sebagian mesh terpasang permanen — untuk mini-game cabut-pasang pakai kabel interaktif terpisah `kabel-patch-terpisah`/`kabel-fiber-terpisah`; jangan mengklaim fotorealistik. Segitiga per model ±1.700–36.000; satu ruangan hanya spawn sebagian model, jangan spawn 58 sekaligus. Preset Rendah: tekstur diturunkan/di-mipmap, sembunyikan detail mikro bila memungkinkan, batasi lampu berbayang.

Aset bebas ruangan (opsional, lisensi CC BY 4.0 wajib kredit bila dipakai): Vinish.Dev server room di folder pemilik `assets-bebas/`; bila dipakai, kredit di layar About + `docs/kredit-aset.md`. Default: pakai aset buatan sendiri.

## 14. Preset grafik, suara, bahasa, tutorial, simpan

- **Preset Rendah:** resolusi render 0.75×, tanpa bayangan dinamis, tekstur maks 256px, anti-alias mati/FXAA ringan, lampu sederhana, target 30 FPS HP kentang.
- **Preset Sedang:** resolusi 0,85× + resolusi dinamis (turun bertahap saat FPS < 50), bayangan 1024 dua cascade jarak maks 20 m, dua lampu titik, tekstur 512px, FXAA (tanpa MSAA; target ~60 FPS di Helio G85/Mali-G52).
- **Preset Tinggi:** resolusi 1.0×, bayangan 2048, tekstur penuh, MSAA bila GPU sanggup.
- Deteksi awal: pilih Sedang, turunkan otomatis bila FPS <25 selama 10 detik (beri tahu pemain, bisa dimatikan).
- **Suara efek saja, tanpa musik:** klik UI, alert, LED/error beep, colok kabel, sukses, gagal, kipas rack ambient pelan (bisa dimatikan). File .ogg pendek, lisensi jelas, volume di pengaturan. Jangan pakai suara berhak cipta.
- **Bahasa:** `assets/i18n/id.json` dan `en.json`, kunci sama persis; tes otomatis memastikan tidak ada kunci hilang. Bahasa awal mengikuti pilihan karakter, bisa diganti di pengaturan tanpa restart.
- **Tutorial:** shift pertama terpandu langkah demi langkah (jalan, lihat, interaksi, buka dashboard, ping, config satu insiden mudah, tutup tiket, pulang), bisa dilewati setelah 1× selesai, bisa diulang dari menu.
- **Simpan progres:** banyak slot (minimal 5) karakter; tiap slot: nama, jalur, perusahaan, jabatan, XP, reputasi, gaji/uang, hari, alat pribadi, kurikulum selesai, pengaturan per slot bila perlu, `save_version`, waktu simpan. Simpan otomatis di akhir shift + tombol simpan manual di pause. Lokasi: direktori data aplikasi Android (bukan folder publik). Ekspor/impor save sebagai file JSON opsional di v1.0.

## 15. UI/UX

HUD shift: jam + sisa shift, alert aktif (ikon+prioritas+SLA), XP bar jabatan, reputasi, uang, tombol peta/terminal/glosarium/pause. Dashboard dinding & terminal: peta jaringan (node berwarna status), grafik trafik, daftar alert, log. Form config: field jelas berlabel dunia nyata, validasi format langsung, pesan mentor saat salah, tombol Terapkan/Uji/Tutup. Semua tombol sentuh minimal 48dp, teks terbaca di HP 6 inci landscape, kontras cukup, jangan terlihat AI slop: palet konsisten (gelap netral + aksen teal/oranye), font satu keluarga, ikon garis sederhana buatan sendiri.

## 16. Mini-game tangan

- **Fiber:** pilih konektor → bersihkan (geser) → colok SC/APC (tahan & sejajarkan) → cek OPM (redaman turun). Salah urutan = redaman tetap tinggi, mentor menjelaskan.
- **SFP:** matikan port → lepas bail handle → cabut modul rusak → pasang modul baru → nyalakan → cek link/LED.
- **Kabel LAN:** cable tester menunjukkan pair putus → crimping ulang urutan warna T568B (edukasi) → tes ulang.
- **PSU/UPS:** pindah beban, urutan nyala perangkat (core dulu, akses terakhir).
Mini-game singkat 15–45 detik, bisa gagal tanpa game over (ulang, SLA jalan terus), tidak ada QTE refleks cepat yang menghukum HP lambat.

## 17. Build APK (cargo-ndk + Gradle)

1. `rustup target add aarch64-linux-android`; pasang `cargo-ndk`.
2. Proyek `android/` Gradle tipis memakai GameActivity (ikuti contoh mobile resmi Bevy versi terkunci), `AndroidManifest.xml`: landscape, `android:screenOrientation="landscape"`, tanpa izin internet (`INTERNET` tidak diminta — offline penuh), minSdk 28, targetSdk 35.
3. Build library: `cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release` (sesuaikan nama paket), lalu `./gradlew assembleRelease` / `bundleRelease`.
4. Aset `assets/` ikut terkemas dan terbaca Bevy di Android (uji jalur aset di perangkat nyata, bukan cuma desktop).
5. Signing: keystore di luar repo; CI/Codespace memakai Secrets; build debug untuk tes harian, release bertanda tangan untuk rilis.
6. `scripts/build-apk.sh` melakukan semua langkah + mencetak path APK + ukuran. Target APK <150 MB; bila lebih, kompres tekstur/aset sebelum menambah fitur.
7. Tes perangkat: minimal 1 HP kentang (RAM 3–4 GB) + 1 HP menengah; catat FPS preset, waktu loading, crash, di `docs/tes-perangkat.md`.

## 18. Urutan pengerjaan per milestone, kriteria selesai, cara tes

AI wajib berhenti di akhir tiap milestone, melaporkan: yang dikerjakan, file berubah, hasil `cargo test`, hasil build, cara pemilik mengetes di HP, dan risiko tersisa. Lanjut hanya setelah pemilik bilang lanjut/gas.

### Milestone 0 — Persiapan repo & Codespace
Kerja: repo, devcontainer, `rust-toolchain.toml`, struktur folder Bagian 4, salin aset 58 model + dokumen ini, `DECISIONS.md`, script setup/build/test, CI `cargo fmt --check`, `cargo clippy`, `cargo test`.
Selesai jika: Codespace baru bisa dibuka dan `scripts/setup.sh` + `cargo test` hijau tanpa langkah manual tersembunyi. Tes: clone bersih → setup → test.

### Milestone 1 — Fondasi v0.1 (jalan di ruangan, satu insiden)
Kerja: Bevy landscape, state menu→slot→buat karakter (jalur NOC dulu, kantor ditandai “segera” sampai M6)→tutorial singkat→shift; kontrol orang pertama sentuh+desktop; ruang NOC dengan rack/router/switch/OLT/AP dari katalog; LED dasar; satu insiden config bebas (DNS salah) dengan validasi DNS_REACHABLE + penjelasan mentor; simpan/load slot; preset grafik dasar; i18n id/en untuk UI yang ada.
Selesai jika: APK debug terpasang di HP pemilik, bisa jalan di ruangan, menyelesaikan insiden dengan IP/DNS pilihan bebas yang logis, tutup shift, keluar-masuk game progres tetap. Tes: `cargo test`, build APK, tes manual checklist di `docs/tes-perangkat.md`.

### Milestone 2 — Mesin jaringan & config bebas penuh
Kerja: `network/` lengkap (model, validate semua kode Bagian 11, simulate ping/traceroute/DNS/trafik, explain), form config semua perangkat, terminal ping/traceroute/log, peta jaringan, dashboard hidup.
Selesai jika: semua unit test validasi lulus termasuk IP non-template; insiden VLAN/IP bentrok/gateway/DHCP bisa diselesaikan dengan banyak jawaban benar berbeda. Tes: `tests/validate_network.rs` + skenario manual 5 config berbeda.

### Milestone 3 — Shift penuh, task harian, XP/reputasi/gaji
Kerja: generator task harian ter-seed, pool insiden Junior+Engineer, SLA, XP lama-sulit + pengulangan mengecil, reputasi/dipecat, gaji+upgrade alat, rekap shift, shift malam, task rutin.
Selesai jika: 3 shift berurutan bisa dimainkan, task berulang variabel berubah, XP sesuai kurva Bagian 9 (tes `xp_curve.rs`), reputasi 0 memicu dipecat. Tes: simulasi 20 shift otomatis (headless) mencatat XP/reputasi masuk akal, tidak promosi terlalu cepat.

### Milestone 4 — Edukasi expert, sandbox, ujian promosi
Kerja: kurikulum 10 modul dan 30 task di `NOC-TASK-KURIKULUM.md`, glosarium, sandbox, ujian promosi Junior→Engineer→Senior→Kepala, pool insiden Senior+Kepala, mini-game fiber/SFP/kabel/PSU.
Selesai jika: pemain bisa belajar modul, latihan sandbox tanpa hukuman, ujian tanpa panduan menentukan promosi. Tes: selesaikan 1 modul, 1 sandbox, lulus & gagal ujian.

### Milestone 5 — Pindah perusahaan & variasi
Kerja: resign/lamar/wawancara/tawaran, 3 perusahaan fiktif beda skala/topologi/merek dominan, event cuaca/listrik/DDoS/VIP/audit/penarikan jalur baru, anggaran upgrade Kepala NOC.
Selesai jika: pindah perusahaan mengubah topologi+pool insiden, XP/reputasi ikut, perusahaan lama bisa jadi kompetitor. Tes: pindah 1×, main 1 shift di perusahaan baru.

### Milestone 6 — Jalur IT kantor lengkap
Kerja: ruang kantor, tiket karyawan (teks), insiden kantor (PC/printer/AP/switch/server), progresi jabatan kantor sejajar, memakai mesin yang sama.
Selesai jika: karakter jalur kantor bisa main shift penuh sampai promosi pertama. Tes: 2 shift kantor + 1 ujian.

### Milestone 7 — Poles & rilis v1.0
Kerja: preset grafik final + auto-turun, suara efek lengkap, tutorial final, About/kredit aset, `docs/cek-merek.md`, APK release bertanda tangan, tes HP kentang+menengah, perbaiki crash/loading.
Selesai jika: APK release terpasang bersih, offline (mode pesawat) semua fitur jalan, tidak ada izin internet, checklist rilis hijau, pemilik menyetujui nama/merek sebelum publik.

## 19. Prompt siap tempel untuk AI Codespace per tahap

Tempel satu prompt per tahap. Selalu sertakan file ini di repo.

**Prompt awal (Milestone 0):**
```text
Baca SPESIFIKASI-AI.md sampai habis. Itu sumber kebenaran tunggal; aturan keras di Bagian 2 tidak boleh dilanggar. Kerjakan Milestone 0 saja. Verifikasi versi stabil Bevy terbaru, kunci satu versi + Cargo.lock. Buat devcontainer, struktur folder Bagian 4, script setup/build/test, CI fmt/clippy/test. Jangan buat gameplay dulu. Di akhir laporkan file yang dibuat, hasil cargo test, dan cara saya mengetes. Berhenti dan tunggu saya bilang lanjut.
```

**Prompt Milestone 1:**
```text
Baca lagi SPESIFIKASI-AI.md Bagian 5-8, 13-15, 17-18. Kerjakan Milestone 1 saja: fondasi Bevy landscape, menu/slot/buat karakter jalur NOC, kontrol orang pertama sentuh dua tangan + desktop, ruang NOC memakai aset glTF katalog Bagian 13, satu insiden DNS salah dengan config bebas dinilai logika (bukan template), simpan/load, preset grafik dasar, i18n id/en. Build APK debug dan beri langkah pasang di HP Android saya. Laporkan kriteria selesai Milestone 1 satu per satu dengan bukti tes. Berhenti, tunggu lanjut.
```

**Prompt Milestone 2:**
```text
Kerjakan Milestone 2 saja sesuai SPESIFIKASI-AI.md Bagian 10-11. Buat modul network murni (model, validate semua kode, simulate ping/traceroute/DNS/trafik, explain mentor id/en), form config, terminal, peta jaringan, dashboard. Wajib unit test tiap kode validasi dengan contoh benar ber-IP non-template. Buktikan insiden yang sama bisa lulus dengan beberapa IP/VLAN berbeda yang logis. Laporkan hasil cargo test. Berhenti, tunggu lanjut.
```

**Prompt Milestone 3:**
```text
Kerjakan Milestone 3 saja sesuai Bagian 8-9. Generator task harian ter-seed, pool insiden Junior+Engineer, SLA, XP lama sulit semua tingkat + pengulangan mengecil, reputasi/dipecat, gaji/upgrade alat, rekap shift, shift malam. Jalankan simulasi headless 20 shift dan laporkan kurva XP-nya; promosi tidak boleh tercapai dalam 1-2 shift. Berhenti, tunggu lanjut.
```

**Prompt Milestone 4:**
```text
Kerjakan Milestone 4 saja sesuai Bagian 12 dan 16: kurikulum 10 modul dan 30 task di `NOC-TASK-KURIKULUM.md`, glosarium id/en, sandbox bebas, ujian promosi tanpa panduan, pool insiden Senior+Kepala, mini-game fiber/SFP/kabel/PSU. Buktikan lulus dan gagal ujian sama-sama bekerja. Berhenti, tunggu lanjut.
```

**Prompt Milestone 5:**
```text
Kerjakan Milestone 5 saja sesuai Bagian 9: pindah perusahaan (resign, lowongan 3 perusahaan fiktif, wawancara skenario, tawaran gaji), topologi dan merek dominan berubah, XP/reputasi ikut, event cuaca/listrik/DDoS/VIP/audit/penarikan jalur baru. Tes pindah perusahaan lalu main satu shift. Berhenti, tunggu lanjut.
```

**Prompt Milestone 6:**
```text
Kerjakan Milestone 6 saja: jalur IT kantor lengkap memakai mesin yang sama (ruang kantor tanpa NPC, tiket karyawan teks, insiden PC/printer/AP/switch/server, progresi jabatan kantor). Jangan mengubah aturan NOC yang sudah jalan; jalankan semua tes lama. Berhenti, tunggu lanjut.
```

**Prompt Milestone 7:**
```text
Kerjakan Milestone 7 saja: poles preset grafik + auto-turun FPS, suara efek tanpa musik, tutorial final, About/kredit aset, docs/cek-merek.md, APK release bertanda tangan tanpa izin internet, tes mode pesawat dan HP kentang. Jangan publish ke mana pun; serahkan APK dan checklist rilis ke saya untuk persetujuan nama/merek.
```

**Prompt perbaikan bug (kapan saja):**
```text
Ada bug: [jelaskan gejala, langkah reproduksi, HP/Android, preset grafik]. Baca SPESIFIKASI-AI.md bagian terkait, buat tes yang mereproduksi bug dulu, perbaiki sekecil mungkin tanpa melanggar aturan keras, jalankan cargo test + build APK debug, laporkan penyebab dan bukti perbaikan. Jangan sekalian menambah fitur.
```

## 20. Definisi “selesai” global dan hal yang belum diputuskan

Game dianggap selesai 1.0 jika: dua jalur lengkap, NOC empat tingkat + pindah perusahaan, config bebas tervalidasi logika, kurikulum+sandbox+ujian, task harian berulang XP lama-sulit, offline tanpa iklan, id/en, preset grafik, APK release lulus tes perangkat, cek merek disetujui pemilik.

Belum diputuskan pemilik (AI jangan mengarang sebagai keputusan final; pakai default spesifikasi dan catat di DECISIONS.md): nama perusahaan fiktif final, angka gaji persis, apakah ekspor/impor save masuk 1.0, distribusi rilis (APK langsung vs Play Store). Default: perusahaan ISP lokal/kota/carrier generik, gaji Bagian 9, ekspor save opsional, APK langsung dulu.

## Skill AI pembantu pengerjaan

- Pasang Bevy Skills dari chrisgliddon/bevy-skills di GitHub ke AI coding di Codespace: 32 skill AI agent khusus Bevy 0.20, lisensi MIT, mencakup ECS, rendering PBR, kamera, UI, audio, input, persistence, testing, profiling, migrasi versi. Tujuannya AI paham API Bevy 0.20 dan tidak mengarang API lama.
- Skill pendukung yang ditemukan: rust-bevy-architecture untuk arsitektur ECS, skill Bevy umum opencue/skills.
- Skill buatan Rexxaa: game_development untuk alur membuat game umum, it_sims_game untuk aturan khusus IT SIMS.
- Sebelum memasang skill pihak ketiga, cek ulang lisensi dan isi script-nya; jangan jalankan installer yang belum diperiksa.
