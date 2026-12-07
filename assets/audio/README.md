# Lynxwolf audio pack

Paket berisi **10 cue yang dapat diputar**; rincian creator, halaman lisensi dan dedikasi komposisi orisinal ada di [CREDITS.md](CREDITS.md): delapan unduhan CC0 dari halaman file resmi OpenGameArt.org dan dua komposisi orisinal. Semua file ada di folder ini; cue eksternal tidak dimasukkan ke build game. Tema utama game hanya disalin ke `assets/audio/` dan diambil terpisah setelah input pertama agar tidak memperbesar payload WASM.

## Cue siap pakai

| File | Sumber / lisensi | Catatan pemakaian |
|---|---|---|
| `lynxwolf-main-theme.wav` | Komposisi orisinal untuk Lynxwolf, CC0 1.0 / public domain | Pilihan utama; gelap, lincah, sedikit usil; loop 34,29 dtk, 112 BPM. |
| `lynxwolf-clear-sting.wav` | Komposisi orisinal untuk Lynxwolf, CC0 1.0 / public domain | Jingle clear/rahasia 2,8 dtk. |
| `platformer_0.ogg` | [Overworld Theme](https://opengameart.org/content/overworld-theme-0), Louswan, CC0 | Loop platformer 8-bit ceria, alternatif untuk stage. |
| `invincible.ogg` | [Invincibility [Loop]](https://opengameart.org/content/invincibility-loop), Zane Little Music, CC0 | Power-up pendek dan hiperaktif. |
| `jungled.mp3` | [Intro Start Game Loop](https://opengameart.org/content/intro-start-game-loop), Tozan, CC0 | Cue intro yang singkat. |
| `justintime_0.mp3` | [Justin Time](https://opengameart.org/content/justin-time), iamoneabe, CC0 | Loop VGM platformer. |
| `blackout_3mzut0qtwao.mp3` | [Blackout](https://opengameart.org/content/blackout), SkyleTheFrench, CC0 | Ambient malam/misteri. |
| `dark-forest-theme.mp3` | [Dark Forest Theme](https://opengameart.org/content/dark-forest-theme), cynicmusic, CC0 | Gitar dan strings dengan suasana hutan gelap. Kredit opsional sesuai halaman sumber. |
| `forbidden-space-loop.ogg` | [Forbidden Space](https://opengameart.org/content/forbidden-space), SkyleTheFrench, CC0 | Piano gelap/nostalgik; loop tersedia. |
| `jester-eerie.wav` | [Jester](https://opengameart.org/content/jester-0), Sen, CC0 | Loop eerie 90 BPM, cocok untuk jebakan/domba usil. |

Halaman sumber OGA mencantumkan CC0 untuk masing-masing unduhan. Tautan mengarah ke halaman pembuat tempat status lisensi dan lampiran resmi terlihat. Nama file lokal disederhanakan bila perlu. `jester-eerie.wav` di-re-encode dari float WAV ke PCM16 little-endian agar kompatibilitas pemutar lebih luas; audio tidak dipotong atau diubah selain konversi sample format.

## Implementasi game

`work/assets-m5/index.html` menautkan satu file utama via `copy-file`. Browser mengunduh dan mulai memutarnya pada input pertama (patuh kebijakan autoplay); `preload="none"` menunda fetch sampai pemain mulai. Track di-loop. Volume musik mengikuti pengaturan volume pemain dengan gain maksimum 0,22. Cue pilihan lain tetap berada di folder paket ini untuk playtest/pemilihan berikutnya dan tidak menambah beban load game.

## Verifikasi lokal

- Tema utama: WAV PCM, mono, 16-bit, 44.1 kHz, 1,512,000 frame = 34,29 dtk; ukuran 3,024,044 byte; peak 20,315/32,767, jadi tidak clipping.
- Sting: WAV PCM, mono, 16-bit, 22.05 kHz, 2,8 dtk. Jester: WAV PCM stereo, 16-bit, 48 kHz, 11,61 dtk (float WAV sumber dikonversi encoding saja).
- MP3/OGG eksternal diunduh langsung dari lampiran `opengameart.org/sites/default/files/` yang ditautkan tiap halaman sumber; file signatures dikenali (`ID3`/frame MP3, `OggS`, atau RIFF/WAVE). Ukuran lokal: 0,4–4,8 MB per track.
- Tidak ada klaim bahwa candidate yang tidak ada di tabel tersedia secara lokal. Paket mempunyai tepat 10 file audio cue.

Generator tema dan jingle orisinal disertakan sebagai resep reproducible. Tidak memakai sampel pihak ketiga.
