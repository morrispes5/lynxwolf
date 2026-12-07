# Lynxwolf · Paket ekspresi dan interaksi

Empat potret 64 × 64, enam ikon 16 × 16, dua animasi karakter, dan tiga efek sekali putar. Semua gambar digambar untuk Lynxwolf. SVG dan PNG memakai warna yang sama dengan lembar teks `.pix`. Semua ilustrasi memiliki latar transparan. Lihat `preview.png` untuk perbandingan siluet dan urutan frame.

| Sheet | Key dalam Art | Pemakaian |
| --- | --- | --- |
| portraits.pix | portraits/wolf, portraits/wolf_clear | Wajah si serigala saat memilih stage dan sewaktu menang. |
| portraits.pix | portraits/sheep, portraits/sheep_smirk | Domba tampak tenang, lalu menyeringai saat tipuannya terungkap. |
| icons.pix | icons/checkpoint, icons/warning, icons/retry, icons/audio, icons/mute, icons/trophy | Status bendera, bahaya, coba lagi, volume aktif/mati, dan stage clear. Pertahankan label teks tombol. |
| actions.pix | actions/wolf_chomp_0…3 | 20 × 18, gigitan serigala, empat frame masing-masing 65 ms. |
| actions.pix | actions/sheep_bleat_0…3 | 14 × 10, domba mengembik, empat frame masing-masing 90 ms. |
| effects.pix | effects/landing_0…3 | 24 × 24, debu saat mendarat, 50 ms/frame. |
| effects.pix | effects/checkpoint_0…3 | 24 × 24, kilau saat mengaktifkan bendera asli, 75 ms/frame. |
| effects.pix | effects/chomp_0…3 | 24 × 24, aksen gigitan ketika menangkap domba, 55 ms/frame. |

## Integrasi Bevy

Layar menang menampilkan `portraits/wolf_clear` dan `portraits/sheep_smirk` di samping statistik. Menyentuh checkpoint asli untuk pertama kalinya memutar empat frame kilau selama 300 ms. Kedua lembar tersebut dimuat oleh `src/art/mod.rs`.

Ikon, aksi karakter, dan efek debu/gigitan tersedia untuk iterasi berikutnya. Daftarkan sheet yang diperlukan ke `SHEETS` di `src/art/mod.rs` dan tambahkan key yang digunakan ke `used_keys()`. Untuk aksi karakter, mainkan dari peristiwa gameplay dan beri prioritas terhadap idle/run sampai frame terakhir berakhir. PNG strip disusun dari kiri ke kanan tanpa padding. Pertahankan sampling nearest serta skala bulat. Gambar karakter menghadap kanan.

## Asal aset

Geometri, palet tambahan, pose, dan animasi disusun khusus untuk game ini. Tidak ada gambar atau font pihak ketiga yang ditanam dalam file aset runtime. File pratinjau menggunakan font sistem untuk label.
