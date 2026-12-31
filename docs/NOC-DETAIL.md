# IT SIMS — Mode NOC Detail

## Peran dan progresi
- Junior NOC: monitor layar, terima alert, ping/traceroute, eskalasi, colok ulang kabel, restart perangkat
- NOC Engineer: config IP/gateway/DNS/VLAN/routing/bandwidth, ganti SFP, atur OLT dan AP, tangani LOS dan latency
- Senior NOC: backbone, failover, filter DDoS, perencanaan kapasitas, penarikan jalur baru
- Kepala NOC: keputusan besar, anggaran alat, jadwal shift, insiden mayor

## Satu shift
1. Masuk ruang NOC, cek dashboard: tower, backbone, server, trafik pelanggan, UPS, suhu ruangan
2. Alert masuk bertahap, prioritas dari ringan ke mayor, ada timer SLA
3. Diagnosis: peta jaringan, ping, traceroute, log, grafik trafik, status LED perangkat
4. Tindakan: jalan orang pertama ke rack, mini-game tangan (fiber, SFP, kabel, PSU), lalu config nyata dengan validasi dan penjelasan edukasi
5. Verifikasi: trafik pulih, pelanggan online lagi, tutup tiket
6. Pulang: rekap shift, gaji, reputasi, promosi atau peringatan

## Insiden per level
- Junior: link pelanggan putus, ONT pelanggan hang/LOS (remote dari NOC), AP offline, kabel longgar, DNS salah
- Engineer: OLT LOS merah, VLAN salah, IP bentrok, bandwidth penuh, SFP rusak, latency tinggi
- Senior: backbone putus, failover gagal, DDoS, listrik padam pindah UPS, cuaca buruk link beruntun
- Kepala: insiden mayor multi-tower, kapasitas penuh, penarikan jalur baru, upgrade alat dari anggaran

## Config nyata dan edukasi
- IP, subnet, gateway, DNS dengan validasi dan penjelasan kenapa salah
- VLAN, trunk/access, routing statis, NAT, DHCP pool
- Bandwidth pelanggan, QoS, prioritas trafik
- OLT: PON, profil pelanggan, redaman fiber
- AP: SSID, channel, daya pancar, roaming
- Pemilihan alat sesuai skala dan tier: rumahan TepiLink/Tendara/SiData, kantor/SMB MakroTrik/DeLinka/NetRoda/Yunikita/FokusHis/EsGeKu/Visol, enterprise Siska/Aroeba, carrier/ISP Junipir/Zetia/SeratRumah/Nokiya/BeDeKom/Wahwei; alat kerja KabelPro/SeratPro/TeknoKit, pendukung RackPro. Total aset 58 model detail; router hanya core/edge di ruang NOC, sisi pelanggan ONT remote, splitter membagi PON OLT ke banyak ONT untuk task redaman/kapasitas

## Variasi biar tidak bosan
- Cuaca buruk, listrik padam, shift malam, pelanggan VIP, penarikan jalur baru, upgrade alat, audit config
- Alert visual di peta dan LED perangkat, bukan cuma teks
- Reputasi habis bisa dipecat, gaji naik tiap promosi buat upgrade alat

## Edukasi menuju NOC expert, config bebas bukan template

- Config bebas sesuka pemain: IP tidak wajib 192.168.1.1, pemain memilih subnet, gateway, DNS, VLAN ID, pool DHCP, routing sendiri. Game menilai benar atau salah dari logika jaringan, bukan mencocokkan satu jawaban template.
- Validasi nyata: IP bentrok, subnet tumpang tindih, gateway di luar subnet, DNS tidak terjangkau, VLAN tidak konsisten antar switch, routing loop, NAT salah, redaman fiber terlalu tinggi, channel AP bertabrakan.
- Penjelasan tiap kesalahan: kenapa gagal, gejala yang muncul, cara memperbaikinya, seperti mentor NOC.
- Kurikulum bertahap: dasar IP dan subnetting, switching dan VLAN, routing dan NAT, DHCP/DNS, wireless dan channel, fiber dan OLT/GPON, monitoring dan log, keamanan dasar dan DDoS, failover dan redundansi, kapasitas dan QoS, troubleshooting sistematis OSI layer 1 sampai 7.
- Latihan bebas: sandbox config tanpa timer, coba subnet dan topologi sendiri, game mensimulasikan hasil ping/traceroute/trafik.
- Ujian promosi: skenario insiden tanpa panduan, dinilai dari kecepatan, ketepatan diagnosis, dan config yang valid, bukan hafalan template.
- Glosarium dan catatan belajar dua bahasa, bisa dibuka kapan saja saat shift.
- Progresi XP: mengerjakan task dapat XP, naik tingkat lumayan lama dan terasa sulit; promosi butuh XP cukup plus lulus ujian promosi, bukan cepat naik
- XP lama dan sulit berlaku di semua tingkat, bukan cuma junior: Engineer, Senior, dan Kepala NOC juga butuh XP banyak dari task sulit sebelum promosi atau membuka tanggung jawab baru
- Task berulang tiap hari/shift dengan variabel berubah (IP, VLAN, tower, penyebab), XP mengecil pada pengulangan task yang sama
- Fitur pindah perusahaan: resign, melamar, wawancara, gaji/reputasi/XP ikut, topologi dan alat perusahaan baru berbeda, perusahaan lama bisa jadi kompetitor
- Keputusan pengguna 29 Des 2026: NOC di ruangan saja, pelanggan jarak jauh

- Splitter PLC 1:4/1:8/1:16 memakai insertion loss nominal game 7,2/10,5/13,8 dB; nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti, rentang antarprodusen/grade/konektor kira-kira 1:4 6,8–7,4 dB, 1:8 10,0–10,7 dB, 1:16 13,2–14,0 dB.
- ONT aktif hanya satu: Zetia ZX-ONT F663 (`ont-zetia-f663`), referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia, ditangani remote dari NOC.
