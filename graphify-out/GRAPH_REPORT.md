# Graph Report - it-sims  (2026-12-30)

## Corpus Check
- 93 files · ~45,881 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 234 file(s) not represented in the graph (top: .gltf 116, .mtl 58, .obj 58)
- WARNING: 234 of 763 files seen (31%) have no supported extractor and are missing from this graph entirely. It may look complete while representing only part of the codebase.

## Summary
- 516 nodes · 995 edges · 89 communities (20 shown, 69 thin omitted)
- Extraction: 60% EXTRACTED · 40% INFERRED · 0% AMBIGUOUS · INFERRED: 402 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `eeb27242`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- .box
- buat_aset.py
- IT SIMS — Task Detail Kurikulum Edukasi NOC
- IT SIMS — Spesifikasi Implementasi untuk AI Coding di GitHub Codespace
- IT SIMS — Spesifikasi Implementasi untuk AI Coding di GitHub Codespace
- setup.sh script
- migrate_value
- ValidationCode
- GameState
- IT SIMS — Kurikulum Edukasi NOC Expert
- IT SIMS — Alur Pengerjaan (detail)
- IT SIMS — Analisa Kompetitor dari Contoh TikTok
- IT SIMS — Mode NOC Detail
- IT SIMS — Insiden dan Task Harian NOC
- IT SIMS — Kerangka Pembuatan
- IT SIMS — Perbandingan Aset Perangkat Jaringan
- DECISIONS — IT SIMS
- Tes Perangkat — IT SIMS
- Cek Merek — IT SIMS
- xp.rs
- Aset buatan IT SIMS (versi detail halus)
- build-apk.sh
- android/README.md
- audio/README.md
- data/README.md
- fonts/README.md
- i18n/README.md
- BRIEF.md
- it-sims

## God Nodes (most connected - your core abstractions)
1. `Mesh` - 34 edges
2. `_rack()` - 32 edges
3. `_desktop()` - 20 edges
4. `_ont()` - 20 edges
5. `ValidationCode` - 18 edges
6. `router_kantor()` - 16 edges
7. `olt_kecil()` - 16 edges
8. `router_rumahan()` - 15 edges
9. `router_enterprise()` - 15 edges
10. `ap_outdoor()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `missing_version_is_invalid_format()` --calls--> `migrate_value()`  [INFERRED]
  tests/save_migrate.rs → src/save/migrate.rs
- `save_roundtrip_json_preserves_fields()` --calls--> `migrate_value()`  [INFERRED]
  tests/save_migrate.rs → src/save/migrate.rs
- `unsupported_future_version_is_rejected_not_silently_dropped()` --calls--> `migrate_value()`  [INFERRED]
  tests/save_migrate.rs → src/save/migrate.rs
- `migrate_value()` --references--> `SaveData`  [EXTRACTED]
  src/save/migrate.rs → src/save/model.rs

## Import Cycles
- None detected.

## Communities (89 total, 69 thin omitted)

### Community 0 - ".box"
Cohesion: 0.14
Nodes (41): addv(), ap_enterprise(), ap_kantor(), ap_outdoor(), ap_rumahan(), apply(), _desktop(), genset() (+33 more)

### Community 1 - "buat_aset.py"
Cohesion: 0.06
Nodes (47): accent_mat(), _ap_disc(), ap_enterprise_aroeba(), ap_smb(), before_after(), cable_tester(), _draw_label(), _draw_screen() (+39 more)

### Community 2 - "IT SIMS — Task Detail Kurikulum Edukasi NOC"
Cohesion: 0.04
Nodes (47): Aturan main semua task, Format data implementasi tiap task, IT SIMS — Task Detail Kurikulum Edukasi NOC, M01-T1 — LED mati, link pelanggan putus, M01-T2 — Crimping ulang kabel LAN T568B, M01-T3 — Ujian diagnosis OSI dari gejala, M02-T1 — Bangun LAN ONT pelanggan jarak jauh dengan subnet pilihan sendiri, M02-T2 — IP bentrok dan gateway di luar subnet (+39 more)

### Community 3 - "IT SIMS — Spesifikasi Implementasi untuk AI Coding di GitHub Codespace"
Cohesion: 0.06
Nodes (30): 10. Model jaringan yang disimulasikan, 11. Config bebas dan aturan validasi (inti edukasi), 12. Kurikulum edukasi, sandbox, ujian, glosarium, 13. Aset: 58 model, katalog, cara memuat glTF, 14. Preset grafik, suara, bahasa, tutorial, simpan, 15. UI/UX, 16. Mini-game tangan, 17. Build APK (cargo-ndk + Gradle) (+22 more)

### Community 4 - "IT SIMS — Spesifikasi Implementasi untuk AI Coding di GitHub Codespace"
Cohesion: 0.06
Nodes (30): 10. Model jaringan yang disimulasikan, 11. Config bebas dan aturan validasi (inti edukasi), 12. Kurikulum edukasi, sandbox, ujian, glosarium, 13. Aset: 58 model, katalog, cara memuat glTF, 14. Preset grafik, suara, bahasa, tutorial, simpan, 15. UI/UX, 16. Mini-game tangan, 17. Build APK (cargo-ndk + Gradle) (+22 more)

### Community 5 - "setup.sh script"
Cohesion: 0.11
Nodes (23): env, runs-on, steps, SKIP_ANDROID, jobs, check, name, on (+15 more)

### Community 6 - "migrate_value"
Cohesion: 0.13
Nodes (12): migrate_value(), MigrateError, InvalidFormat, UnsupportedVersion, CareerPath, Noc, OfficeIt, SAVE_VERSION (+4 more)

### Community 7 - "ValidationCode"
Cohesion: 0.11
Nodes (17): ValidationCode, .ALL, ApChannel, DeviceCapacity, DhcpPool, DnsReachable, FiberAttenuation, GatewayInSubnet (+9 more)

### Community 8 - "GameState"
Cohesion: 0.11
Nodes (18): GameState, Boot, CharacterCreate, CompanyTransfer, Fired, Glossary, MainMenu, PromotionExam (+10 more)

### Community 9 - "IT SIMS — Kurikulum Edukasi NOC Expert"
Cohesion: 0.15
Nodes (12): IT SIMS — Kurikulum Edukasi NOC Expert, Modul 10 Redundansi dan insiden mayor, Modul 1 Dasar jaringan, Modul 2 IP dan subnetting, Modul 3 Switching dan VLAN, Modul 4 Routing dan NAT, Modul 5 Wireless, Modul 6 Fiber dan OLT/GPON (+4 more)

### Community 10 - "IT SIMS — Alur Pengerjaan (detail)"
Cohesion: 0.17
Nodes (11): Cara memberi perintah ke AI Codespace, Gambaran game (jangan berubah tanpa persetujuan pemilik), IT SIMS — Alur Pengerjaan (detail), Tahap 0 — Persiapan repo & Codespace, Tahap 1 — Fondasi v0.1, Tahap 2 — Mesin jaringan & config bebas penuh, Tahap 3 — Shift penuh, task harian, XP/reputasi/gaji (v0.2), Tahap 4 — Edukasi expert, sandbox, ujian, mini-game (v0.3) (+3 more)

### Community 11 - "IT SIMS — Analisa Kompetitor dari Contoh TikTok"
Cohesion: 0.20
Nodes (9): Belum diketahui, Celah pasar, Fakta terverifikasi dari halaman video, IT SIMS — Analisa Kompetitor dari Contoh TikTok, Kandidat 1: Network Engineer Simulator — Walrus Game Studio, Kandidat 2: Network Engineer — Early Access Steam, Perbandingan dengan IT SIMS, Yang bisa diambil IT SIMS (+1 more)

### Community 12 - "IT SIMS — Mode NOC Detail"
Cohesion: 0.25
Nodes (7): Config nyata dan edukasi, Edukasi menuju NOC expert, config bebas bukan template, Insiden per level, IT SIMS — Mode NOC Detail, Peran dan progresi, Satu shift, Variasi biar tidak bosan

### Community 14 - "IT SIMS — Insiden dan Task Harian NOC"
Cohesion: 0.29
Nodes (6): IT SIMS — Insiden dan Task Harian NOC, Junior NOC, Kepala NOC, NOC Engineer, Senior NOC, Task harian rutin

### Community 15 - "IT SIMS — Kerangka Pembuatan"
Cohesion: 0.33
Nodes (5): Alur kerja, IT SIMS — Kerangka Pembuatan, Model perangkat, Urutan versi, Yang dibutuhkan

### Community 16 - "IT SIMS — Perbandingan Aset Perangkat Jaringan"
Cohesion: 0.40
Nodes (4): A. Aset lisensi bebas yang ditemukan, B. Aset buatan prosedural, IT SIMS — Perbandingan Aset Perangkat Jaringan, Rekomendasi

### Community 17 - "DECISIONS — IT SIMS"
Cohesion: 0.40
Nodes (4): DECISIONS — IT SIMS, Keputusan pemilik yang belum final (jangan dikarang AI), Konflik dokumen yang perlu diputuskan pemilik, Milestone 0 — Persiapan repo & Codespace

### Community 18 - "Tes Perangkat — IT SIMS"
Cohesion: 0.40
Nodes (4): Checklist Milestone 1 (diisi saat APK tersedia), Log per versi, Perangkat uji, Tes Perangkat — IT SIMS

### Community 20 - "Cek Merek — IT SIMS"
Cohesion: 0.50
Nodes (3): Cek Merek — IT SIMS, Hasil pengecekan, Yang wajib dicek sebelum rilis

### Community 21 - "xp.rs"
Cohesion: 0.50
Nodes (3): MIN_REPEAT_FRACTION, PROMOTION_XP, REPEAT_DECAY

## Knowledge Gaps
- **36 isolated node(s):** `it-sims`, `PATH`, `PATH`, `IpFormat`, `IpConflict` (+31 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 324 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **69 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Mesh` connect `.box` to `buat_aset.py`?**
  _High betweenness centrality (0.008) - this node is a cross-community bridge._
- **Are the 15 inferred relationships involving `_rack()` (e.g. with `.beveled_box()` and `.box()`) actually correct?**
  _`_rack()` has 15 INFERRED edges - model-reasoned connections that need verification._
- **What connects `it-sims`, `PATH`, `PATH` to the rest of the system?**
  _36 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `.box` be split into smaller, more focused modules?**
  _Cohesion score 0.13654618473895583 - nodes in this community are weakly interconnected._
- **Why does `_rack()` connect `buat_aset.py` to `.box`?**
  _High betweenness centrality (0.004) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `_desktop()` (e.g. with `.antenna_paddle()` and `.beveled_box()`) actually correct?**
  _`_desktop()` has 14 INFERRED edges - model-reasoned connections that need verification._
- **Should `buat_aset.py` be split into smaller, more focused modules?**
  _Cohesion score 0.058653846153846154 - nodes in this community are weakly interconnected._