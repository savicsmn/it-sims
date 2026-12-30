# Aset buatan IT SIMS (versi detail halus)

Dibuat prosedural oleh `buat_aset.py` (jalankan: `python3 buat_aset.py`). Satuan meter, Y ke atas, muka +Z, origin tengah alas. Tiap model ada `.obj`+`.mtl` dan `.gltf` (buffer tertanam, tekstur PNG di `textures/`). Bebas dipakai untuk proyek IT SIMS.

Detail halus: casing bevel/fillet + garis sambungan casing, tekstur PBR prosedural 512px multi-skala (base color, roughness/metalness, normal grain plastik dan brushed metal), label teks 1280px + barcode/QR/MAC fiktif, silkscreen 2048px, sekrup berwasher, ventilasi bersegmen, LED lensa emisi, pin emas RJ45 satu-satu, kandang SFP berperforasi + bail handle, konektor SC/APC ber-nut, kabel patch/fiber melengkung alami dengan boot berusuk, antena berengsel, fan grill berbilah, tombol power/WPS/reset berbezel, layar LCD bergrafik.

Preset grafik: tinggi pakai model penuh; sedang turunkan tekstur ke 256px; rendah sembunyikan kabel/ventilasi mikro atau decimate di engine. Total segitiga semua model ada di tabel bawah; satu ruangan biasanya hanya sebagian model.

## Merek plesetan ringan

Semua merek plesetan ringan buatan proyek ini: bunyi mirip sekilas merek jaringan pasaran, ejaan/logo/identitas visual beda jelas, bukan variasi satu huruf, bukan nama dagang asli:

- **TepiLink** (teal/putih, antena paddle): rumahan dan mesh; plesetan ringan merek router rumahan berawalan TP dan kata link. Seri: Pemanah AX23, SG108, Deko M4.
- **MakroTrik** (charcoal/oranye, antena blade): SMB/kantor; plesetan ringan merek routerboard Latvia yang terkenal di ISP/WISP. Seri: hAP ac3, CRS327-24G, cAP ax.
- **Siska** (grafit/biru, rackmount + LCD): enterprise; plesetan ringan merek enterprise Amerika berawalan Ci. Seri: XR9000, Katalis 48G, AirAP 900.
- **Wahwei** (gelap/hijau): OLT dan akses fiber; plesetan ringan merek telekomunikasi Tiongkok pembuat OLT GPON. Seri: MA5604T, MA5612T, MA5616T.
- **Tendara**: budget rumahan. Seri: T3R AC1200, SG5.
- **DeLinka**: router SMB. Seri: DL-R1750.
- **NetRoda**: switch SMB PoE. Seri: NR-GS16P.
- **Yunikita**: AP unified SMB/outdoor. Seri: YK-AP Lite, YK-AP Outdoor 5.
- **Aroeba**: WLAN enterprise. Seri: AB-AP635.
- **Zetia**: OLT SMB/carrier. Seri: ZX-OLT8, ZX-OLT32.
- **SeratRumah**: OLT carrier. Seri: SR-OLT16.
- **Junipir**: routing/switch carrier. Seri: JR-MX900, JR-EX48.
- **FokusHis**: OLT SMB, plesetan ringan mengarah ke merek OLT familiar berawalan His dan kata fokus. Seri: FH-OLT4.
- **EsGeKu**: OLT SMB, plesetan fonetik merek OLT empat huruf familiar di ISP. Seri: HQ-OLT8.
- **Nokiya**: OLT carrier broadband. Seri: NK-OLT16.
- **BeDeKom**: OLT ISP. Seri: BD-OLT16.
- **Visol**: OLT SMB fiber. Seri: VS-OLT8.
- **SiData**: mini OLT. Seri: CD-OLT4.
- **ONT pelanggan jarak jauh** (router hanya core/edge di ruang NOC): satu model aktif Zetia ZX-ONT F663, referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia. LED PWR/PON/LOS/LAN/WLAN, port SC/APC. Splitter PLC SeratPro SP-SPL4/SP-SPL8/SP-SPL16 membagi satu PON OLT ke banyak ONT; insertion loss nominal game 1:4 = 7,2 dB, 1:8 = 10,5 dB, 1:16 = 13,8 dB. Nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti: rentang antarprodusen/grade/konektor kira-kira 1:4 6,8-7,4 dB, 1:8 10,0-10,7 dB, 1:16 13,2-14,0 dB, jadi datasheet alat asli tetap acuan. plus SP-ODP16 dan panel RackPro RP-ODF24.
- **Ruangan NOC**: meja RP-Desk NOC, kursi TK-Chair Pro, layar dashboard TK-Wall 55, PDU RP-PDU8, genset RP-GEN20, UPS tower RP-UPS6K, kabel interaktif terpisah RP-Patch 2m dan SP-Fiber 3m.
- Merek alat fiktif: **KabelPro** (cable tester, crimping, multimeter), **SeratPro** (OPM, VFL, splicer), **TeknoKit** (laptop config, obeng), **RackPro** (rack, server, UPS, patch panel, SFP, kabel).

Tier: rumahan, kantor/SMB, enterprise, carrier/ISP, alat kerja, pendukung ruangan. Semua aset diperdetail: port, LED, label teks, ventilasi, sekrup, kabel, tekstur PBR prosedural, bentuk sesuai tier.

Nama seri mengikuti pola seri pasaran yang dikenal pemain tanpa menyalin persis nama model dagang khas. Risiko merek tetap ada: cek merek wajib sebelum rilis publik.

| Model | Merek | Nama model | Tier | Segitiga | Ukuran mm (P x T x D) | OBJ | glTF |
|---|---|---|---|---:|---|---:|---:|
| router-rumahan | TepiLink | Pemanah AX23 | rumahan | 10124 | 296 x 255 x 230 | 1393 KB | 733 KB |
| router-kantor | MakroTrik | hAP ac3 | kantor | 12802 | 377 x 246 x 290 | 1799 KB | 923 KB |
| router-enterprise | Siska | XR9000 | enterprise | 14288 | 518 x 130 x 420 | 2007 KB | 1031 KB |
| switch-rumahan | TepiLink | SG108 | rumahan | 4948 | 234 x 56 x 178 | 685 KB | 372 KB |
| switch-kantor | MakroTrik | CRS327-24G | kantor | 12366 | 528 x 89 x 320 | 1794 KB | 924 KB |
| switch-enterprise | Siska | Katalis 48G | enterprise | 15924 | 536 x 98 x 440 | 2514 KB | 1288 KB |
| olt-kecil | Wahwei | MA5604T | kecil | 8008 | 301 x 86 x 272 | 1185 KB | 632 KB |
| olt-kantor | Wahwei | MA5612T | kantor | 9304 | 506 x 99 x 353 | 1350 KB | 713 KB |
| olt-enterprise | Wahwei | MA5616T | enterprise | 16768 | 506 x 141 x 433 | 2437 KB | 1241 KB |
| ap-rumahan | TepiLink | Deko M4 | rumahan | 2336 | 154 x 157 x 169 | 306 KB | 177 KB |
| ap-kantor | MakroTrik | cAP ax | kantor | 2630 | 174 x 49 x 246 | 334 KB | 193 KB |
| ap-enterprise | Siska | AirAP 900 | enterprise | 4786 | 239 x 484 x 208 | 627 KB | 344 KB |
| router-budget | Tendara | T3R AC1200 | rumahan | 8470 | 251 x 225 x 210 | 1219 KB | 647 KB |
| router-smb | DeLinka | DL-R1750 | kantor/SMB | 10278 | 321 x 233 x 250 | 1478 KB | 773 KB |
| router-carrier | Junipir | JR-MX900 | carrier/ISP | 15318 | 532 x 132 x 500 | 2156 KB | 1111 KB |
| switch-budget | Tendara | SG5 | rumahan | 6168 | 191 x 65 x 165 | 907 KB | 492 KB |
| switch-smb | NetRoda | NR-GS16P | kantor/SMB | 10092 | 532 x 99 x 300 | 1454 KB | 767 KB |
| switch-carrier | Junipir | JR-EX48 | carrier/ISP | 18646 | 532 x 101 x 480 | 2734 KB | 1401 KB |
| olt-smb | Zetia | ZX-OLT8 | kantor/SMB | 10254 | 516 x 85 x 333 | 1476 KB | 777 KB |
| olt-carrier | Zetia | ZX-OLT32 | carrier/ISP | 24242 | 516 x 132 x 513 | 3732 KB | 1890 KB |
| olt-carrier-serat | SeratRumah | SR-OLT16 | carrier/ISP | 18696 | 532 x 101 x 460 | 2736 KB | 1398 KB |
| ap-smb | Yunikita | YK-AP Lite | kantor/SMB | 1810 | 201 x 68 x 237 | 241 KB | 145 KB |
| ap-enterprise-aroeba | Aroeba | AB-AP635 | enterprise | 1810 | 221 x 78 x 274 | 241 KB | 145 KB |
| ap-outdoor | Yunikita | YK-AP Outdoor 5 | carrier/ISP | 9594 | 181 x 561 x 220 | 1379 KB | 721 KB |
| olt-fokushis | FokusHis | FH-OLT4 | kantor/SMB | 9764 | 532 x 99 x 320 | 1345 KB | 710 KB |
| olt-esgeku | EsGeKu | HQ-OLT8 | kantor/SMB | 11532 | 532 x 99 x 360 | 1648 KB | 859 KB |
| olt-visol | Visol | VS-OLT8 | kantor/SMB | 10254 | 516 x 85 x 333 | 1476 KB | 777 KB |
| olt-sidata | SiData | CD-OLT4 | rumahan | 9080 | 532 x 99 x 300 | 1249 KB | 662 KB |
| olt-nokiya | Nokiya | NK-OLT16 | carrier/ISP | 18696 | 532 x 101 x 480 | 2736 KB | 1398 KB |
| olt-bedekom | BeDeKom | BD-OLT16 | carrier/ISP | 18696 | 532 x 101 x 460 | 2736 KB | 1398 KB |
| laptop-config | TeknoKit | TK-Book 14 | alat kerja | 3246 | 424 x 254 x 247 | 437 KB | 245 KB |
| cable-tester | KabelPro | KP-CT200 | alat kerja | 3864 | 186 x 221 x 93 | 487 KB | 270 KB |
| tang-crimping | KabelPro | KP-CR45 | alat kerja | 2372 | 142 x 227 x 52 | 308 KB | 172 KB |
| obeng-set | TeknoKit | TK-OB12 | alat kerja | 1518 | 241 x 60 x 112 | 210 KB | 121 KB |
| optical-power-meter | SeratPro | SP-OPM60 | alat kerja | 2582 | 119 x 204 x 83 | 315 KB | 178 KB |
| vfl-laser | SeratPro | SP-VFL30 | alat kerja | 1876 | 103 x 193 x 84 | 176 KB | 100 KB |
| splicer-fiber | SeratPro | SP-FS60 | alat kerja | 5048 | 323 x 215 x 205 | 638 KB | 343 KB |
| multimeter | KabelPro | KP-MM87 | alat kerja | 2982 | 205 x 188 x 85 | 371 KB | 215 KB |
| rack-42u | RackPro | RP-R42U | pendukung ruangan | 14302 | 1034 x 1960 x 1125 | 2379 KB | 1220 KB |
| server-rackmount | RackPro | RP-SV2U | pendukung ruangan | 10112 | 532 x 101 x 700 | 1345 KB | 707 KB |
| ups-rackmount | RackPro | RP-UPS3K | pendukung ruangan | 2564 | 485 x 88 x 487 | 386 KB | 222 KB |
| patch-panel | RackPro | RP-PP24 | pendukung ruangan | 7466 | 528 x 102 x 135 | 1105 KB | 587 KB |
| modul-sfp | RackPro | RP-SFP10G | pendukung ruangan | 5314 | 308 x 53 x 171 | 527 KB | 272 KB |
| kabel-set | RackPro | RP-Kabel Kit | pendukung ruangan | 5162 | 387 x 212 x 266 | 463 KB | 234 KB |
| ont-zetia-f663 | Zetia | ZX-ONT F663 | pelanggan jarak jauh | 9444 | 239 x 208 x 210 | 1347 KB | 715 KB |
| splitter-1x4 | SeratPro | SP-SPL4 | distribusi fiber | 6128 | 262 x 81 x 230 | 923 KB | 497 KB |
| splitter-1x8 | SeratPro | SP-SPL8 | distribusi fiber | 7848 | 342 x 81 x 230 | 1214 KB | 642 KB |
| splitter-1x16 | SeratPro | SP-SPL16 | distribusi fiber | 11456 | 462 x 81 x 230 | 1824 KB | 945 KB |
| odp | SeratPro | SP-ODP16 | distribusi fiber | 12004 | 621 x 435 x 250 | 1692 KB | 863 KB |
| panel-distribusi-fiber | RackPro | RP-ODF24 | distribusi fiber | 13606 | 512 x 111 x 353 | 2158 KB | 1106 KB |
| meja-noc | RackPro | RP-Desk NOC | pendukung ruangan | 1364 | 1801 x 1045 x 802 | 192 KB | 114 KB |
| kursi-noc | TeknoKit | TK-Chair Pro | pendukung ruangan | 4178 | 728 x 1217 x 712 | 489 KB | 256 KB |
| layar-dashboard | TeknoKit | TK-Wall 55 | pendukung ruangan | 3518 | 1601 x 1740 x 340 | 510 KB | 278 KB |
| pdu-rack | RackPro | RP-PDU8 | pendukung ruangan | 1918 | 241 x 738 x 128 | 260 KB | 160 KB |
| genset | RackPro | RP-GEN20 | pendukung ruangan | 9046 | 1230 x 1235 x 700 | 1316 KB | 688 KB |
| ups-tower | RackPro | RP-UPS6K | pendukung ruangan | 9464 | 303 x 760 x 489 | 1429 KB | 744 KB |
| kabel-patch-terpisah | RackPro | RP-Patch 2m | kabel interaktif | 2764 | 413 x 56 x 336 | 250 KB | 136 KB |
| kabel-fiber-terpisah | SeratPro | SP-Fiber 3m | kabel interaktif | 2512 | 430 x 48 x 309 | 228 KB | 125 KB |

Ukuran termasuk antena/kabel yang terpasang. Pratinjau: `pratinjau.png`, `pratinjau-depan.png`, `pratinjau-detail.png`, `pratinjau-label.png`, `pratinjau-sebelum-sesudah.png`.
