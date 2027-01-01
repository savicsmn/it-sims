# IT SIMS — Task Detail Kurikulum Edukasi NOC

Dokumen ini mengubah kurikulum 10 modul di `NOC-KURIKULUM.md` menjadi task yang langsung bisa diimplementasikan dan dimainkan orang pertama di ruang NOC. Setiap modul punya 3 task: latihan terbimbing, insiden shift, dan ujian/sandbox variasi. Total 30 task.

Sumber aturan: `BRIEF.md`, `NOC-DETAIL.md`, `NOC-INSIDEN.md`, `PRD.md`, dan katalog 58 aset di `assets-buatan/README.md`. Nama file aset ditulis persis seperti katalog, misalnya `router-kantor` untuk MakroTrik hAP ac3. Alat atau benda yang tidak ada di katalog 58 model ditandai **belum ada modelnya** dan tidak boleh dianggap aset fisik yang sudah tersedia.

## Aturan main semua task

- **Config bebas, bukan template.** IP, subnet, gateway, DNS, VLAN ID, pool DHCP, route, SSID, channel, profil PON, dan bandwidth dipilih pemain. Game menilai hasil simulasi dan logika jaringan, bukan mencocokkan satu jawaban. Contoh IP di dokumen ini hanya contoh format, bukan kunci jawaban.
- **Diagnosis dulu, tindakan kemudian.** Pemain membaca dashboard/peta/log/LED, memakai alat ukur bila relevan, baru mengubah kabel atau config. Langkah acak yang merusak node lain mengurangi nilai.
- **Mentor menjelaskan kesalahan.** Setiap kegagalan validasi menampilkan gejala, penyebab, dan cara memperbaiki dalam bahasa Indonesia/Inggris. Pada ujian promosi mentor dan petunjuk langkah dimatikan.
- **Tanpa NPC.** Pelanggan, tower jauh, dan perusahaan lain tampil sebagai node, tiket, log, grafik, dan peta. Perangkat fisik yang disentuh pemain hanya aset yang ada di ruangan/lab.
- **Satu ruangan tidak memuat 58 model sekaligus.** Generator task memilih subset aset sesuai task dan tier perusahaan. Model lain adalah variasi pengulangan/perusahaan, bukan semuanya di-spawn bersamaan.
- **Router hanya di ruang NOC** (core/edge/backbone); **NOC di ruangan saja, pelanggan jarak jauh** memakai ONT yang ditangani remote dari dashboard/laptop. Splitter membagi satu PON OLT ke banyak ONT dan dipakai untuk task redaman/kapasitas.
- **Kabel interaktif terpisah sudah ada modelnya:** `kabel-patch-terpisah` dan `kabel-fiber-terpisah` untuk mini-game cabut-pasang; kabel bawaan sebagian mesh lain tetap terpasang permanen.

### Zona ruangan NOC

- **Zona A — Meja NOC dan dashboard:** `meja-noc` RackPro RP-Desk NOC, `kursi-noc` TeknoKit TK-Chair Pro, `layar-dashboard` TeknoKit TK-Wall 55, `laptop-config` TeknoKit TK-Book 14.
- **Zona B — Rack akses:** `rack-42u` RackPro RP-R42U berisi router/switch/AP lab, `patch-panel` RackPro RP-PP24, dan `kabel-set` RackPro RP-Kabel Kit.
- **Zona C — Rack core dan server:** `rack-42u`, router/switch enterprise atau carrier, `server-rackmount` RackPro RP-SV2U, `modul-sfp` RackPro RP-SFP10G, `ups-rackmount` RackPro RP-UPS3K.
- **Zona D — Rack OLT/fiber:** `rack-42u`, OLT sesuai tier, `panel-distribusi-fiber` RackPro RP-ODF24, `splitter-1x4`/`splitter-1x8`/`splitter-1x16` SeratPro, `odp` SeratPro SP-ODP16 (panel distribusi), patch panel, modul SFP, `kabel-fiber-terpisah`. ONT pelanggan satu model (`ont-zetia-f663` Zetia ZX-ONT F663) tampil sebagai node remote di dashboard, bukan perangkat yang didatangi.
- **Zona E — Rak alat dan meja kerja:** `cable-tester` KabelPro KP-CT200, `tang-crimping` KabelPro KP-CR45, `multimeter` KabelPro KP-MM87, `optical-power-meter` SeratPro SP-OPM60, `vfl-laser` SeratPro SP-VFL30, `splicer-fiber` SeratPro SP-FS60, `obeng-set` TeknoKit TK-OB12.
- **Zona F — Dinding/meja uji wireless:** AP rumahan, kantor/SMB, enterprise, dan outdoor yang dipasang untuk pengujian. Tiang/mount AP outdoor **belum ada modelnya**; selama belum dibuat, AP outdoor berada di dudukan lab generik yang juga **belum ada modelnya** atau tampil sebagai node jarak jauh di dashboard.

### XP, pengulangan, dan pembukaan modul

- XP dasar mengikuti PRD: task rutin 5–15, Junior 20–50, Engineer 60–120, Senior 150–300, insiden mayor 400+. XP kurikulum latihan pertama kali boleh memakai nilai task di bawah; pengulangan sandbox dibatasi agar tidak menjadi farming.
- Pengulangan jenis task yang sama dalam 7 hari game terakhir: XP dikali `0.7^n`, dengan `n` jumlah pengulangan, minimum 20% XP dasar. Pertama kali, tanpa bantuan, atau config benar tanpa petunjuk: bonus maksimal ×1,5. Versi insiden shift yang gagal SLA memberi XP 0 untuk task itu; versi latihan boleh diulang tanpa hukuman karier.
- Ambang siap ujian promosi (diperpanjang 1 Jan 2027): Junior ke Engineer 5.000 XP, Engineer ke Senior 16.000 XP, Senior ke Kepala 38.000 XP, dan modul kurikulum jabatan saat ini wajib tuntas (Junior modul 1-2, Engineer 3-7, Senior 8-10). Menyelesaikan modul saja tidak otomatis promosi; pengulangan task kurikulum adalah latihan tanpa XP.
- Pembukaan task karier: Modul 1–2 untuk Junior, Modul 3–7 untuk Engineer, Modul 8–10 untuk Senior, dan task audit/anggaran/insiden mayor untuk Kepala. Teori modul berikutnya boleh dibaca lebih awal, tetapi insiden kariernya tetap terkunci jabatan.
- Generator memakai seed slot, hari, dan perusahaan. Variabel yang berubah meliputi subnet, VLAN, channel, nama pelanggan fiktif, tower/node, penyebab, redaman, beban trafik, merek/tier alat, dan SLA. Hari yang sama pada slot yang sama menghasilkan variabel yang sama agar XP tidak bisa di-farming dengan memuat ulang save.

### Format data implementasi tiap task

Setiap task di bawah dapat diterjemahkan ke data konten dengan field: `id`, `modul`, `jabatan_min`, `tujuan_belajar`, `aset[]` berisi ID file katalog, `zona`, `gejala`, `penyebab_mungkin[]`, `langkah_diagnosis[]`, `aksi_fisik[]`, `config_bebas[]`, `validasi[]`, `kesalahan_umum[]`, `penjelasan_mentor`, `kriteria_lulus`, `xp_dasar`, `sla_menit`, dan `variabel_pengulangan[]`.

---

## Modul 1 — Dasar jaringan

### M01-T1 — LED mati, link pelanggan putus

- **Tujuan belajar:** membedakan gangguan fisik Layer 1 dari gangguan IP/DNS; membaca LED dan memakai cable tester sebelum mengubah config.
- **Alat/aset persis:** `ont-zetia-f663` Zetia ZX-ONT F663 (node pelanggan jarak jauh di dashboard); `switch-rumahan` TepiLink SG108; `patch-panel` RackPro RP-PP24; `kabel-patch-terpisah` RackPro RP-Patch 2m; `cable-tester` KabelPro KP-CT200; `laptop-config` TeknoKit TK-Book 14; `layar-dashboard` TeknoKit TK-Wall 55; `rack-42u` RackPro RP-R42U.
- **Lokasi:** mulai Zona A dashboard, lalu jalan ke Zona B rack akses; ONT pelanggan ditangani remote, pemain tidak datang ke pelanggan.
- **Langkah pemain:** baca alert dan peta; ping ONT dari laptop dan catat gagal di link; periksa LED PON/LOS/LAN ONT di dashboard dan LED port switch; ambil cable tester dari Zona E; uji kabel patch; temukan konektor longgar atau pair tidak tersambung; colok ulang sampai latch mengunci; uji ulang; ping dan traceroute; tutup tiket.
- **Config bebas:** tidak ada config wajib. Pemain boleh memeriksa status port dan mengaktifkan port bila memang nonaktif, tetapi tidak boleh mengganti IP hanya karena LED mati.
- **Validasi:** link fisik `up`, LED hijau, cable tester lulus semua pair, ping ke gateway dan node pelanggan simulasi berhasil, node lain tidak ikut turun.
- **Kesalahan umum & mentor:** restart ONT jarak jauh sebelum cek kabel — mentor: “LED mati adalah petunjuk fisik. Restart tidak memperbaiki konektor longgar.” Mengganti DNS — mentor: “DNS bekerja setelah link dan IP jalan; urutkan diagnosis dari Layer 1.”
- **Kriteria lulus:** penyebab fisik ditemukan, link pulih, verifikasi ping berhasil, dan tidak ada perubahan config yang tidak relevan.
- **XP & pengulangan:** 25 XP. Variabel: port, perangkat TepiLink/Tendara, kabel longgar/pair putus/port nonaktif, pelanggan/node, SLA.

### M01-T2 — Crimping ulang kabel LAN T568B

- **Tujuan belajar:** urutan warna T568B, fungsi pair, cara membaca hasil cable tester, dan membuat terminasi RJ45 yang benar.
- **Alat/aset persis:** `router-budget` Tendara T3R AC1200; `switch-budget` Tendara SG5; `cable-tester` KabelPro KP-CT200; `tang-crimping` KabelPro KP-CR45; `kabel-set` RackPro RP-Kabel Kit; `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona E meja kerja, kemudian Zona B untuk memasang dan menguji link.
- **Langkah pemain:** ambil kabel gagal dari rack; pasang cable tester dan remote-nya; baca pair yang putus/tertukar; potong ujung rusak dalam mini-game; susun warna T568B; masukkan ke plug; crimp dengan tang; uji ulang; pasang ke Tendara SG5 dan T3R AC1200; ping dari laptop.
- **Config bebas:** alamat laptop boleh dipilih dari subnet lab yang sedang aktif. Tidak ada IP template; yang dinilai adalah laptop berada dalam subnet yang sama dengan gateway lab.
- **Validasi:** urutan pair benar, tidak ada short/open/split pair, LED link menyala, ping gateway berhasil. Validasi config memakai `IP_FORMAT` dan `GATEWAY_IN_SUBNET` bila pemain mengubah IP laptop.
- **Kesalahan umum & mentor:** urutan warna asal rapi — mentor menjelaskan pair harus berpasangan agar noise saling meniadakan. Crimp sebelum kabel masuk penuh — mentor meminta cek ujung tembaga terlihat dan jaket kabel terjepit strain relief.
- **Kriteria lulus:** cable tester lulus, link stabil, dan pemain dapat memilih penjelasan singkat kenapa split pair menyebabkan link gagal/lambat.
- **XP & pengulangan:** 35 XP. Variabel: pair rusak, ujung A/B, merek rumahan Tendara/TepiLink, panjang kabel, gejala link mati atau hanya 100 Mbps.

### M01-T3 — Ujian diagnosis OSI dari gejala

- **Tujuan belajar:** memakai ping, traceroute, log, dan LED untuk menentukan layer masalah tanpa menebak.
- **Alat/aset persis:** `router-kantor` MakroTrik hAP ac3; `switch-kantor` MakroTrik CRS327-24G; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `cable-tester` KabelPro KP-CT200; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A untuk terminal/dashboard, Zona B/C untuk memeriksa LED dan kabel.
- **Langkah pemain:** terima tiga gejala berurutan, misalnya ping IP berhasil tetapi nama web gagal, traceroute berhenti di gateway, dan LED port mati; jalankan ping gateway, ping IP server, resolve DNS, traceroute, dan baca log; tandai layer penyebab; lakukan satu perbaikan yang relevan untuk tiap gejala; verifikasi ulang.
- **Config bebas:** bila penyebabnya DNS, pemain bebas memilih DNS lokal atau publik yang terjangkau route. Bila penyebabnya gateway, pemain bebas memperbaiki IP host atau gateway selama keduanya konsisten.
- **Validasi:** `DNS_REACHABLE`, `GATEWAY_IN_SUBNET`, `GATEWAY_REACHABLE`, link fisik, dan simulasi pelanggan online. Diagnosis layer harus cocok dengan bukti alat, bukan hanya hasil akhir.
- **Kesalahan umum & mentor:** menyebut semua gangguan sebagai “internet mati” — mentor meminta bukti tiap layer. Mengganti banyak config sekaligus — mentor: ubah satu variabel, uji, lalu lanjut.
- **Kriteria lulus:** minimal dua dari tiga penyebab teridentifikasi benar, semua layanan pulih, dan tidak ada node sehat yang dirusak. Versi ujian promosi tanpa mentor lulus pada nilai 70.
- **XP & pengulangan:** 50 XP. Variabel: kombinasi Layer 1/2/3/DNS, subnet, node server/pelanggan, merek kantor, urutan gejala.

## Modul 2 — IP dan subnetting

### M02-T1 — Bangun LAN ONT pelanggan jarak jauh dengan subnet pilihan sendiri

- **Tujuan belajar:** memilih subnet privat, gateway, DHCP pool, dan DNS yang saling konsisten.
- **Alat/aset persis:** `ont-zetia-f663` Zetia ZX-ONT F663 (remote); `switch-rumahan` TepiLink SG108; `laptop-config` TeknoKit TK-Book 14; `layar-dashboard` TeknoKit TK-Wall 55; `kabel-patch-terpisah` RackPro RP-Patch 2m.
- **Lokasi:** Zona A dashboard/laptop untuk config ONT jarak jauh, Zona B untuk switch lab NOC. Router di ruangan hanya core/edge, bukan router pelanggan.
- **Langkah pemain:** baca kebutuhan jumlah perangkat; buka sesi remote ONT dari dashboard; buka config LAN/WiFi ONT; pilih subnet privat dan prefix yang cukup; tentukan IP gateway; buat pool DHCP di luar IP statis; pilih DNS; terapkan; sambungkan laptop melalui SG108; uji DHCP, ping gateway, ping server, dan resolve DNS.
- **Config bebas:** subnet, prefix, posisi gateway, rentang DHCP, dan DNS bebas. IP tidak wajib 192.168.1.1.
- **Validasi:** `IP_FORMAT`, `IP_CONFLICT`, `GATEWAY_IN_SUBNET`, `GATEWAY_REACHABLE`, `DHCP_POOL`, `DNS_REACHABLE`; kapasitas alamat cukup untuk kebutuhan task.
- **Kesalahan umum & mentor:** pool DHCP mencakup gateway — mentor: alamat statis harus dicadangkan agar tidak dibagikan ke pelanggan. Prefix terlalu kecil — mentor meminta hitung host yang dibutuhkan sebelum memilih prefix.
- **Kriteria lulus:** laptop mendapat IP dari pool, gateway dan DNS bekerja, tidak ada konflik, dan dokumentasi subnet terisi.
- **XP & pengulangan:** 40 XP. Variabel: jumlah perangkat, ONT tetap Zetia ZX-ONT F663, subnet awal kosong, kebutuhan IP statis, DNS lokal/publik.

### M02-T2 — IP bentrok dan gateway di luar subnet

- **Tujuan belajar:** menemukan dua perangkat ber-IP sama dan memperbaiki gateway yang tidak terjangkau.
- **Alat/aset persis:** `router-smb` DeLinka DL-R1750; `switch-smb` NetRoda NR-GS16P; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A untuk log/ARP, Zona B/C untuk memeriksa label dan LED perangkat.
- **Langkah pemain:** baca alert IP bentrok; ping alamat bermasalah; baca log dan tabel ARP/MAC di laptop; cocokkan MAC dengan label DL-R1750 dan server; tentukan perangkat yang harus diganti IP-nya; periksa gateway host; ubah IP/gateway secara bebas tetapi konsisten; bersihkan cache ARP simulasi; uji ping dan layanan server.
- **Config bebas:** pemain boleh mengganti IP router, server, atau gateway, selama tidak bentrok dan semua host menunjuk gateway yang benar.
- **Validasi:** `IP_CONFLICT`, `GATEWAY_IN_SUBNET`, `GATEWAY_REACHABLE`, `SUBNET_OVERLAP`; layanan server tetap dapat dijangkau setelah perubahan.
- **Kesalahan umum & mentor:** mematikan salah satu perangkat tanpa mencatat IP — mentor: konflik hilang sementara, tetapi akar masalah belum diperbaiki. Mengganti gateway ke IP kosong — mentor: gateway harus perangkat nyata yang link-nya up.
- **Kriteria lulus:** tidak ada IP ganda, gateway terjangkau, server online, dan perubahan terdokumentasi.
- **XP & pengulangan:** 60 XP. Variabel: pasangan perangkat bentrok, subnet, gateway salah, merek SMB, layanan yang terganggu.

### M02-T3 — Subnetting tiga segmen kantor

- **Tujuan belajar:** membagi jaringan menjadi segmen pelanggan, manajemen, dan server tanpa tumpang tindih serta dengan ukuran sesuai kebutuhan.
- **Alat/aset persis:** `router-kantor` MakroTrik hAP ac3; `switch-kantor` MakroTrik CRS327-24G; `ap-kantor` MakroTrik cAP ax; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona B/C rack kantor dan Zona F untuk cAP ax.
- **Langkah pemain:** baca kebutuhan host tiap segmen; rancang tiga subnet; pasang label segmen pada port CRS327-24G; config interface hAP ac3; atur gateway dan DHCP tiap segmen; sambungkan server dan cAP ax; uji komunikasi yang diizinkan dan isolasi yang diminta.
- **Config bebas:** blok IP awal, prefix tiap segmen, gateway, pool DHCP, dan DNS bebas selama kapasitas cukup dan tidak overlap.
- **Validasi:** `SUBNET_OVERLAP`, `IP_CONFLICT`, `DHCP_POOL`, `GATEWAY_IN_SUBNET`, `DEVICE_CAPACITY`; trafik antar segmen sesuai aturan task.
- **Kesalahan umum & mentor:** semua segmen memakai subnet sama — mentor menjelaskan router tidak dapat membedakan tujuan. Prefix terlalu besar untuk segmen kecil — nilai efisiensi turun, mentor menunjukkan pemborosan alamat.
- **Kriteria lulus:** tiga segmen online, tidak overlap, kapasitas cukup, dan pemain tidak memakai subnet template yang dipaksakan game.
- **XP & pengulangan:** 80 XP. Variabel: jumlah host, jumlah segmen 3–5, merek MakroTrik/DeLinka/NetRoda, kebutuhan isolasi, server/AP yang ikut.

## Modul 3 — Switching dan VLAN

### M03-T1 — Pelanggan masuk VLAN yang salah

- **Tujuan belajar:** membedakan port access dan trunk serta menyelaraskan VLAN pelanggan dari switch sampai router.
- **Alat/aset persis:** `router-kantor` MakroTrik hAP ac3; `switch-kantor` MakroTrik CRS327-24G; `switch-rumahan` TepiLink SG108; `laptop-config` TeknoKit TK-Book 14; `patch-panel` RackPro RP-PP24; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona B rack akses.
- **Langkah pemain:** baca tiket pelanggan mendapat jaringan yang keliru; lacak kabel dari patch panel ke port CRS327-24G; baca mode dan VLAN port; periksa VLAN interface hAP ac3; pilih VLAN ID bebas yang konsisten; ubah port pelanggan menjadi access VLAN tersebut; pastikan trunk membawa VLAN itu; uji DHCP, gateway, dan isolasi dari VLAN lain.
- **Config bebas:** VLAN ID 1–4094 bebas, subnet dan DHCP mengikuti rancangan pemain selama konsisten.
- **Validasi:** `VLAN_MATCH`, `DHCP_POOL`, `GATEWAY_REACHABLE`; pelanggan tidak bocor ke VLAN manajemen/server yang dilarang.
- **Kesalahan umum & mentor:** mengubah VLAN di switch saja — mentor: VLAN adalah kesepakatan sepanjang jalur, router dan trunk harus ikut. Menjadikan port pelanggan trunk — mentor menjelaskan risiko dan perbedaan access/trunk.
- **Kriteria lulus:** pelanggan berada di VLAN yang dimaksud, mendapat IP yang benar, dan VLAN lain tetap terisolasi.
- **XP & pengulangan:** 70 XP. Variabel: VLAN ID, port, subnet, pelanggan, switch TepiLink/NetRoda/MakroTrik, penyebab salah access atau trunk belum membawa VLAN.

### M03-T2 — Trunk enterprise membawa banyak VLAN

- **Tujuan belajar:** merancang trunk antar switch/router enterprise, native VLAN, dan daftar VLAN yang diizinkan.
- **Alat/aset persis:** `router-enterprise` Siska XR9000; `switch-enterprise` Siska Katalis 48G; `switch-smb` NetRoda NR-GS16P; `server-rackmount` RackPro RP-SV2U; `modul-sfp` RackPro RP-SFP10G; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona C rack core, lalu Zona B rack akses.
- **Langkah pemain:** baca kebutuhan VLAN pelanggan, server, dan manajemen; periksa uplink Katalis 48G ke XR9000; pasang/cek modul SFP; config trunk di kedua ujung; tentukan allowed VLAN dan native VLAN; config subinterface/router VLAN; uji tiap VLAN dan pastikan VLAN yang tidak diizinkan tidak lewat.
- **Config bebas:** VLAN ID, subnet tiap VLAN, native VLAN, dan gateway bebas selama kedua ujung trunk sepakat.
- **Validasi:** `VLAN_MATCH`, `SUBNET_OVERLAP`, `IP_CONFLICT`, link SFP up, trafik tiap VLAN sampai tujuan, tidak ada kebocoran antar VLAN.
- **Kesalahan umum & mentor:** allowed VLAN hanya di satu ujung — mentor: trunk adalah perjanjian dua sisi. Native VLAN berbeda — mentor menunjukkan gejala trafik masuk segmen yang salah.
- **Kriteria lulus:** semua VLAN yang diminta lewat, yang dilarang tidak lewat, dan dokumentasi trunk terisi.
- **XP & pengulangan:** 100 XP. Variabel: jumlah VLAN, ID, native VLAN, uplink tembaga/SFP, merek Siska/Junipir/NetRoda, server yang dipindah segmen.

### M03-T3 — Loop kabel dan broadcast storm

- **Tujuan belajar:** mengenali loop Layer 2, memakai STP/port security, dan menghentikan storm tanpa mematikan seluruh jaringan.
- **Alat/aset persis:** `switch-carrier` Junipir JR-EX48; `switch-enterprise` Siska Katalis 48G; `patch-panel` RackPro RP-PP24; `kabel-set` RackPro RP-Kabel Kit; `cable-tester` KabelPro KP-CT200; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona B/C, mengikuti LED berkedip cepat dan kabel patch antar port.
- **Langkah pemain:** baca grafik broadcast dan CPU switch; identifikasi port dengan trafik abnormal; lacak kabel loop di patch panel; nonaktifkan satu port loop atau cabut kabel yang benar; aktifkan STP dan port security sesuai kebijakan; tunggu topologi stabil; uji ping dan trafik normal; dokumentasikan port.
- **Config bebas:** prioritas STP, port yang dijadikan root/blocking, batas MAC port security, dan VLAN terdampak dipilih pemain selama loop terputus dan jalur sah tetap hidup.
- **Validasi:** tidak ada loop aktif, broadcast turun ke ambang normal, ping pelanggan pulih, port sah tidak ikut mati, `VLAN_MATCH` tetap benar.
- **Kesalahan umum & mentor:** mencabut uplink utama — mentor meminta buktikan port mana yang membentuk loop sebelum mencabut. Mematikan STP — mentor: STP adalah pengaman, bukan penyebab storm.
- **Kriteria lulus:** storm berhenti, layanan pulih, loop terdokumentasi, dan port security/STP aktif.
- **XP & pengulangan:** 120 XP. Variabel: posisi loop, VLAN, switch Junipir/Siska/MakroTrik, jumlah port terdampak, ada/tidaknya port security awal.

## Modul 4 — Routing dan NAT

### M04-T1 — LAN privat pertama kali keluar internet

- **Tujuan belajar:** default route, gateway upstream, dan NAT untuk LAN privat.
- **Alat/aset persis:** `router-kantor` MakroTrik hAP ac3; `switch-kantor` MakroTrik CRS327-24G; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona B/C; internet dan upstream tampil sebagai node dashboard, bukan aset fisik.
- **Langkah pemain:** uji ping gateway LAN; uji ping upstream; baca tabel route hAP ac3; tentukan interface WAN dan next-hop; buat default route; aktifkan NAT untuk subnet LAN pilihan pemain; uji ping IP publik simulasi dan resolve DNS; pastikan trafik balik sampai laptop.
- **Config bebas:** subnet LAN, gateway, DNS, dan alamat WAN simulasi bebas selama route dan NAT konsisten.
- **Validasi:** `ROUTE_NEXT_HOP`, `NAT_REQUIRED`, `DNS_REACHABLE`, `GATEWAY_REACHABLE`; tidak ada route loop.
- **Kesalahan umum & mentor:** NAT aktif tetapi default route kosong — mentor: NAT menerjemahkan alamat, route menentukan jalan. Default route menunjuk IP LAN sendiri — mentor: next-hop harus router tetangga yang terjangkau.
- **Kriteria lulus:** laptop dan server yang diizinkan dapat keluar, DNS bekerja, dan LAN tetap privat.
- **XP & pengulangan:** 70 XP. Variabel: subnet LAN, upstream, DNS, router MakroTrik/DeLinka, penyebab route/NAT/DNS.

### M04-T2 — Route statis antar dua lokasi

- **Tujuan belajar:** route statis dua arah, next-hop, dan verifikasi traceroute antar segmen.
- **Alat/aset persis:** `router-enterprise` Siska XR9000; `router-carrier` Junipir JR-MX900; `switch-enterprise` Siska Katalis 48G; `switch-carrier` Junipir JR-EX48; `modul-sfp` RackPro RP-SFP10G; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona C rack core; lokasi kedua tampil sebagai node jarak jauh di peta, perangkat fisik ujung jauh tidak di-spawn ulang.
- **Langkah pemain:** baca subnet lokal dan tujuan; periksa link SFP XR9000–JR-MX900; tentukan jaringan transit bebas; buat route ke subnet tujuan melalui next-hop; buat route balik; traceroute dari laptop ke server tujuan; perbaiki hop yang berhenti; dokumentasikan route.
- **Config bebas:** subnet transit, subnet tujuan, metrik, dan next-hop bebas selama tidak overlap dan dua arah.
- **Validasi:** `ROUTE_NEXT_HOP`, `ROUTING_LOOP`, `SUBNET_OVERLAP`; traceroute sampai tujuan dan trafik balik berhasil.
- **Kesalahan umum & mentor:** route hanya satu arah — mentor: paket sampai tetapi balasan tidak tahu jalan pulang. Next-hop berada di subnet asing — mentor meminta cek interface yang benar-benar terhubung.
- **Kriteria lulus:** komunikasi dua arah berhasil, tidak ada loop, dan route terdokumentasi.
- **XP & pengulangan:** 110 XP. Variabel: subnet tujuan, transit, merek Siska/Junipir, jumlah hop, penyebab route hilang/loop/link SFP.

### M04-T3 — Routing loop dan jalur cadangan

- **Tujuan belajar:** membaca traceroute yang berputar, memperbaiki route, dan menyiapkan failover dasar.
- **Alat/aset persis:** `router-carrier` Junipir JR-MX900; `router-enterprise` Siska XR9000; `switch-carrier` Junipir JR-EX48; `switch-enterprise` Siska Katalis 48G; `modul-sfp` RackPro RP-SFP10G; `laptop-config` TeknoKit TK-Book 14; `server-rackmount` RackPro RP-SV2U.
- **Lokasi:** Zona C rack core dan Zona A untuk traceroute/grafik.
- **Langkah pemain:** terima alert latency dan TTL habis; traceroute dan temukan hop berulang; baca tabel route kedua router; hapus/ubah route yang saling menunjuk; tetapkan route utama dan cadangan dengan metrik berbeda; matikan link utama dalam simulasi; verifikasi trafik pindah; pulihkan link dan cek tidak flapping.
- **Config bebas:** subnet, next-hop, metrik, dan urutan prioritas bebas selama tujuan akhir tercapai dan cadangan hanya aktif saat utama gagal.
- **Validasi:** `ROUTING_LOOP`, `ROUTE_NEXT_HOP`, traceroute tidak berulang, failover berhasil, packet loss kembali normal.
- **Kesalahan umum & mentor:** menambah route baru tanpa menghapus route loop — mentor: tabel route yang bertentangan membuat hasil tidak dapat diprediksi. Metrik cadangan lebih kecil dari utama — mentor menjelaskan prioritas metrik.
- **Kriteria lulus:** loop hilang, failover terbukti, dan layanan pulih pada kedua keadaan link.
- **XP & pengulangan:** 150 XP. Variabel: pasangan router, subnet tujuan, metrik, link yang gagal, gejala loop/latency/packet loss.

## Modul 5 — Wireless

### M05-T1 — AP offline karena PoE dan kabel

- **Tujuan belajar:** memeriksa daya PoE, anggaran daya switch, kabel, dan status AP sebelum mengganti config wireless.
- **Alat/aset persis:** `switch-smb` NetRoda NR-GS16P; `ap-smb` Yunikita YK-AP Lite; `cable-tester` KabelPro KP-CT200; `multimeter` KabelPro KP-MM87; `kabel-set` RackPro RP-Kabel Kit; `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona B untuk switch PoE, Zona F untuk YK-AP Lite, Zona E untuk alat ukur.
- **Langkah pemain:** baca alert AP offline; cek LED NR-GS16P dan YK-AP Lite; baca status PoE dan total anggaran daya; uji kabel dengan cable tester; ukur tegangan simulasi dengan multimeter; pindah ke port PoE yang sehat atau kurangi beban; tunggu AP boot; config SSID/channel bebas; uji klien simulasi terhubung.
- **Config bebas:** SSID, channel, daya pancar, VLAN AP, dan IP manajemen bebas selama tidak bertabrakan dengan AP tetangga.
- **Validasi:** link dan PoE up, total daya tidak melebihi kapasitas switch, `AP_CHANNEL`, `VLAN_MATCH`, klien mendapat IP dan DNS.
- **Kesalahan umum & mentor:** mengganti SSID saat AP tidak mendapat daya — mentor: selesaikan Layer 1 dan daya dulu. Menambah AP tanpa menghitung PoE budget — mentor menunjukkan port terakhir gagal menyala.
- **Kriteria lulus:** AP online stabil, klien terhubung, dan penyebab daya/kabel tercatat.
- **XP & pengulangan:** 70 XP. Variabel: port PoE, beban daya, pair kabel rusak, AP Yunikita/MakroTrik/TepiLink, SSID/channel awal.

### M05-T2 — Channel WiFi bertabrakan

- **Tujuan belajar:** survei channel 2,4 GHz, memilih channel 1/6/11, dan mengatur daya agar AP tidak saling mengganggu.
- **Alat/aset persis:** `ap-rumahan` TepiLink Deko M4; `ap-kantor` MakroTrik cAP ax; `ap-smb` Yunikita YK-AP Lite; `switch-smb` NetRoda NR-GS16P; `laptop-config` TeknoKit TK-Book 14; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona F dinding/meja uji wireless dan Zona A untuk survei spektrum UI.
- **Langkah pemain:** baca keluhan WiFi lambat; jalankan survei channel di laptop; catat channel dan kekuatan tiga AP; ubah channel agar tidak tumpang tindih; turunkan daya AP yang terlalu kuat; samakan SSID bila roaming diminta; uji throughput dan roaming klien simulasi.
- **Config bebas:** SSID, pembagian channel 1/6/11, daya tiap AP, dan band yang dipakai bebas selama interferensi turun.
- **Validasi:** `AP_CHANNEL`, tidak ada AP berdekatan pada channel tumpang tindih, throughput membaik, klien tetap mendapat IP/DNS.
- **Kesalahan umum & mentor:** memilih channel 3 karena terlihat kosong — mentor: channel 2,4 GHz tumpang tindih, gunakan pola 1/6/11. Daya maksimum di semua AP — mentor: sinyal kuat belum tentu bersih.
- **Kriteria lulus:** interferensi turun, throughput mencapai target task, dan roaming tidak memutus klien simulasi.
- **XP & pengulangan:** 80 XP. Variabel: channel awal, posisi AP, daya, merek AP, jumlah klien, band 2,4/5 GHz.

### M05-T3 — Roaming enterprise dan AP outdoor

- **Tujuan belajar:** SSID/VLAN konsisten, channel berbeda, daya seimbang, dan perbedaan AP indoor/outdoor.
- **Alat/aset persis:** `ap-enterprise` Siska AirAP 900; `ap-enterprise-aroeba` Aroeba AB-AP635; `ap-outdoor` Yunikita YK-AP Outdoor 5; `switch-enterprise` Siska Katalis 48G; `laptop-config` TeknoKit TK-Book 14; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona F untuk AirAP 900 dan AB-AP635; YK-AP Outdoor 5 di area uji outdoor simulasi. Tiang/mount outdoor **belum ada modelnya**.
- **Langkah pemain:** baca peta cakupan; periksa SSID, VLAN, channel, dan daya ketiga AP; samakan SSID dan VLAN klien; bedakan channel; atur daya agar sel tidak terlalu tumpang tindih; uji klien simulasi berpindah antar AP; periksa AP outdoor tidak memakai channel yang mengganggu link tetangga.
- **Config bebas:** nama SSID, VLAN ID, channel, daya, dan IP manajemen bebas selama roaming dan isolasi jaringan benar.
- **Validasi:** `AP_CHANNEL`, `VLAN_MATCH`, DHCP/DNS tetap bekerja setelah roaming, tidak ada putus berkepanjangan, kapasitas klien tiap AP tidak terlampaui.
- **Kesalahan umum & mentor:** SSID sama tetapi VLAN berbeda — mentor: klien berpindah jaringan saat roaming. AP outdoor daya terlalu besar — mentor menunjukkan interferensi jarak jauh.
- **Kriteria lulus:** roaming berhasil, klien tetap online, channel bersih, dan AP outdoor sesuai peruntukan.
- **XP & pengulangan:** 120 XP. Variabel: merek enterprise, channel, daya, VLAN, jumlah klien, cuaca untuk AP outdoor.

## Modul 6 — Fiber dan OLT/GPON

Splitter PLC 1:4/1:8/1:16 memakai insertion loss nominal game 7,2/10,5/13,8 dB; nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti, rentang antarprodusen/grade/konektor kira-kira 1:4 6,8–7,4 dB, 1:8 10,0–10,7 dB, 1:16 13,2–14,0 dB. ONT aktif hanya satu: Zetia ZX-ONT F663 (`ont-zetia-f663`), referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia, ditangani remote dari NOC.

### M06-T1 — LOS merah dan konektor fiber kotor

- **Tujuan belajar:** membaca LOS, mengukur redaman, membersihkan dan memasang konektor SC/APC dengan urutan aman.
- **Alat/aset persis:** `olt-fokushis` FokusHis FH-OLT4; `optical-power-meter` SeratPro SP-OPM60; `vfl-laser` SeratPro SP-VFL30; `kabel-set` RackPro RP-Kabel Kit; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona D rack OLT dan Zona E untuk alat fiber.
- **Langkah pemain:** baca alert LOS dan port PON FH-OLT4; cek LED; ukur daya optik dengan SP-OPM60; gunakan VFL untuk memastikan jalur fiber; lepas konektor SC/APC; bersihkan dalam mini-game; colok kembali sampai latch tepat; ukur ulang; verifikasi pelanggan simulasi online.
- **Config bebas:** profil pelanggan dan VLAN boleh diperiksa, tetapi tidak diganti untuk menutupi masalah fisik. Ambang alarm redaman mengikuti profil PON yang dipilih perusahaan.
- **Validasi:** `FIBER_ATTENUATION` berada dalam batas profil, LOS padam, daya optik stabil, pelanggan online, port PON lain tidak terganggu.
- **Kesalahan umum & mentor:** meniup konektor atau menyentuh ferrule — mentor menjelaskan kontaminasi menaikkan redaman. Mengganti profil bandwidth saat LOS — mentor: profil tidak memperbaiki cahaya yang tidak sampai.
- **Kriteria lulus:** redaman masuk batas, LOS hilang, dan hasil ukur sebelum/sesudah tercatat.
- **XP & pengulangan:** 80 XP. Variabel: OLT FokusHis/EsGeKu/Visol/SiData/Wahwei kecil, port PON, redaman awal, konektor kotor/longgar/fiber tertekuk.

### M06-T2 — Modul SFP uplink OLT rusak

- **Tujuan belajar:** membedakan gangguan PON pelanggan dari uplink OLT dan mengganti SFP dengan urutan aman.
- **Alat/aset persis:** `olt-esgeku` EsGeKu HQ-OLT8; `switch-kantor` MakroTrik CRS327-24G; `modul-sfp` RackPro RP-SFP10G; `optical-power-meter` SeratPro SP-OPM60; `obeng-set` TeknoKit TK-OB12; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona D rack OLT dan Zona C/B untuk switch uplink.
- **Langkah pemain:** baca alert banyak pelanggan satu OLT turun; cek status PON dan uplink; ukur daya optik uplink; matikan port SFP; lepas bail handle; cabut modul rusak; pasang RP-SFP10G pengganti; sambungkan fiber; nyalakan port; cek LED/link, trafik, dan pelanggan.
- **Config bebas:** VLAN uplink, IP manajemen OLT, dan profil PON bebas selama konsisten dengan switch dan router.
- **Validasi:** link SFP up, redaman dalam batas, `VLAN_MATCH`, trafik uplink pulih, pelanggan pada PON kembali online.
- **Kesalahan umum & mentor:** cabut SFP saat port aktif dan fiber masih tertekuk — mentor meminta urutan aman. Mengganti OLT sebelum cek uplink — mentor: gejala massal mengarah ke titik bersama.
- **Kriteria lulus:** uplink stabil, pelanggan pulih, modul rusak ditandai untuk stok/gudang, dan tidak ada port lain yang dimatikan.
- **XP & pengulangan:** 100 XP. Variabel: OLT EsGeKu/Visol/Zetia/Wahwei, kecepatan SFP, redaman, VLAN uplink, jumlah pelanggan terdampak.

### M06-T3 — Splicing fiber dan profil PON pelanggan baru

- **Tujuan belajar:** menyambung fiber, menghitung anggaran redaman, dan membuat profil PON/VLAN/bandwidth pelanggan.
- **Alat/aset persis:** `olt-kantor` Wahwei MA5612T; `splicer-fiber` SeratPro SP-FS60; `optical-power-meter` SeratPro SP-OPM60; `vfl-laser` SeratPro SP-VFL30; `kabel-set` RackPro RP-Kabel Kit; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona E meja splicing, lalu Zona D rack OLT.
- **Langkah pemain:** baca order pelanggan baru; periksa port PON dan kapasitas MA5612T; siapkan fiber; lakukan splicing dengan SP-FS60 dalam mini-game; ukur redaman dengan OPM dan cek kontinuitas VFL; buat profil PON, VLAN, bandwidth, dan IP/DHCP bebas; aktifkan pelanggan simulasi; uji ping, DNS, dan throughput.
- **Config bebas:** VLAN ID, subnet/IP pelanggan, pool DHCP, bandwidth naik/turun, dan nama profil bebas selama kapasitas PON dan uplink cukup.
- **Validasi:** `FIBER_ATTENUATION`, `DEVICE_CAPACITY`, `VLAN_MATCH`, `DHCP_POOL`, `DNS_REACHABLE`, `QOS_LIMIT`; redaman total tidak melebihi profil.
- **Kesalahan umum & mentor:** splice terlihat menyambung tetapi redaman tinggi — mentor meminta ukur, bukan menilai dari tampilan. Bandwidth profil melebihi kapasitas uplink — mentor menunjukkan oversubscription yang tidak terkendali.
- **Kriteria lulus:** sambungan lulus ukur, pelanggan online sesuai paket, dan dokumentasi port/redaman/profil lengkap.
- **XP & pengulangan:** 120 XP. Variabel: OLT Wahwei/Zetia/FokusHis/EsGeKu/Visol/SiData, jarak/redaman, paket bandwidth, VLAN, jumlah pelanggan pada PON. ONT pelanggan tampil sebagai node remote di dashboard (model `ont-*` ada di katalog), splitter memakai model `splitter-1x4`/`splitter-1x8`/`splitter-1x16` dan `odp` di Zona D; hitung redaman splitter 1:4/1:8/1:16 terhadap anggaran PON dengan insertion loss nominal 7,2/10,5/13,8 dB (tipikal datasheet, rentang kira-kira 6,8–7,4 / 10,0–10,7 / 13,2–14,0 dB), lalu tambahkan redaman fiber, konektor, dan splice dari skenario.

## Modul 7 — Monitoring dan troubleshooting

### M07-T1 — Triage dashboard dan prioritas SLA

- **Tujuan belajar:** memilah alert berdasarkan dampak pelanggan, SLA, dan ketergantungan perangkat.
- **Alat/aset persis:** `laptop-config` TeknoKit TK-Book 14; `server-rackmount` RackPro RP-SV2U; `ups-rackmount` RackPro RP-UPS3K; `switch-enterprise` Siska Katalis 48G; `olt-kantor` Wahwei MA5612T; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A dashboard, kemudian Zona C/D untuk verifikasi LED.
- **Langkah pemain:** baca semua alert awal shift; kelompokkan berdasarkan node dan jumlah pelanggan; cek grafik trafik, UPS, suhu, dan log; buat urutan prioritas; kerjakan penyebab bersama sebelum gejala turunan; perbarui tiket; verifikasi alert yang benar-benar hilang.
- **Config bebas:** ambang alert dan label prioritas boleh disesuaikan perusahaan, tetapi tidak boleh menyembunyikan alert kritis agar terlihat selesai.
- **Validasi:** urutan tindakan sesuai dampak/SLA, tidak ada alert kritis terlewat, status dashboard cocok dengan LED dan simulasi trafik.
- **Kesalahan umum & mentor:** mengerjakan alert paling atas tanpa melihat dampak — mentor: satu uplink putus dapat menimbulkan banyak alert turunan. Menutup tiket karena alert hilang sesaat — mentor meminta verifikasi stabil.
- **Kriteria lulus:** prioritas benar, insiden kritis ditangani dalam SLA, dan tiket turunan terhubung ke penyebab utama.
- **XP & pengulangan:** 80 XP. Variabel: jumlah alert, SLA, node penyebab, pelanggan terdampak, shift siang/malam, merek perangkat.

### M07-T2 — Latency tinggi, cari hop bermasalah

- **Tujuan belajar:** memakai traceroute, grafik trafik, dan status link untuk membedakan kongesti, link degraded, dan route salah.
- **Alat/aset persis:** `router-carrier` Junipir JR-MX900; `switch-enterprise` Siska Katalis 48G; `server-rackmount` RackPro RP-SV2U; `modul-sfp` RackPro RP-SFP10G; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A untuk traceroute/grafik, Zona C untuk memeriksa SFP dan LED.
- **Langkah pemain:** catat latency awal; traceroute ke server dan node pelanggan; bandingkan hop yang melonjak; baca pemakaian link dan error counter; periksa SFP/kabel bila error fisik tinggi; pilih tindakan: perbaiki link, pindah route, atau batasi trafik tidak prioritas; ukur ulang latency dan packet loss.
- **Config bebas:** route cadangan, metrik, batas bandwidth, dan prioritas QoS bebas selama total jaminan tidak melebihi kapasitas.
- **Validasi:** latency dan packet loss turun ke target, `ROUTE_NEXT_HOP`, `ROUTING_LOOP`, `QOS_LIMIT`, trafik prioritas tetap lewat.
- **Kesalahan umum & mentor:** menyalahkan DNS untuk latency ping IP — mentor memisahkan resolusi nama dari waktu tempuh paket. Menambah bandwidth di config melebihi link fisik — mentor: config tidak menciptakan kapasitas fisik.
- **Kriteria lulus:** hop penyebab ditemukan dengan bukti, latency pulih, dan tindakan tidak memutus layanan lain.
- **XP & pengulangan:** 110 XP. Variabel: hop bermasalah, beban link, error SFP, route, pelanggan VIP, jam sibuk.

### M07-T3 — Backup config, dokumentasi, dan eskalasi yang benar

- **Tujuan belajar:** backup sebelum perubahan, dokumentasi topologi/IP, dan membuat catatan eskalasi yang dapat ditindaklanjuti.
- **Alat/aset persis:** `laptop-config` TeknoKit TK-Book 14; `server-rackmount` RackPro RP-SV2U; `patch-panel` RackPro RP-PP24; `router-enterprise` Siska XR9000; `switch-enterprise` Siska Katalis 48G; `olt-enterprise` Wahwei MA5616T; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A, B, C, dan D untuk mencocokkan label fisik dengan dokumentasi.
- **Langkah pemain:** ekspor/backup config router, switch, dan OLT ke server; cocokkan port patch panel dengan label; perbarui tabel IP/VLAN/PON dari data yang benar-benar terbaca; tandai data yang tidak diketahui sebagai belum terverifikasi; buat ringkasan insiden, bukti diagnosis, tindakan, dan risiko; eskalasi bila di luar kewenangan jabatan.
- **Config bebas:** nama file backup, label dokumentasi, dan struktur catatan bebas, tetapi isi IP/VLAN/port harus sama dengan keadaan perangkat.
- **Validasi:** backup dapat dibaca kembali, dokumentasi cocok dengan config aktif, tidak ada data karangan, eskalasi berisi gejala, bukti, dampak, dan langkah yang sudah dicoba.
- **Kesalahan umum & mentor:** mengisi dokumentasi dari ingatan — mentor: baca perangkat dan label, jangan mengarang data. Backup setelah config rusak — mentor: backup adalah langkah sebelum perubahan berisiko.
- **Kriteria lulus:** backup valid, dokumentasi akurat, dan engineer berikutnya dapat melanjutkan hanya dari catatan pemain.
- **XP & pengulangan:** 70 XP. Variabel: perangkat yang diaudit, selisih label/config, insiden yang dieskalasi, merek enterprise/carrier.

## Modul 8 — Keamanan dan DDoS

### M08-T1 — Hardening akses manajemen perangkat

- **Tujuan belajar:** mengganti kredensial bawaan simulasi, membatasi akses manajemen, dan menonaktifkan port/layanan tidak dipakai.
- **Alat/aset persis:** `router-enterprise` Siska XR9000; `switch-enterprise` Siska Katalis 48G; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A untuk config, Zona C untuk verifikasi port fisik.
- **Langkah pemain:** baca temuan audit; buat VLAN/IP manajemen bebas; batasi akses hanya dari laptop NOC; ganti kredensial bawaan dalam UI simulasi; nonaktifkan port kosong; simpan backup; uji akses sah berhasil dan akses dari VLAN pelanggan gagal.
- **Config bebas:** VLAN manajemen, subnet, IP perangkat, dan daftar IP yang diizinkan bebas selama tidak mengunci pemain dari perangkat.
- **Validasi:** akses manajemen hanya dari jaringan yang diizinkan, port tidak dipakai nonaktif, layanan pelanggan tetap jalan, backup tersedia. Password asli pemain tidak pernah diminta atau disimpan.
- **Kesalahan umum & mentor:** membatasi akses sebelum membuat jalur manajemen baru — mentor: siapkan akses pengganti dan backup agar tidak terkunci. Membuka manajemen ke semua VLAN — mentor menjelaskan permukaan serangan.
- **Kriteria lulus:** audit keamanan lulus, akses sah tetap bekerja, dan tidak ada layanan pelanggan yang putus.
- **XP & pengulangan:** 150 XP. Variabel: perangkat Siska/Junipir/MakroTrik, VLAN manajemen, port kosong, temuan audit.

### M08-T2 — Serangan DDoS dan rate limit

- **Tujuan belajar:** mengenali lonjakan trafik abnormal, melindungi layanan sah, dan menerapkan filter/rate limit terukur.
- **Alat/aset persis:** `router-carrier` Junipir JR-MX900; `switch-carrier` Junipir JR-EX48; `server-rackmount` RackPro RP-SV2U; `modul-sfp` RackPro RP-SFP10G; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona A dashboard/grafik dan Zona C rack core.
- **Langkah pemain:** baca grafik trafik dan alert; identifikasi tujuan, protokol, dan pola sumber serangan simulasi; pisahkan trafik sah pelanggan; terapkan rate limit/filter bertahap pada JR-MX900; pantau CPU, latency, dan layanan server; longgarkan filter bila trafik sah ikut terpotong; dokumentasikan ambang dan waktu kejadian.
- **Config bebas:** ambang rate limit, daftar protokol/port yang dibatasi, dan prioritas trafik sah bebas selama layanan utama pulih.
- **Validasi:** trafik serangan turun, layanan sah mencapai target, `QOS_LIMIT` tidak terlampaui, tidak ada pemblokiran total pelanggan tanpa alasan.
- **Kesalahan umum & mentor:** memblokir semua trafik — mentor: keamanan yang mematikan layanan sendiri bukan pemulihan. Rate limit terlalu longgar — mentor meminta baca grafik dan sesuaikan bertahap.
- **Kriteria lulus:** serangan terkendali, pelanggan sah online, dan aturan filter terdokumentasi untuk dilepas setelah insiden.
- **XP & pengulangan:** 220 XP. Variabel: pola serangan, target server/pelanggan, kapasitas uplink, merek carrier, jam sibuk, pelanggan VIP.

### M08-T3 — Audit config dan perangkat tidak dikenal

- **Tujuan belajar:** menemukan perangkat/port tidak dikenal, memeriksa VLAN/NAT/DNS, dan mengisolasi risiko tanpa memutus jaringan sah.
- **Alat/aset persis:** `switch-enterprise` Siska Katalis 48G; `switch-smb` NetRoda NR-GS16P; `router-enterprise` Siska XR9000; `cable-tester` KabelPro KP-CT200; `laptop-config` TeknoKit TK-Book 14; `patch-panel` RackPro RP-PP24; `kabel-set` RackPro RP-Kabel Kit.
- **Lokasi:** Zona B/C mengikuti port dan kabel perangkat tidak dikenal.
- **Langkah pemain:** baca daftar MAC dan port aktif; cocokkan dengan dokumentasi; lacak kabel melalui patch panel; uji kabel; isolasi port mencurigakan ke VLAN karantina atau nonaktifkan; audit NAT, DNS, VLAN, dan route; pulihkan port sah; buat laporan audit.
- **Config bebas:** VLAN karantina, batas MAC, dan kebijakan port bebas selama perangkat sah tetap online.
- **Validasi:** perangkat tidak dikenal terisolasi, `VLAN_MATCH`, `NAT_REQUIRED`, `DNS_REACHABLE`, tidak ada port sah yang salah dimatikan. Perangkat penyusup fisik **belum ada modelnya** dan tampil sebagai MAC/node tidak dikenal.
- **Kesalahan umum & mentor:** langsung mencabut semua kabel — mentor: identifikasi port dengan bukti MAC dan label. Menghapus config tanpa backup — mentor meminta backup dan catatan perubahan.
- **Kriteria lulus:** risiko terisolasi, audit selesai, layanan sah pulih, dan temuan terdokumentasi.
- **XP & pengulangan:** 180 XP. Variabel: port/MAC tidak dikenal, VLAN karantina, temuan NAT/DNS/route, merek switch, jumlah port sah yang mirip.

## Modul 9 — Kapasitas dan QoS

### M09-T1 — QoS saat bandwidth jam sibuk penuh

- **Tujuan belajar:** membagi kapasitas link, memprioritaskan trafik penting, dan menghindari jaminan QoS melebihi kapasitas fisik.
- **Alat/aset persis:** `router-smb` DeLinka DL-R1750; `switch-kantor` MakroTrik CRS327-24G; `ap-kantor` MakroTrik cAP ax; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona A grafik trafik, Zona B/C perangkat, Zona F cAP ax.
- **Langkah pemain:** baca pemakaian link dan keluhan pelanggan; identifikasi trafik prioritas dan bulk; buat kelas QoS; tentukan jaminan dan batas maksimum tiap kelas; terapkan di DL-R1750; uji latency, throughput, dan packet loss; sesuaikan sampai layanan prioritas stabil.
- **Config bebas:** nama kelas, persentase/bandwidth jaminan, batas maksimum, dan urutan prioritas bebas selama total jaminan tidak melebihi kapasitas link.
- **Validasi:** `QOS_LIMIT`, latency trafik prioritas mencapai target, trafik bulk tetap mendapat sisa kapasitas, tidak ada kelas yang kelaparan total tanpa alasan.
- **Kesalahan umum & mentor:** memberi semua kelas prioritas tertinggi — mentor: jika semua prioritas, tidak ada yang benar-benar diprioritaskan. Total jaminan di atas kapasitas — mentor menunjukkan hitungan link.
- **Kriteria lulus:** layanan prioritas stabil pada jam sibuk simulasi dan pembagian bandwidth terdokumentasi.
- **XP & pengulangan:** 150 XP. Variabel: kapasitas uplink, pola trafik, router DeLinka/MakroTrik, jumlah kelas, pelanggan VIP.

### M09-T2 — Kapasitas PON/OLT penuh

- **Tujuan belajar:** menghitung pelanggan, profil bandwidth, dan kapasitas PON/uplink sebelum menambah pelanggan.
- **Alat/aset persis:** `olt-carrier` Zetia ZX-OLT32; `olt-carrier-serat` SeratRumah SR-OLT16; `server-rackmount` RackPro RP-SV2U; `modul-sfp` RackPro RP-SFP10G; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona D rack OLT dan Zona A untuk data kapasitas.
- **Langkah pemain:** baca jumlah pelanggan dan profil tiap PON; hitung beban jam sibuk; temukan PON yang mendekati batas; pilih tindakan: pindah sebagian pelanggan ke PON kosong, ubah profil, tambah uplink SFP, atau rencanakan OLT tambahan; terapkan perubahan bertahap; verifikasi redaman, latency, dan throughput.
- **Config bebas:** pembagian pelanggan antar PON, profil bandwidth, VLAN, dan ambang peringatan kapasitas bebas selama tidak melampaui kapasitas model.
- **Validasi:** `DEVICE_CAPACITY`, `QOS_LIMIT`, `FIBER_ATTENUATION`, `VLAN_MATCH`; tidak ada PON/uplink di atas batas aman task.
- **Kesalahan umum & mentor:** menambah pelanggan karena port masih kosong — mentor: port kosong belum berarti kapasitas trafik cukup. Menurunkan semua paket tanpa memberi tahu dampak — mentor meminta solusi kapasitas, bukan mengorbankan pelanggan diam-diam.
- **Kriteria lulus:** beban PON seimbang, pelanggan tetap online, dan rencana kapasitas berikutnya tercatat.
- **XP & pengulangan:** 220 XP. Variabel: OLT Zetia/SeratRumah/Nokiya/BeDeKom/Wahwei enterprise, jumlah PON, profil pelanggan, kapasitas uplink, pertumbuhan pelanggan.

### M09-T3 — Upgrade alat sesuai skala dan anggaran

- **Tujuan belajar:** memilih tier perangkat berdasarkan port, throughput, pelanggan, daya, dan anggaran; memasang serta memigrasi config.
- **Alat/aset persis:** pilihan katalog yang dibandingkan dan salah satu dipasang (router hanya core/edge NOC): `router-kantor` MakroTrik hAP ac3, `router-enterprise` Siska XR9000, `router-carrier` Junipir JR-MX900, `switch-smb` NetRoda NR-GS16P, `switch-enterprise` Siska Katalis 48G, `switch-carrier` Junipir JR-EX48, `olt-sidata` SiData CD-OLT4, `olt-fokushis` FokusHis FH-OLT4, `olt-enterprise` Wahwei MA5616T, `olt-nokiya` Nokiya NK-OLT16, `olt-bedekom` BeDeKom BD-OLT16, `ont-zetia-f663` Zetia ZX-ONT F663, `splitter-1x4` SeratPro SP-SPL4, `splitter-1x8` SeratPro SP-SPL8, `splitter-1x16` SeratPro SP-SPL16, `panel-distribusi-fiber` RackPro RP-ODF24; pendukung `rack-42u` RackPro RP-R42U, `ups-rackmount` RackPro RP-UPS3K, `ups-tower` RackPro RP-UPS6K, `pdu-rack` RackPro RP-PDU8, `genset` RackPro RP-GEN20, `modul-sfp` RackPro RP-SFP10G, `kabel-set` RackPro RP-Kabel Kit, `obeng-set` TeknoKit TK-OB12, `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona A untuk katalog/anggaran, Zona B/C/D untuk pemasangan sesuai jenis alat.
- **Langkah pemain:** baca kebutuhan pelanggan, port, throughput, PON, dan daya; bandingkan tier rumahan/kantor/enterprise/carrier; pilih alat yang cukup tanpa berlebihan; backup config lama; pasang alat dengan obeng dan kabel/SFP; migrasi config bebas pemain; uji layanan dan beban; catat biaya serta sisa anggaran.
- **Config bebas:** subnet, VLAN, route, profil, dan QoS hasil migrasi bebas selama layanan lama tetap bekerja dan kapasitas alat baru cukup.
- **Validasi:** `DEVICE_CAPACITY`, konsumsi daya tidak melebihi UPS, port/PON cukup, anggaran tidak terlampaui, layanan pulih setelah migrasi.
- **Kesalahan umum & mentor:** memilih alat rumahan untuk beban carrier — mentor menunjukkan batas pelanggan/throughput. Memilih alat termahal tanpa kebutuhan — mentor: anggaran yang habis hari ini mengurangi kemampuan upgrade berikutnya.
- **Kriteria lulus:** alat terpasang, kapasitas cukup untuk pertumbuhan task, anggaran aman, dan config termigrasi tanpa kehilangan layanan.
- **XP & pengulangan:** 250 XP. Variabel: skala perusahaan, anggaran, merek dominan, kebutuhan port/PON/throughput, daya UPS, alat lama yang diganti.

## Modul 10 — Redundansi dan insiden mayor

### M10-T1 — Failover backbone putus

- **Tujuan belajar:** menyiapkan jalur cadangan, memverifikasi route/link, dan memulihkan trafik tanpa loop.
- **Alat/aset persis:** `router-carrier` Junipir JR-MX900; `router-enterprise` Siska XR9000; `switch-carrier` Junipir JR-EX48; `switch-enterprise` Siska Katalis 48G; `modul-sfp` RackPro RP-SFP10G; `server-rackmount` RackPro RP-SV2U; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** Zona C rack core dan Zona A peta backbone.
- **Langkah pemain:** baca alert backbone utama putus; verifikasi LED/SFP dan status link; pastikan route cadangan aktif; traceroute ke server dan node pelanggan; atur QoS darurat bila kapasitas cadangan lebih kecil; pantau packet loss; setelah link utama pulih, kembalikan trafik bertahap dan cek flapping.
- **Config bebas:** subnet transit, next-hop, metrik, prioritas QoS darurat, dan ambang failover bebas selama tidak loop dan layanan prioritas lewat.
- **Validasi:** `ROUTE_NEXT_HOP`, `ROUTING_LOOP`, `QOS_LIMIT`, failover dan failback berhasil, pelanggan prioritas tetap online.
- **Kesalahan umum & mentor:** menganggap route cadangan ada karena pernah dibuat — mentor: redundansi harus diuji. Mengembalikan semua trafik sekaligus — mentor meminta failback bertahap dan pantau stabilitas.
- **Kriteria lulus:** trafik pindah ke cadangan dalam SLA, layanan prioritas pulih, dan failback tidak menimbulkan loop/flapping.
- **XP & pengulangan:** 250 XP. Variabel: link utama/cadangan, kapasitas cadangan, merek Junipir/Siska, penyebab putus, pelanggan prioritas.

### M10-T2 — Listrik padam, UPS, dan urutan nyala

- **Tujuan belajar:** menghitung beban UPS, mematikan beban tidak kritis, dan menyalakan perangkat dengan urutan core ke akses.
- **Alat/aset persis:** `ups-rackmount` RackPro RP-UPS3K; `rack-42u` RackPro RP-R42U; `server-rackmount` RackPro RP-SV2U; `router-carrier` Junipir JR-MX900; `switch-carrier` Junipir JR-EX48; `olt-carrier-serat` SeratRumah SR-OLT16; `multimeter` KabelPro KP-MM87; `obeng-set` TeknoKit TK-OB12; `laptop-config` TeknoKit TK-Book 14.
- **Lokasi:** Zona C/D rack core dan OLT, Zona A untuk status daya/suhu.
- **Langkah pemain:** baca alert listrik dan sisa baterai UPS; ukur/periksa tegangan simulasi dengan multimeter; daftar perangkat kritis dan tidak kritis; matikan beban tidak kritis; jaga router/switch core dan OLT prioritas; saat daya kembali, nyalakan core, server, OLT, lalu akses; verifikasi link, PON, dan pelanggan.
- **Config bebas:** daftar prioritas beban, ambang hemat daya, dan urutan nyala bebas selama total beban tidak melebihi UPS dan layanan kritis dipertahankan.
- **Validasi:** beban UPS tidak terlampaui, suhu ruangan aman, perangkat menyala berurutan, tidak ada lonjakan yang menjatuhkan rack, pelanggan prioritas pulih.
- **Kesalahan umum & mentor:** menyalakan semua perangkat bersamaan — mentor menjelaskan arus awal dan ketergantungan layanan. Mempertahankan server tidak kritis sampai baterai habis — mentor meminta triage daya.
- **Kriteria lulus:** layanan kritis bertahan selama padam simulasi dan pulih berurutan tanpa kerusakan config.
- **XP & pengulangan:** 250 XP. Variabel: durasi padam, sisa baterai, beban rack, OLT SeratRumah/Nokiya/BeDeKom/Zetia, suhu, shift malam. Genset `genset` RP-GEN20, PDU `pdu-rack` RP-PDU8, dan UPS tower `ups-tower` RP-UPS6K sudah ada modelnya dan dipakai fisik di Zona C/D.

### M10-T3 — Ujian insiden mayor multi-tower dan pindah perusahaan

- **Tujuan belajar:** menggabungkan diagnosis, failover, daya, fiber, wireless, keamanan, komunikasi pelanggan, dan audit dalam satu insiden mayor; variasi karier memakai topologi/merek perusahaan baru.
- **Alat/aset persis:** `router-carrier` Junipir JR-MX900; `switch-carrier` Junipir JR-EX48; `olt-nokiya` Nokiya NK-OLT16; `olt-bedekom` BeDeKom BD-OLT16; `ap-outdoor` Yunikita YK-AP Outdoor 5; `server-rackmount` RackPro RP-SV2U; `ups-rackmount` RackPro RP-UPS3K; `modul-sfp` RackPro RP-SFP10G; `optical-power-meter` SeratPro SP-OPM60; `vfl-laser` SeratPro SP-VFL30; `cable-tester` KabelPro KP-CT200; `multimeter` KabelPro KP-MM87; `laptop-config` TeknoKit TK-Book 14; `rack-42u` RackPro RP-R42U.
- **Lokasi:** seluruh Zona A–F; tower jauh, pelanggan, dan perusahaan lama tampil di peta/dashboard. Tower, antena point-to-point, dan tiang AP outdoor **belum ada modelnya**; ONT/splitter/genset sudah ada modelnya (ONT remote di dashboard).
- **Langkah pemain:** terima alert cuaca/listrik/backbone/LOS bersamaan; triage berdasarkan pelanggan dan SLA; amankan daya UPS; aktifkan failover backbone; ukur redaman OLT dan periksa SFP; periksa AP outdoor dan channel; terapkan QoS/rate limit darurat bila trafik melonjak; kirim status pelanggan melalui tiket; pulihkan layanan bertahap; audit config dan buat laporan akhir. Pada variasi pindah perusahaan, pemain mengulang pola yang sama dengan merek dominan dan topologi perusahaan baru, sedangkan XP/reputasi/gaji dasar ikut.
- **Config bebas:** subnet, VLAN, route, metrik failover, QoS, channel AP, profil PON, dan prioritas beban bebas selama seluruh simulasi konsisten dan layanan prioritas pulih.
- **Validasi:** gabungan `FIBER_ATTENUATION`, `AP_CHANNEL`, `VLAN_MATCH`, `ROUTE_NEXT_HOP`, `ROUTING_LOOP`, `QOS_LIMIT`, `DEVICE_CAPACITY`, beban UPS, SLA, dan tidak ada node sehat yang dirusak.
- **Kesalahan umum & mentor:** pada mode latihan mentor menandai tindakan tanpa bukti dan prioritas terbalik. Pada ujian promosi tidak ada mentor; penilaian memakai kecepatan, ketepatan diagnosis, config valid, dan dampak ke node lain.
- **Kriteria lulus:** layanan prioritas pulih dalam SLA mayor, penyebab utama terdokumentasi, audit selesai, nilai ujian minimal 70. Gagal tidak langsung memecat kecuali reputasi mencapai 0.
- **XP & pengulangan:** 400 XP untuk insiden mayor pertama; pengulangan mengikuti `0.7^n` minimum 20%. Variabel: kombinasi cuaca, listrik, backbone, LOS, DDoS, merek perusahaan, topologi, pelanggan VIP, shift malam, dan perusahaan tujuan pindah.

---

## Matriks pemakaian 58 aset

Matriks ini memastikan task kurikulum hanya memakai aset yang benar-benar ada di katalog. Aset yang disebut sebagai variasi berarti generator dapat mengganti merek/tier pada pengulangan atau perusahaan lain; tidak semua variasi di-spawn dalam satu ruangan.

| File aset | Merek dan model | Task utama/variasi |
|---|---|---|
| `router-rumahan` | TepiLink Pemanah AX23 | variasi router lab kecil di ruang NOC (bukan router pelanggan) |
| `router-budget` | Tendara T3R AC1200 | M01-T2 (lab NOC) |
| `router-kantor` | MakroTrik hAP ac3 | M01-T3, M02-T3, M03-T1, M04-T1, M09-T3 |
| `router-smb` | DeLinka DL-R1750 | M02-T2, M09-T1 |
| `router-enterprise` | Siska XR9000 | M03-T2, M04-T2, M04-T3, M07-T3, M08-T1, M08-T3, M09-T3, M10-T1 |
| `router-carrier` | Junipir JR-MX900 | M04-T2, M04-T3, M07-T2, M08-T2, M09-T3, M10-T1, M10-T2, M10-T3 |
| `switch-rumahan` | TepiLink SG108 | M01-T1, M02-T1, M03-T1 |
| `switch-budget` | Tendara SG5 | M01-T2 |
| `switch-kantor` | MakroTrik CRS327-24G | M01-T3, M02-T3, M03-T1, M04-T1, M06-T2, M09-T1 |
| `switch-smb` | NetRoda NR-GS16P | M02-T2, M03-T2, M05-T1, M05-T2, M08-T3, M09-T3 |
| `switch-enterprise` | Siska Katalis 48G | M03-T2, M03-T3, M04-T2, M04-T3, M05-T3, M07-T1, M07-T2, M07-T3, M08-T1, M08-T3, M09-T3, M10-T1 |
| `switch-carrier` | Junipir JR-EX48 | M03-T3, M04-T2, M04-T3, M08-T2, M09-T3, M10-T1, M10-T2, M10-T3 |
| `olt-sidata` | SiData CD-OLT4 | variasi M06-T1, M06-T3, M09-T3 |
| `olt-kecil` | Wahwei MA5604T | variasi M06-T1, M06-T3 |
| `olt-fokushis` | FokusHis FH-OLT4 | M06-T1, M09-T3 |
| `olt-esgeku` | EsGeKu HQ-OLT8 | M06-T2, variasi M06-T3 |
| `olt-visol` | Visol VS-OLT8 | variasi M06-T1, M06-T2, M06-T3 |
| `olt-smb` | Zetia ZX-OLT8 | variasi M06-T2, M06-T3 |
| `olt-kantor` | Wahwei MA5612T | M06-T3, M07-T1 |
| `olt-enterprise` | Wahwei MA5616T | M07-T3, variasi M09-T2, M09-T3 |
| `olt-carrier-serat` | SeratRumah SR-OLT16 | M09-T2, M10-T2 |
| `olt-nokiya` | Nokiya NK-OLT16 | variasi M09-T2, M09-T3, M10-T3 |
| `olt-bedekom` | BeDeKom BD-OLT16 | variasi M09-T2, M09-T3, M10-T3 |
| `olt-carrier` | Zetia ZX-OLT32 | M09-T2 |
| `ap-rumahan` | TepiLink Deko M4 | M05-T2 |
| `ap-kantor` | MakroTrik cAP ax | M02-T3, M05-T2, M09-T1 |
| `ap-smb` | Yunikita YK-AP Lite | M05-T1, M05-T2 |
| `ap-enterprise` | Siska AirAP 900 | M05-T3 |
| `ap-enterprise-aroeba` | Aroeba AB-AP635 | M05-T3 |
| `ap-outdoor` | Yunikita YK-AP Outdoor 5 | M05-T3, M10-T3 |
| `laptop-config` | TeknoKit TK-Book 14 | semua modul untuk dashboard, terminal, dan config |
| `cable-tester` | KabelPro KP-CT200 | M01-T1, M01-T2, M01-T3, M05-T1, M08-T3, M10-T3 |
| `tang-crimping` | KabelPro KP-CR45 | M01-T2 |
| `obeng-set` | TeknoKit TK-OB12 | M06-T2, M09-T3, M10-T2 |
| `optical-power-meter` | SeratPro SP-OPM60 | M06-T1, M06-T2, M06-T3, M10-T3 |
| `vfl-laser` | SeratPro SP-VFL30 | M06-T1, M06-T3, M10-T3 |
| `splicer-fiber` | SeratPro SP-FS60 | M06-T3 |
| `multimeter` | KabelPro KP-MM87 | M05-T1, M10-T2, M10-T3 |
| `rack-42u` | RackPro RP-R42U | Zona B/C/D pada task rack |
| `server-rackmount` | RackPro RP-SV2U | M01-T3, M02-T2, M02-T3, M03-T2, M04-T1, M04-T2, M04-T3, M07-T1, M07-T2, M07-T3, M08-T1, M08-T2, M09-T1, M09-T2, M10-T1, M10-T2, M10-T3 |
| `ups-rackmount` | RackPro RP-UPS3K | M07-T1, M09-T3, M10-T2, M10-T3 |
| `patch-panel` | RackPro RP-PP24 | M01-T1, M03-T1, M03-T3, M07-T3, M08-T3 |
| `modul-sfp` | RackPro RP-SFP10G | M03-T2, M04-T2, M04-T3, M06-T2, M07-T2, M08-T2, M09-T2, M09-T3, M10-T1, M10-T3 |
| `kabel-set` | RackPro RP-Kabel Kit | M01-T1, M01-T2, M02-T1, M02-T3, M03-T1, M03-T3, M04-T1, M05-T1, M05-T2, M05-T3, M06-T1, M06-T3, M08-T3, M09-T3 |
| `ont-zetia-f663` | Zetia ZX-ONT F663 | M01-T1, M02-T1, M06-T3, M09-T3 (remote, satu-satunya ONT) |
| `splitter-1x4` | SeratPro SP-SPL4 | M06-T3, M09-T3, variasi M09-T2 |
| `splitter-1x8` | SeratPro SP-SPL8 | M06-T3, variasi M09-T2 |
| `splitter-1x16` | SeratPro SP-SPL16 | M06-T3, M09-T3, variasi M10-T3 |
| `odp` | SeratPro SP-ODP16 | Zona D, M06-T3 |
| `panel-distribusi-fiber` | RackPro RP-ODF24 | Zona D, M06-T1–T3, M09-T3 |
| `meja-noc` | RackPro RP-Desk NOC | Zona A semua modul |
| `kursi-noc` | TeknoKit TK-Chair Pro | Zona A semua modul |
| `layar-dashboard` | TeknoKit TK-Wall 55 | Zona A, M01-T1, M02-T1, M07-T1 |
| `pdu-rack` | RackPro RP-PDU8 | M09-T3, M10-T2 |
| `genset` | RackPro RP-GEN20 | M09-T3, M10-T2, M10-T3 |
| `ups-tower` | RackPro RP-UPS6K | M09-T3, M10-T2 |
| `kabel-patch-terpisah` | RackPro RP-Patch 2m | M01-T1, M01-T2, mini-game cabut-pasang |
| `kabel-fiber-terpisah` | SeratPro SP-Fiber 3m | M06-T1–T3, mini-game cabut-pasang |

## Yang belum ada modelnya

Benda berikut boleh muncul sebagai node, ikon, status UI, atau kebutuhan aset berikutnya, tetapi **belum ada modelnya** di katalog 58 aset buatan dan tidak boleh ditulis seolah sudah tersedia:

- Tower, antena point-to-point, radio outdoor selain `ap-outdoor`, tiang/mount AP outdoor.
- Panel listrik, baterai UPS terpisah.
- PC/HP pelanggan, perangkat penyusup, firewall appliance khusus.
- AC, tabung pemadam, cable tray, rak alat, dudukan lab AP.
- OTDR, alat pembersih konektor khusus, dan label printer.

ONT, splitter, ODP, panel distribusi fiber, meja/kursi/layar dashboard NOC, PDU, genset, UPS tower, dan kabel interaktif terpisah **sudah ada modelnya** sejak 29 Des 2026 malam. Bila benda di atas nanti dibuat, tambahkan ke katalog aset terlebih dahulu, lalu ubah task yang memakainya dari node/UI menjadi interaksi fisik.
