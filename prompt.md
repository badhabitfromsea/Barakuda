TUGAS UTAMA

Bangun aplikasi desktop bernama "BARAKUDA" menggunakan Rust di Visual Studio Code.

LOKASI PROYEK

Gunakan workspace/folder berikut sebagai direktori root proyek:
d:\Programs\Antigravity Projects\Project barakuda
repositori project barakuda di github BadHabitFromSea

TUJUAN APLIKASI

BARAKUDA adalah aplikasi desktop untuk:

1. Melihat simulasi fisika 3D.
2. Membuat simulasi fisika secara interaktif.
3. Mengubah parameter, objek, dan fenomena fisika dalam simulasi.
4. Menjalankan ulang simulasi, menjeda simulasi, dan mengubah kecepatan waktu.

RUANG LINGKUP TEKNIS

- Gunakan Rust sebagai bahasa utama.
- Bangun aplikasi desktop lintas platform bila memungkinkan.
- Gunakan engine rendering 3D yang sesuai dengan ekosistem Rust.
- Gunakan engine fisika yang mendukung gaya, tumbukan, gravitasi, dan skala waktu.
- Sediakan arsitektur yang dapat diperluas agar model fisika tambahan dapat ditambahkan kemudian.

FUNGSI WAJIB

1. Scene 3D
   - Tampilkan objek dalam ruang tiga dimensi.
   - Sediakan orbit camera, zoom, dan pan.
   - Tampilkan grid dan sumbu koordinat.
   - Gunakan pencahayaan dan bayangan agar objek mudah dibaca.

2. Simulasi
   - Sediakan kontrol Play, Pause, Reset, dan perubahan kecepatan simulasi.
   - Terapkan perubahan parameter pada objek dan lingkungan secara real-time atau setelah simulasi diulang.
   - Terapkan hukum fisika secara konsisten, termasuk gravitasi, kecepatan, percepatan, gaya, massa, tumbukan, gesekan, dan momentum.

3. Kustomisasi
   - Pengguna dapat menambah, menghapus, dan mengubah objek.
   - Pengguna dapat mengubah nama, bentuk, ukuran, posisi, massa, kecepatan, gaya, warna, gesekan, dan sifat tumbukan objek.
   - Pengguna dapat mengubah parameter lingkungan, khususnya gravitasi.
   - Pengguna dapat menyimpan dan membuka konfigurasi simulasi.

4. Pengalaman Pengguna
   - Gunakan tampilan desktop yang bersih, rapi, dan responsif.
   - Gunakan gaya Neo-Brutalism dengan:
     - Warna cerah dan kontras tinggi.
     - Tipografi tebal.
     - Garis tepi hitam pekat.
     - Hard drop shadow tanpa blur.
     - Bentuk panel dan kontrol yang jelas serta mudah dikenali.

BATASAN IMPLEMENTASI

- Karena cakupan semua teori dan hukum fisika sangat luas, implementasikan fondasi fisika dasar terlebih dahulu.
- Tambahkan modul atau plugin terpisah untuk fenomena fisika lanjutan.
- Jangan menyatakan bahwa semua hukum fisika telah didukung jika implementasinya belum tersedia.
- Jangan menyalin atau memasukkan aset berlisensi secara tidak sah.

URUTAN PEMBUATAN

1. Analisis dependensi Rust yang dibutuhkan.
2. Buat konfigurasi proyek dan struktur folder.
3. Implementasikan kerangka aplikasi desktop.
4. Implementasikan scene 3D dan kamera.
5. Implementasikan engine fisika dasar.
6. Implementasikan panel kustomisasi objek dan lingkungan.
7. Implementasikan penyimpanan dan pemuatan konfigurasi.
8. Jalankan build dan uji fitur utama.

KRITERIA SELESAI

- Proyek dapat dibuka dan dibangun melalui VS Code.
- Proyek dapat dijalankan sebagai aplikasi desktop tanpa error kritis.
- Pengguna dapat membuat minimal satu objek dan menjalankan simulasi 3D.
- Pengguna dapat mengubah parameter objek atau lingkungan dan melihat hasilnya.
- Pengguna dapat menjeda, melanjutkan, mereset, dan mengubah kecepatan simulasi.
- Tampilan mengikuti karakter Neo-Brutalism dengan kontras tinggi dan border tegas.
- Konfigurasi simulasi dapat disimpan dan dibuka kembali.
