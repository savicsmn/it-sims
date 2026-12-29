# IT SIMS — Perbandingan Aset Perangkat Jaringan

Tanggal cek: 29 Desember 2026. Belum ada aset pihak ketiga yang diunduh;
pengguna memilih dulu. Lisensi di bawah dicatat dari halaman sumbernya
saat dicek, wajib dicek ulang di halaman model sebelum unduh/rilis.

## A. Aset lisensi bebas yang ditemukan

| Aset | Lisensi | Format | Cocok semi-realistis sederhana? | Link |
|---|---|---|---|---|
| Vinish.Dev Server Room: rack 42U, open network rack, rack server 2U, blade chassis, switch 48 port, UPS, cable tray, cooling | CC BY 4.0 (wajib kredit vinish.dev) | GLB, glTF, OBJ, STL | Paling cocok dari temuan: ukuran rack 19 inci nyata, detail port/LED/patch cord, tanpa merek/teks. Klaim sumber: 1.084–39.878 segitiga, 88 KB–1,1 MB per model | https://vinish.dev/free-3d-models/server-room |
| Vinish.Dev Smart Home: mesh WiFi router + satelit | CC BY 4.0 | GLB, glTF, OBJ, STL | Cocok untuk router/AP rumahan, gaya sama dengan pack server room | https://vinish.dev/free-3d-models/smart-home |
| Innerscene 1U 48-port network switch | CC0 (public domain, tanpa kredit) | GLB 194 KB, ekspor format lain dari viewer | Cocok: generik tanpa logo, 483 x 394 x 44 mm, 4 uplink cage + lampu status | https://www.innerscene.com/tools/library/3d-parts/1u-48-port-network-switch-1f80af89 |
| Sketchfab Home Fibre Wi-Fi Router (KABURA KURIA), 916 segitiga, 2 antena + LED | CC Attribution (versi persis tidak tampil di teks halaman yang terbaca; cek sebelum unduh) | Tidak tampil di teks yang terbaca | Mungkin cocok rumahan, low-poly PBR; kualitas belum teruji | https://sketchfab.com/3d-models/home-fibre-wi-fi-router-7ba5fde131e240f7be1c71154dc75b62 |
| Mint Data Center Server Rack | CC0 1.0 menurut halamannya | GLB 1,4 MB, 19.192 segitiga | Tidak direkomendasikan: halamannya sendiri bilang model dibuat dengan generator AI, bertabrakan dengan aturan jangan AI slop. Model router di situs yang sama ukurannya 1,13 x 1,9 m, tidak masuk akal | https://mint.gg/free-3d-models/data-center-server-rack |
| Kenney Furniture Kit: meja, komputer, laptop, kursi (140 model) | CC0 | GLB, FBX, OBJ | Untuk furnitur kantor saja; tidak ada router/switch/OLT/AP. Gaya low-poly kartun, kurang semi-realistis | https://gamerankreport.com/assets/kenney-furniture-kit |
| Poly Haven: model/prop realistis, tekstur PBR, HDRI | CC0 semua aset | glTF, Blend, FBX, USD | Bagus untuk tekstur ruangan dan prop realistis; pencarian ini tidak menemukan perangkat jaringan spesifik | https://www.getcarve.app/guides/free-cc0-3d-model-sites |
| Poly Pizza | Per model: CC0 atau CC BY | OBJ, glTF/GLB | Pencarian khusus router tidak menghasilkan model yang bisa dicatat; lisensi wajib cek per model | https://vibegamer.io/blog/free-low-poly-3d-models |
| Quaternius | CC0 pada pack lama, lisensi sendiri (QAL) pada pack baru menurut ringkasan pihak ketiga | FBX, OBJ, Blend, glTF sebagian | Low-poly bergaya; tidak ditemukan perangkat jaringan spesifik | https://vibegamer.io/blog/free-low-poly-3d-models |
| OLT (optical line terminal) | Tidak ditemukan model 3D berlisensi bebas yang jelas | - | Kosong. Halaman BOMwiki hanya formulir unggah model, bukan aset | https://bomwiki.com/item/optical-line-terminal/model/upload |
| Access point khusus | Tidak ditemukan yang lisensinya jelas dan tanpa merek; contoh WatchGuard AP125 di Sketchfab lisensinya tidak tampil di hasil pencarian dan membawa merek dagang | - | Jangan pakai yang bermerek/licensi tidak jelas | https://sketchfab.com/3d-models/watchguard-ap125-web3d-product-viz-ec06fb8657de4a5a8c01deab173bb75b |

Catatan bukti: baris Vinish, Innerscene, Sketchfab router, dan Mint
dibaca dari halaman modelnya sendiri. Baris Kenney, Poly Haven,
Poly Pizza, Quaternius dari ringkasan pihak ketiga yang mengecek
situs aslinya; lisensi final tetap dari halaman pack/model saat unduh.
Tidak ada file pihak ketiga yang diunduh atau diuji di engine.

## B. Aset buatan prosedural

Di `assets-buatan/`, dibuat `buat_aset.py` (Python standar, jalankan
`python3 buat_aset.py`). 12 model, tiap model `.obj`+`.mtl` dan
`.gltf` buffer tertanam, satuan meter, muka +Z. Terverifikasi:
script jalan, 12 OBJ dan 12 glTF terbentuk, JSON glTF terbaca,
jumlah segitiga cocok dengan keluaran script.

| Model | Segitiga | Detail |
|---|---:|---|
| router-rumahan | 1.044 | 2 antena, WAN biru + 4 LAN kuning, LED, ventilasi atas, label, kaki |
| router-kantor | 1.494 | 8 RJ45, 2 SFP, console, 2 antena, ventilasi samping |
| router-enterprise | 2.454 | 2U rack, 16 RJ45, 4 SFP, layar, 2 slot PSU, kuping rack |
| switch-rumahan | 1.056 | 8 port, LED, ventilasi, label |
| switch-kantor | 2.778 | 1U 24 port, 2 SFP, console, kuping rack |
| switch-enterprise | 4.638 | 1U 48 port, 4 SFP uplink, kuping rack |
| olt-kecil | 774 | 4 port SC/APC hijau, SFP, uplink RJ45, console |
| olt-kantor | 1.122 | 1U 8 port PON, 2 SFP, PSU, kuping rack |
| olt-enterprise | 2.058 | 2U 16 port PON, 4 SFP+, 2 PSU, kuping rack |
| ap-rumahan | 552 | Menara mesh, cincin ventilasi, LED, RJ45 |
| ap-kantor | 588 | AP ceiling bulat, LED tengah, ventilasi keliling, RJ45 |
| ap-enterprise | 504 | AP outdoor, 2 antena, 2 RJ45 (satu PoE), bracket |

Pratinjau: `assets-buatan/pratinjau.png` (isometrik, skala konsisten)
dan `assets-buatan/pratinjau-depan.png` (tampak depan, detail port).
Kekurangan jujur: tanpa tekstur PBR, tepi kotak tajam tanpa bevel,
label hanya garis-garis bukan teks, bentuk dasar dari kotak/silinder.
Kelebihan: gaya seragam, semua kelas dan OLT tersedia, ringan untuk
HP kentang, parameter gampang diubah (jumlah port, warna LED untuk
status insiden), tanpa risiko lisensi/merek.

## Rekomendasi

Pilih aset buatan sebagai perangkat inti (router/switch/OLT/AP),
karena hanya jalur ini yang lengkap banyak model tiga kelas termasuk
OLT, seragam, dan bisa diubah mengikuti gameplay config/insiden.
Aset bebas paling bagus adalah Vinish Server Room (CC BY 4.0) untuk
rack dan isi ruang server, plus Kenney/Poly Haven untuk furnitur dan
tekstur ruangan. Jadi campuran: perangkat buatan sendiri, ruangan
dibantu aset bebas berkredit jelas. Bila harus satu sumber saja,
buatan prosedural menang untuk kebutuhan game ini; aset bebas menang
di tekstur dan kesan realistis rack, tapi bolong di OLT/AP dan
gayanya campur-campur.
