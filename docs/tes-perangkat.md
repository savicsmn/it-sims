# Tes Perangkat — IT SIMS

Log tes manual di HP. Minimal satu HP kentang (RAM 3–4 GB) dan satu HP menengah.

## Perangkat uji

| Perangkat | RAM | Android | Catatan |
|---|---|---|---|
| (belum diuji di HP fisik) | | | APK debug Milestone 1 dibangun di Codespace |

## Log per versi

### Milestone 1 — APK debug `0.1.0-m1`

APK debug: `android/app/build/outputs/apk/debug/app-debug.apk` (arm64-v8a, minSdk 28,
targetSdk 35, landscape, tanpa izin INTERNET).

Cara pasang di HP Android:

1. Salin `app-debug.apk` ke HP (kabel USB atau transfer file lain).
2. Izinkan "Instal aplikasi tidak dikenal" untuk aplikasi file manager di
   Pengaturan → Aplikasi → Instal aplikasi tidak dikenal.
3. Buka file APK → Instal → Buka aplikasi "IT SIMS".
4. Alternatif dengan ADB: `adb install -r app-debug.apk` lalu `adb shell monkey -p id.itsims.game 1`.

Checklist Milestone 1 (isi saat diuji di HP):

- [ ] APK debug terpasang di HP pemilik.
- [ ] Bisa jalan di ruangan NOC (glTF katalog tampil, tidak crash).
- [ ] Menu → pilih slot → buat karakter (jalur NOC) → tutorial 7 halaman → briefing → mulai shift.
- [ ] Kontrol sentuh: joystick kiri jalan, geser kanan lihat, tombol Interaksi mendekat ke router.
- [ ] Insiden DNS salah: buka form router (tombol Interaksi), isi IP LAN dan DNS bebas yang logis
      (mis. LAN `172.16.44.1/24`, DNS `198.51.100.53` atau `10.77.3.53` bila LAN mencakup itu),
      tekan Uji lalu Terapkan → insiden selesai, XP +40, reputasi +1, LED router hijau.
- [ ] Config yang salah ditolak dengan penjelasan mentor (mis. DNS `10.99.0.53`).
- [ ] Peta/Dashboard menampilkan status node dan config router.
- [ ] Tutup shift (shift selesai setelah 8 menit nyata) → layar rekap (XP, gaji, reputasi) →
      Hari Berikutnya atau Menu Utama.
- [ ] Keluar-masuk game (force close lalu buka lagi), progres tetap (hari, XP, reputasi, uang).
- [ ] Slot rusak dicadangkan ke `slotN.json.bak` dan tidak dihapus.
- [ ] Pengaturan: bahasa Indonesia/English berganti, preset grafik Rendah/Sedang/Tinggi,
      sensitivitas, volume, auto-downgrade.
- [ ] FPS preset Rendah (target 30 FPS stabil) — catat FPS dan perangkat.

Catatan hasil uji:

| Tanggal | Perangkat | Hasil | FPS Rendah | Catatan |
|---|---|---|---|---|
| (belum diuji) | | | | |


## Milestone 7 — poles pra-rilis (belum rilis v1.0)

Belum diuji di HP fisik. Yang perlu dicatat saat tes nanti:

- [ ] Homepage/menu/HUD/dashboard flat console terbaca di landscape HP.
- [ ] Preset Rendah/Sedang/Tinggi + auto-turun saat FPS rendah berkelanjutan.
- [ ] Suara efek (klik/alert/sukses/gagal/config) terdengar, volume 0 = senyap.
- [ ] Tutorial 7 halaman selesai, About/kredit terbuka dari menu utama.
- [ ] FPS preset Rendah di HP kentang + HP menengah (catat angka + perangkat).
