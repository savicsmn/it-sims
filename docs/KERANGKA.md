# IT SIMS — Kerangka Pembuatan

Brief lengkap: BRIEF.md di folder ini. Game Android 3D orang pertama, Rust + Bevy, dua jalur karier IT kantor dan NOC WiFi, edukasi config nyata, offline, gratis tanpa iklan, Indonesia/Inggris.

## Alur kerja

1. Siapkan Codespace: repo GitHub baru, devcontainer Rust stable, target Android (aarch64-linux-android), cargo-ndk, JDK 17, Android SDK platform 35, NDK 27.
2. Fondasi Bevy: jendela landscape, state game (menu, pilih jalur, tutorial, shift, pulang), simpan progres lokal banyak slot karakter.
3. Kontrol orang pertama: gerak dua tangan (joystick kiri, lihat kanan), tabrak dinding sederhana.
4. Satu ruangan contoh per jalur: kantor kecil dan ruang NOC, aset semi-realistis sederhana, preset grafik rendah/sedang/tinggi.
5. Sistem insiden: tiket masuk, alert, timer shift, reputasi, gaji, promosi dari junior.
6. Config nyata: form IP/gateway/DNS/VLAN/routing/bandwidth dengan validasi dan penjelasan edukasi, pemilihan alat sesuai skala.
7. Perbaikan: mini-game tangan (kabel, SFP, part) plus pilihan langkah diagnosis (ping, traceroute, log).
8. Mode NOC lengkap: monitoring tower/backbone/server/trafik, alert link putus/latency/server down/DDoS/listrik, shift malam, promosi sampai kepala NOC. Tambah konten bila ada penarikan jalur baru.
9. Tutorial langkah demi langkah, bahasa Indonesia/Inggris, suara efek saja.
10. Build APK: cargo-ndk + Gradle wrapper tipis, tanda tangan sendiri, tes di HP, preset grafik diuji di HP kentang sampai flagship.
11. Rilis: cek risiko merek nama IT SIMS sebelum publik, distribusi gratis tanpa iklan.

## Yang dibutuhkan

- Akun GitHub dan Codespace (atau komputer lokal) dengan Rust stable
- Android SDK platform 35, NDK 27, JDK 17, cargo-ndk
- HP Android untuk tes, minimal satu HP kentang dan satu menengah
- Aset 3D semi-realistis sederhana: ruangan, meja, rack server, router, switch, OLT, access point, kabel; buat sendiri atau aset lisensi bebas yang jelas, jangan AI slop
- Suara efek: klik, alert, sukses, gagal; lisensi jelas
- Teks dua bahasa untuk semua UI dan tutorial
- Keystore tanda tangan APK, simpan aman di luar repo
- Waktu tes: tiap jalur minimal satu shift penuh dimainkan sampai pulang

## Urutan versi

- v0.1 fondasi: menu, dua jalur, satu ruangan, satu insiden config per jalur, simpan progres
- v0.2 gameplay: shift penuh, reputasi, gaji, promosi, tutorial, dua bahasa
- v0.3 konten: mode NOC lengkap, mini-game tangan, preset grafik, suara efek
- v1.0 rilis: APK bertanda tangan, tes perangkat, cek merek

## Model perangkat

Router, switch, OLT, access point masing-masing banyak model dari rumahan sampai enterprise, bentuk detail: port, lampu indikator, antena, label, ventilasi, rackmount atau desktop. Tiap model beda kapasitas, harga, dan config.
- Aset buatan di assets-buatan/ (58 model: router/switch/OLT/AP tier rumahan, kantor/SMB, enterprise, carrier/ISP merek plesetan ringan TepiLink/MakroTrik/Siska/Wahwei/Tendara/DeLinka/NetRoda/Yunikita/Aroeba/Zetia/SeratRumah/Junipir/FokusHis/EsGeKu/Nokiya/BeDeKom/Visol/SiData, plus alat kerja KabelPro/SeratPro/TeknoKit dan pendukung RackPro; semua diperdetail port/LED/label/ventilasi/sekrup/kabel/tekstur PBR prosedural; risiko merek dicek sebelum rilis publik), regenerasi: python3 buat_aset.py
