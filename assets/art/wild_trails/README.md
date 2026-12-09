# Wild Trails

![Enam skin serigala, contoh latar komposit, dan urutan partikel](preview.png)

Paket opsional untuk Lynxwolf. Setiap tema memiliki tiga sheet dalam format asli parser Bevy proyek.

| Tema | Bulu dan tanda | Lingkungan | Partikel |
| --- | --- | --- | --- |
| bracken | Hijau lumut, sapuan tembaga | Hutan cemara | Kunang-kunang |
| cinder | Merah bata, belang bara | Tebing vulkanik | Percikan api |
| glacier | Biru es, bintik pirus | Puncak kristal | Salju |
| orchid | Ungu anggrek, tutul mint | Hutan jamur | Kelopak |
| dune | Pasir keemasan, garis toska | Pilar batu senja | Pusaran pasir |
| tempest | Abu kebiruan, belang lembayung | Cemara malam | Kilat kecil |

## Pemakaian di Bevy

- **Skin** — Daftarkan `<tema>.pix` di `src/art/mod.rs` dengan namespace unik, misalnya `bracken`. Pilih nama lokal `idle_0/1`, `run_0/1`, `jump`, atau `fall` sesuai hasil `wolf_frame`. Untuk gigitan gunakan `chomp_0` sampai `chomp_3` pada interval 65 ms. Semua frame 20 × 18 menghadap kanan dan mengikuti pose serta pivot skin asli.
- **Latar** — Setiap `<tema>_landscape.pix` berisi tiga gambar 160 × 80. Tumpuk `sky`, `ridge`, lalu `grove` dari belakang ke depan. Untuk parallax, gunakan langit statis dan gerakkan dua lapisan transparan dengan kecepatan berbeda. Ulangi lapisan horizontal sesuai lebar kamera.
- **Partikel** — Setiap `<tema>_motes.pix` memuat enam frame transparan 18 × 18, dari `mote_0` sampai `mote_5`. Coba 90 ms/frame untuk loop ambient, atau putar sekali saat checkpoint aktif. Tempatkan di luar siluet jebakan agar bahaya tetap terbaca.

Gunakan nearest-neighbor dan pembesaran bilangan bulat. Skin diadaptasi dari pose asli repository. Latar dan partikel dibuat untuk paket ini.
