# IT SIMS — Alur Pengerjaan (detail)

> Dokumen utama untuk AI coding di GitHub Codespace adalah **`SPESIFIKASI-AI.md`** di folder ini. File ini ringkasan alur + urutan tahap. Berikan keduanya ke AI; perintahkan kerjakan **satu milestone sekali jalan**, berhenti, laporkan bukti tes, tunggu pemilik bilang lanjut.

## Gambaran game (jangan berubah tanpa persetujuan pemilik)

Game Android 3D orang pertama, landscape dua tangan, Rust + Bevy. Simulator staf IT, dua jalur karier terpisah dipilih di awal: **NOC perusahaan WiFi** (dikerjakan dulu) dan **IT kantor**. Tanpa NPC, fokus insiden + config nyata. Config **bebas sesuka pemain, bukan template** (IP tidak wajib 192.168.1.1), dinilai logika jaringan + penjelasan mentor, edukasi sampai NOC expert. Task berulang tiap hari/shift variabel berubah, **XP lama dan sulit di semua tingkat**, promosi = XP + ujian, reputasi habis dipecat, gaji naik buat upgrade alat, nanti ada **pindah perusahaan**. Satu shift satu hari, shift malam, offline penuh, gratis tanpa iklan, Indonesia/Inggris, suara efek saja, preset grafik rendah/sedang/tinggi, banyak slot karakter, tutorial langkah demi langkah. Aset 58 model buatan sendiri merek plesetan ringan (TepiLink, MakroTrik, Siska, Wahwei, Tendara, DeLinka, NetRoda, Yunikita, Aroeba, Zetia, SeratRumah, Junipir, FokusHis, EsGeKu, Nokiya, BeDeKom, Visol, SiData + alat KabelPro/SeratPro/TeknoKit/RackPro); jangan pakai merek asli; cek merek IT SIMS + plesetan sebelum rilis publik.

## Tahap 0 — Persiapan repo & Codespace
- Repo GitHub baru; simpan `SPESIFIKASI-AI.md` di root; salin aset 58 model ke `assets/models/`.
- Devcontainer: Rust stable (acuan 1.97.1+), Bevy stabil terverifikasi (acuan 0.20.1, kunci satu versi + `Cargo.lock`), target `aarch64-linux-android`, `cargo-ndk`, JDK 17, Android SDK 35, NDK 27.
- Struktur folder, `DECISIONS.md`, `scripts/setup.sh|build-apk.sh|test.sh`, CI fmt/clippy/test.
- **Selesai jika:** Codespace bersih → setup → `cargo test` hijau tanpa langkah manual tersembunyi.

## Tahap 1 — Fondasi v0.1
- Bevy landscape, state menu → slot → buat karakter (NOC dulu) → tutorial → shift → pulang.
- Kontrol orang pertama: joystick kiri, geser kanan untuk lihat, tombol interaksi/alat/peta, tabrak AABB, mata 1,65 m; WASD+mouse untuk tes desktop.
- Ruang NOC: meja, layar monitoring, 2 rack berisi router/switch/OLT/server/UPS/patch panel glTF katalog, LED status, rak alat kerja, pencahayaan siang/malam.
- Satu insiden config bebas (DNS salah) dinilai logika + penjelasan mentor; simpan/load banyak slot berversi; preset grafik dasar; i18n id/en.
- **Selesai jika:** APK debug jalan di HP pemilik, insiden lulus dengan DNS/IP bebas yang logis, progres tetap setelah keluar-masuk.

## Tahap 2 — Mesin jaringan & config bebas penuh
- Modul `network/` murni: model graf node/link, validasi semua kode (IP bentrok, subnet overlap, gateway, DNS, VLAN, DHCP, route/loop, NAT, QoS, channel AP, redaman fiber, kapasitas alat), simulasi ping/traceroute/DNS/trafik, penjelasan mentor id/en.
- Form config semua perangkat, terminal, peta jaringan, dashboard hidup.
- **Selesai jika:** unit test tiap kode validasi lulus termasuk IP non-template; insiden sama lulus dengan beberapa jawaban benar berbeda.

## Tahap 3 — Shift penuh, task harian, XP/reputasi/gaji (v0.2)
- Generator task harian ter-seed (hari+slot+perusahaan), pool insiden Junior+Engineer + task rutin, alert bertahap, timer SLA, jam shift 8–15 menit nyata, shift malam.
- XP lama-sulit semua tingkat (acuan siap ujian: 5.000 / 16.000 / 38.000 XP kumulatif + modul kurikulum jabatan saat ini tuntas), pengulangan task sama XP mengecil `0.7^n` min 20%, bonus task sulit/tanpa bantuan.
- Reputasi 0–100 mulai 70, habis = dipecat; gaji per shift naik tiap promosi untuk upgrade alat; rekap pulang.
- **Selesai jika:** 3 shift berurutan enak dimainkan; simulasi headless 20 shift membuktikan promosi tidak tercapai 1–2 shift.

## Tahap 4 — Edukasi expert, sandbox, ujian, mini-game (v0.3)
- Kurikulum 11 modul (subnetting → OSI troubleshooting), glosarium id/en, sandbox config bebas tanpa timer, ujian promosi 3–5 insiden tanpa panduan lulus ≥70.
- Pool insiden Senior+Kepala; mini-game tangan fiber/SFP/kabel T568B/PSU-UPS 15–45 detik.
- **Selesai jika:** modul+sandbox+ujian lulus/gagal semua bekerja; promosi empat tingkat bisa dicapai lewat XP+ujian.

## Tahap 5 — Pindah perusahaan & variasi
- Resign → lowongan 3 perusahaan fiktif beda skala → wawancara skenario → tawaran gaji; XP/reputasi ikut, topologi+merek dominan+pool insiden berubah, perusahaan lama bisa jadi kompetitor.
- Event: cuaca buruk, listrik padam, DDoS, pelanggan VIP, audit config, penarikan jalur baru, anggaran upgrade Kepala NOC.
- **Selesai jika:** pindah 1× lalu 1 shift di perusahaan baru terasa beda.

## Tahap 6 — Jalur IT kantor lengkap
- Ruang kantor tanpa NPC, tiket karyawan teks, insiden PC/printer/AP/switch/server, progresi jabatan kantor, mesin sama dengan NOC.
- **Selesai jika:** karakter kantor main shift penuh sampai promosi pertama; tes NOC lama tetap hijau.

## Tahap 7 — Poles & rilis v1.0
- Preset grafik final + auto-turun FPS, suara efek saja tanpa musik, tutorial final, About/kredit aset (CC BY bila aset bebas dipakai).
- Build APK release `cargo-ndk` + Gradle GameActivity, landscape, minSdk 28 targetSdk 35, **tanpa izin internet**, keystore di luar repo/Secrets, APK <150 MB.
- Tes HP kentang + menengah, mode pesawat, catat di `docs/tes-perangkat.md`; `docs/cek-merek.md` disetujui pemilik sebelum publik; rilis gratis tanpa iklan.
- **Selesai jika:** checklist rilis hijau dan pemilik menyetujui nama/merek.

## Cara memberi perintah ke AI Codespace
Pakai prompt siap tempel per milestone di `SPESIFIKASI-AI.md` Bagian 19. Polanya selalu: “Baca SPESIFIKASI-AI.md, kerjakan Milestone X saja, laporkan kriteria selesai + bukti `cargo test`/build APK + cara tes di HP, berhenti tunggu lanjut.” Jangan minta AI membuat seluruh game sekaligus.
