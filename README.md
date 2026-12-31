# IT SIMS

Game Android simulator staf NOC dan IT kantor: Rust + Bevy, offline penuh,
Bahasa Indonesia/Inggris, gratis tanpa iklan. Config perangkat bebas
(IP/subnet/gateway/DNS/VLAN/DHCP/routing) dinilai logika jaringan, bukan
template, untuk edukasi sampai NOC expert.

## Struktur direktori

- `src/` — kode game Rust (Bevy ECS): karier, jaringan, edukasi, UI
  perangkat (MakroBox/TepiOmada/OLT manager/browser Krom), dunia 3D.
- `assets/` — aset yang dimuat game: `models/` glTF, `icons/` ikon
  desktop/toolbar, `fonts/`, `i18n/` teks id/en, `data/` insiden/perangkat,
  `audio/`.
- `assets-buatan/` — sumber model prosedural 58 perangkat (OBJ/MTL/glTF)
  dan README katalognya; hasil akhirnya disalin ke `assets/models/`.
- `android/` — proyek Android tipis (Gradle) pembungkus library Rust.
- `tests/` — tes integrasi per milestone dan sistem.
- `scripts/` — `test.sh` (fmt + clippy + cargo test), `build-apk.sh`,
  `setup.sh`, generator ikon.
- `docs/` — PRD, spesifikasi AI, brief, kurikulum NOC, checklist rilis,
  cek merek, tes perangkat.
- `DECISIONS.md` — catatan keputusan implementasi.
- `.agents/skills/` — skill game-ui-ux yang dipakai saat poles UI.

Hasil generate lokal (`target/`, `graphify-out/`, `examples/`,
`screenshots/`) tidak masuk repo. Sebagian aset biner (ikon, 3 model GLB,
font) disimpan sebagai teks `.b64`; `scripts/decode_aset.py` memulihkan
file aslinya dan otomatis jalan dari `test.sh`/`build-apk.sh`/`setup.sh`.

## Cara jalan

```bash
bash scripts/test.sh          # fmt, clippy -D warnings, cargo test
bash scripts/build-apk.sh debug   # APK debug, jalankan di Codespace
```

Build APK dilakukan di GitHub Codespace. Keystore rilis tidak pernah
masuk repo.
