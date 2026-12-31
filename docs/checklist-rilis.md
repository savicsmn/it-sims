# Checklist Rilis — IT SIMS (BELUM DIJALANKAN)

Status per Milestone 7: **pra-rilis, belum rilis v1.0**. Dokumen ini hanya
checklist persiapan. APK release bertanda tangan, keystore, tag, dan
publikasi hanya dikerjakan nanti atas perintah eksplisit pemilik.

## Gerbang wajib sebelum rilis publik

- [ ] Pemilik menyetujui nama/merek (lihat `docs/cek-merek.md`).
- [ ] Tes HP kentang (RAM 3-4 GB) preset Rendah: FPS dicatat di
      `docs/tes-perangkat.md` (target 30 FPS stabil, belum terukur).
- [ ] Tes HP menengah preset Sedang/Tinggi.
- [ ] Mode pesawat: semua fitur jalan offline, manifest tanpa izin INTERNET.
- [ ] Instal bersih + upgrade dari save versi lama (migrasi tidak merusak).
- [ ] `bash scripts/test.sh` hijau (fmt, clippy -D warnings, cargo test).
- [ ] Build APK hanya di GitHub Codespace (`scripts/build-apk.sh`).

## Langkah rilis (nanti, atas perintah pemilik)

- [ ] Buat keystore di luar repo / GitHub Secrets; jangan commit keystore,
      password, token, atau `.env`.
- [ ] Naikkan `versionName`/`versionCode` Android dan versi Cargo ke 1.0.0.
- [ ] Build APK/AAB release bertanda tangan di Codespace.
- [ ] Verifikasi tanda tangan + ukuran APK + izin manifest hasil build.
- [ ] Pasang APK release di HP uji, mainkan 1 shift NOC + 1 shift kantor.
- [ ] Buat tag + GitHub Release dengan catatan rilis dan asset APK.
- [ ] Publikasi hanya setelah pemilik menyetujui nama/merek.

## Yang sengaja belum dikerjakan di M7

- Tidak ada rilis v1.0, tag, keystore, atau APK release bertanda tangan.
- Tidak ada klaim FPS sebelum terukur di HP fisik.
