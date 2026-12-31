# IT SIMS — Kurikulum Edukasi NOC Expert

Prinsip: config bebas bukan template, dinilai logika jaringan, kesalahan dijelaskan seperti mentor, latihan sandbox, ujian promosi tanpa panduan, XP lama sulit semua tingkat.

## Modul 1 Dasar jaringan
OSI 1-7, kabel, port, LED, topologi, ping, traceroute, log. Lulus: diagnosis link putus dari gejala.

## Modul 2 IP dan subnetting
IP, subnet mask, CIDR, gateway, DNS, DHCP pool, IP bentrok, subnet tumpang tindih. Latihan bebas memilih subnet sendiri.

## Modul 3 Switching dan VLAN
VLAN, trunk/access, STP dasar, loop, broadcast storm, port security.

## Modul 4 Routing dan NAT
Routing statis, default route, NAT, port forwarding, routing loop, failover dasar.

## Modul 5 Wireless
SSID, channel 2,4/5 GHz, daya pancar, roaming, interferensi, PoE AP.

## Modul 6 Fiber dan OLT/GPON
Redaman, konektor SC/APC, SFP, PON, profil pelanggan, LOS, optical power meter, VFL, splicing. Splitter PLC 1:4/1:8/1:16 memakai insertion loss nominal game 7,2/10,5/13,8 dB; nilai itu tipikal/maksimum datasheet dunia nyata, bukan konstanta pasti, rentang antarprodusen/grade/konektor kira-kira 1:4 6,8–7,4 dB, 1:8 10,0–10,7 dB, 1:16 13,2–14,0 dB. ONT aktif hanya satu: Zetia ZX-ONT F663 (`ont-zetia-f663`), referensi kelas ONT dunia nyata F663 yang umumnya GPON 1GE+3FE dan WiFi 2,4 GHz dua antena; varian POTS/USB/konektor berbeda antar revisi, merek/logo game tetap plesetan Zetia, ditangani remote dari NOC.

## Modul 7 Monitoring dan troubleshooting
Dashboard, grafik trafik, SLA, alert prioritas, dokumentasi insiden, eskalasi, metode OSI sistematis.

## Modul 8 Keamanan dan DDoS
Password dan akses, firewall dasar, rate limit, filter DDoS, audit config.

## Modul 9 Kapasitas dan QoS
Bandwidth, QoS, prioritas trafik, perencanaan PON dan backbone, upgrade alat sesuai tier.

## Modul 10 Redundansi dan insiden mayor
Failover, UPS/genset, cuaca buruk, multi-tower, komunikasi pelanggan, pindah perusahaan.

## Penilaian
- Tiap modul: teori singkat dua bahasa, latihan terbimbing, sandbox bebas, ujian skenario
- Promosi: XP cukup plus ujian insiden tanpa panduan
- Glosarium dibuka kapan saja saat shift
