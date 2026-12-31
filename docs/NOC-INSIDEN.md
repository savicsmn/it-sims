# IT SIMS — Insiden dan Task Harian NOC

Task berulang tiap hari/shift, variabel berubah: IP, VLAN, tower, pelanggan, penyebab, alat. XP mengecil pada pengulangan task sama. Config bebas, dinilai logika jaringan.

## Junior NOC
- Monitor dashboard, catat alert, buat tiket
- Ping dan traceroute pelanggan putus
- ONT pelanggan hang/LOS, restart dan diagnosis jarak jauh dari NOC
- AP offline, cek PoE dan kabel
- DNS salah, pelanggan bisa ping IP tapi tidak bisa buka web
- Kabel LAN longgar, LED mati
- Eskalasi insiden berat ke engineer dengan catatan diagnosis

## NOC Engineer
- OLT LOS merah, cek redaman fiber dan konektor
- VLAN salah, pelanggan masuk jaringan yang keliru
- IP bentrok dua perangkat
- Gateway di luar subnet
- Bandwidth penuh jam sibuk, atur QoS
- SFP rusak, ganti modul dan cek link
- Latency tinggi, cari hop bermasalah
- DHCP pool habis, pelanggan tidak dapat IP
- Channel AP bertabrakan, pindah channel dan daya

## Senior NOC
- Backbone putus, failover ke jalur cadangan
- Routing loop, trafik muter
- DDoS, filter trafik dan rate limit
- Listrik padam, pindah UPS dan genset, hemat daya
- Cuaca buruk, link tower beruntun turun
- Kapasitas OLT penuh, rencanakan PON baru
- Penarikan jalur baru pelanggan korporat

## Kepala NOC
- Insiden mayor multi-tower
- Audit config seluruh jaringan
- Anggaran upgrade alat, pilih model sesuai skala
- Jadwal shift dan pembagian insiden
- Pindah perusahaan: negosiasi gaji, reputasi ikut, topologi baru

## Task harian rutin
- Cek dashboard awal shift, rekap akhir shift
- Backup config perangkat
- Cek suhu ruangan, UPS, stok SFP dan kabel
- Update dokumentasi topologi dan IP
- Latihan sandbox dan glosarium untuk XP edukasi

- Splitter PLC 1:4/1:8/1:16 memakai insertion loss nominal game 7,2/10,5/13,8 dB; nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti, rentang antarprodusen/grade/konektor kira-kira 1:4 6,8–7,4 dB, 1:8 10,0–10,7 dB, 1:16 13,2–14,0 dB.
- ONT aktif hanya satu: Zetia ZX-ONT F663 (`ont-zetia-f663`), referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia, ditangani remote dari NOC.
