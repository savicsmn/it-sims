# assets/audio

Suara efek saja, tanpa musik (M7). Efek disintesis deterministik di
`src/audio/mod.rs` menjadi WAV PCM16 mono 22.050 Hz di memori saat startup
(klik, konfirmasi, kembali, alert, sukses, gagal, config ok/error, XP,
simpan), jadi folder ini tidak berisi file audio dan tidak menambah ukuran
APK. Volume mengikuti pengaturan lewat GlobalVolume.
