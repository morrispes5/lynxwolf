# Hasil go-live M5 dan paket aset

Pengujian dilakukan 7 Desember 2026 WIB. Game produksi memakai commit `38d7416c457ce40e1ca0117a14c5a5598f8820b3`. Preview aset memakai commit `bd04cbd36f5f3b80bb66292f688b7e153aea16e4` di PR #11.

## Checklist GO_LIVE_M5

| Langkah | Hasil | Bukti |
|---|---|---|
| 1. Merge PR | Selesai | PR #9 masuk main. Base PR #10 diganti ke main, konflik diselesaikan dengan izin pemilik, seluruh perubahan asli dipertahankan, lalu squash merge setelah CI hijau. |
| 2. Izin token | Selesai | Token deploy Pages yang sudah ada mendapat Workers Scripts Edit dan D1 Edit pada akun yang sama setelah persetujuan eksplisit pemilik. |
| 3. Subdomain workers.dev | Sudah tersedia | `morrispes5.workers.dev`. |
| 4. Aktifkan API | Selesai | Repository variable `LEADERBOARD_API=on`. |
| 5. Deploy API | Selesai | [Run deploy API](https://github.com/morrispes5/lynxwolf/actions/runs/47773801948). GET `/scores?stage=1` memberi HTTP 200 dengan daftar kosong sebelum pengujian. |
| 6. Hubungkan game | Selesai | `LYNXWOLF_API_URL=https://lynxwolf-api.morrispes5.workers.dev`. Seluruh job pada [run produksi](https://github.com/morrispes5/lynxwolf/actions/runs/47774550596) berhasil. |
| 7. Kirim dari game | Selesai | Save awal kosong, stage 1 dimainkan dengan keyboard hingga CAUGHT, 8 kematian, waktu game 591550 ms. Nickname `LYNXQA` diketik lewat UI. POST memberi 201, papan menampilkan nickname berwarna amber dan pesan SENT. |
| 8. Moderasi | Selesai | [Run list](https://github.com/morrispes5/lynxwolf/actions/runs/47781749816) menampilkan LYNXQA. [Run remove](https://github.com/morrispes5/lynxwolf/actions/runs/47782020718) membersihkan skor uji, kemudian GET papan kembali kosong. |

Game tersedia di [lynxwolf.pages.dev](https://lynxwolf.pages.dev). API tersedia di [lynxwolf-api.morrispes5.workers.dev](https://lynxwolf-api.morrispes5.workers.dev/scores?stage=1).

Waktu clear mencakup jeda pengamatan selama computer use, sehingga hasil ini dipakai untuk menguji pengiriman skor. Tahap produksi diuji dengan Chrome headless dalam konteks terpisah di Windows, viewport 960 × 540, rendering SwiftShader. Tidak ada skor atau progress buatan yang disuntikkan ke save.

![Stage 1 clear](evidence/m5-stage1-clear.png)

![Skor dari UI tampil di papan sebelum dibersihkan](evidence/m5-leaderboard-sent.png)

## Aset di PR #11

Paket memiliki 30 gambar/frame visual orisinal dan 10 cue audio. Delapan file audio berasal dari halaman pembuat di OpenGameArt dengan lisensi CC0. Dua komposisi audio orisinal beserta generatornya didedikasikan CC0. Sumber dan lisensi per file ada di `assets/audio/CREDITS.md`.

Tema utama yang dipilih adalah `lynxwolf-main-theme.wav`, loop 34,29 detik pada 112 BPM. File utama diunduh setelah interaksi pemain dan dimuat terpisah dari WASM. Tema, potret kemenangan dan kilau checkpoint telah dihubungkan ke game. Strip aksi, ikon dan cue audio lainnya tersedia untuk pengembangan berikutnya.

- CI pada commit preview berhasil untuk fmt, clippy, test, API, WASM dan deploy Pages.
- Musik tidak diminta sebelum input pada smoke test. Setelah input, waktu pemutaran bergerak, loop aktif dan tidak ada page error.
- Pengaturan volume 0 menghasilkan gain musik 0. Pengaturan 7 menghasilkan gain sekitar 0,154.
- Stage 1 preview dimainkan melewati gap dan spike dengan 0 kematian hingga checkpoint. Empat-frame kilau tampil saat menyentuh bendera, dengan 40 piksel warna highlight pada screenshot terpilih.
- Potret layar menang tersedia di kode dan lolos build. Layar menang versi PR #11 belum diuji lewat clear stage 10 pada sesi ini.
- Sepuluh file audio tersedia di repo. Hanya tema utama yang dihubungkan untuk pemutaran dalam game.

![Kilau checkpoint pada preview](evidence/m5-assets-checkpoint.png)

Preview berada di [c49f69fd.lynxwolf.pages.dev](https://c49f69fd.lynxwolf.pages.dev). PR aset masih draft untuk pemeriksaan visual pemilik dan Claude Code.

## Review kode

Enam temuan statis beserta lokasi dan usulan perbaikan ada di [m5-code-review.md](m5-code-review.md). Prioritas tertinggi adalah perhitungan batas global penulisan leaderboard. Temuan lain mencakup konsistensi moderasi, normalisasi nickname, urutan respons fetch, input nickname dan rute smoke test. Perbaikan temuan tersebut belum menjadi bagian dari PR aset.
