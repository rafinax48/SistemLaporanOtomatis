---
name: humanize-laprak
description: Humanize, rewrite, and refine university engineering lab reports (Laporan Praktikum Informatika) into natural, authentic student writing that removes robotic AI slop, clichés, and artificial filler while strictly preserving academic rigor, technical accuracy, and document layout formatting.
metadata:
  author: Antigravity
  version: 1.0.0
  category: academic-engineering
---

# Humanize Laprak: Panduan Refactoring Laporan Praktikum Anti-AI Slop

Skill ini digunakan untuk mengubah, memperbaiki, dan memoles draf teks laporan praktikum mahasiswa Teknik Informatika agar **terdengar natural seperti ditulis oleh mahasiswa cerdas yang benar-benar melakukan praktikum**, bukan teks kaku berbunga-bunga hasil generate AI, dengan **tetap mempertahankan 100% kerapian struktur, hierarki level, dan format dokumen resmi**.

---

## 1. Kapan Mengaktifkan Skill Ini
- Saat pengguna meminta merewrite atau menulis teks pembahasan screenshot, analisis praktikum, ulasan 5 pilar, atau jawaban pretest/posttest.
- Saat teks yang dihasilkan AI terasa klise, bertele-tele (*pompous*), terlalu memuji perangkat lunak, atau tidak menyebut fakta teknis konkret.
- Saat ingin memastikan hasil laporan lolos uji detektor AI dan tidak memicu kecurigaan dosen atau asisten praktikum (asprak).

---

## 2. Daftar Hitam Frasa & Ciri Khas "AI Slop" (WAJIB DIBUANG)

| Ciri Khas AI Robotik (DILARANG ❌) | Alasan Dilarang | Pengganti Natural Mahasiswa (WAJIB ✅) |
|---|---|---|
| *"Secara komprehensif...", "Menyelami keindahan...", "Eksplorasi mendalam..."* | Terlalu puitis, tidak teknis | Langsung sebut nama modul/fungsi: *"Pengujian berfokus pada fungsi `search()`..."* |
| *"Membuktikan keandalan yang luar biasa dari perangkat lunak..."* | Menjilat vendor/tools | Faktual: *"Program berhasil dikompilasi tanpa pesan peringatan (warning) pada compiler MinGW GCC..."* |
| *"Dalam era digital yang berkembang pesat saat ini..."* | Basa-basi AI klasik | Hapus total. Mulai langsung dari tujuan teknis instruksi praktikum. |
| *"Sebagai kesimpulan yang tidak dapat dipungkiri..."* | Frasa klise chatbot | Gunakan: *"Berdasarkan hasil pengujian terhadap data kasus uji..."* |
| *"Praktikum ini sangat bermanfaat dan membuka wawasan saya..."* | Klise formalitas kosong | Jelaskan konsep spesifik: *"Praktikum ini memberikan pemahaman mengenai perbedaan kompleksitas waktu $O(n^2)$ dan $O(n \log n)$..."* |
| *"Kendala: Tidak ada kendala berarti karena semua berjalan lancar..."* | Sangat mencurigakan bagi asprak | Sebutkan kendala mahasiswa asli: typo sintaks, dependency path, port bentrok, tipe data integer overflow, bug loop indexing. |
| Semua paragraf diawali *"Berdasarkan..."* atau *"Hal ini..."* | Pola kalimat repetitif AI | Variasikan struktur kalimat: gunakan kalimat aktif, klausa sebab-akibat, atau subjek teknis langsung. |

---

## 3. Prinsip Penulisan Mahasiswa Asli (Human Engineering Style)

### Prinsip 1: Berpijak pada Fakta Konkret (Anchor on Concrete Artifacts)
Mahasiswa yang benar-benar praktikum selalu menyebutkan apa yang terlihat di matanya:
- **Nama variabel & fungsi:** misal `vector<int> data`, `void hitungGaji()`, `useEffect()`, `bpy.ops.mesh.primitive_cube_add()`.
- **Nilai input & output terminal:** misal masukan `10`, pesan luaran `Process returned 0 (0x0)`, nilai hash SHA-256 `e3b0c442...`.
- **Elemen GUI & Tombol:** panel *Inspector*, mode *Edit Mode*, shortcut keyboard `Ctrl + R`, tombol *Execute Query*.
- **Pesan status / error:** `200 OK`, `SyntaxError: unexpected EOF`, `NullPointerException`.

### Prinsip 2: Variasi Nada & Panjang Kalimat
- Jangan membuat setiap kalimat sama panjang (15–20 kata). 
- Kombinasikan kalimat fakta pendek: *"Kompilasi berhasil dilakukan."* dengan kalimat analitis bertingkat: *"Meskipun struktur perulangan telah didefinisikan dengan benar, pembaruan nilai variabel pencacah di dalam blok `while` sempat terlewat sehingga program memasuki kondisi infinite loop."*

### Prinsip 3: Nada Objektif & Rendah Hati (Humble & Objective)
- Hindari nada seperti artikel pemasaran atau artikel motivasi.
- Tulis layaknya laporan laboratorium ilmiah: jelas, dingin, analitis, dan berfokus pada mekanisme komputasi.

---

## 4. Standar Format Dokumen & Struktur Level

Saat merewrite teks, jangan pernah mengubah struktur hierarki dokumen berikut:

### Level 1: Bab Utama (Indent 0 cm, Calibri 11 Bold)
- `I. Pre Test`
- `II. Hasil Praktikum`
- `III. Post Test`

### Level 2: Sub-bab (Indent 0.5 cm, Calibri 11 Bold)
- `A. Alat dan Bahan`
- `B. Langkah Kerja`
- `C. Implementasi Kode Program`
- `D. Implementasi Screenshot`
- `E. Analisis Praktikum`
- `F. Ulasan Praktikum`

### Level 3: Isi Konten & Aturan Spasi
- **Poin Bullet Alat & Bahan / Langkah Kerja:** Awali tanda hubung `- ` dengan indentasi `1.0 cm` (hanging `-0.4 cm`). Jangan memecah sub-modul yang memuat tanda koma ke baris baru.
- **Tabel Kode Program:** Tetap berada pada blok tabel khusus dengan lebar `14.0 cm` dan indentasi kiri `0.5 cm`, font `Courier New 10pt`.
- **Caption Gambar:** Rata tengah (*center*), italic 10pt: `Gambar 2.1: [Judul Ringkas Gambar]`.
- **Paragraf Pembahasan & Analisis:** Ditulis dalam format justified, indentasi kiri `0.5 cm`, baris pertama masuk (*first line indent*) `0.75 cm`. Setiap paragraf diakhiri `\n\n` (paragraf terpisah), bukan soft line break, untuk mencegah bug perataan spasi kata yang meregang.

---

## 5. Pola Standar Setiap Bagian Laporan

### A. Pembahasan Screenshot (Bagian D / C)
Struktur pembahasan tiap tangkapan layar wajib terdiri dari 2 paragraf:
1. **Paragraf 1 (Alur & Antarmuka):** Menguraikan tampilan jendela/antarmuka yang sedang aktif, aksi yang dilakukan (mengklik tombol, menjalankan perintah terminal, menginput nilai), dan komponen sistem yang terlibat.
2. **Paragraf 2 (Luaran Terminal & Verifikasi):** Menguraikan teks luaran spesifik pada konsol/terminal, kode status, atau perubahan visual pada objek, serta pembuktian bahwa hasil tersebut telah memenuhi logika algoritma yang diharapkan.

### B. Analisis Praktikum (Bagian E)
Wajib membedah 3 aspek teknis:
1. **Arsitektur & Logika Algoritma:** Bagaimana alur data mengalir dari masukan hingga keluaran, kompleksitas algoritma, serta pemilihan struktur data.
2. **Modularitas & Eksekusi Fungsi:** Peran masing-masing fungsi, parameter yang dilewatkan (*pass by value / pass by reference*), dan penanganan kondisi batas (*edge cases*).
3. **Komparasi Teori vs Implementasi:** Apakah hasil eksekusi sesuai dengan teori pada modul, serta implikasi performa dari kode yang diuji.

### C. Ulasan Praktikum (Bagian F) - Format Wajib 5 Pilar
Tulis secara jujur dari sudut pandang mahasiswa:
- `1. Pembelajaran:` Konsep teoritis dan praktis yang benar-benar dipahami setelah menjalankan instruksi modul.
- `2. Kendala:` Masalah teknis nyata yang dihadapi (kesalahan sintaks, modul belum terinstall, port database terpakai proses lain, salah ketik path file).
- `3. Solusi:` Langkah konkret untuk mengatasi kendala tersebut (memeriksa dokumentasi, menambahkan flags saat kompilasi, menginstall dependensi via terminal).
- `4. Hasil:` Bukti bahwa modul atau program akhirnya berhasil berjalan dan menghasilkan luaran yang valid.
- `5. Temuan:` Wawasan efisiensi, trik coding, atau *best practice* yang ditemukan saat praktikum berlangsung.

---

## 6. Contoh Perbandingan: Sebelum (AI Slop) vs Sesudah (Humanized)

### Contoh 1: Pembahasan Screenshot Terminal
❌ **Sebelum (Gaya Robot AI):**
> *"Gambar 2.1 secara komprehensif mengilustrasikan keberhasilan luar biasa dari eksekusi algoritma sorting pada jendela konsol terminal. Terlihat jelas bahwa peranti lunak bekerja dengan harmonis dalam memproses data masukan hingga menghasilkan keluaran yang sempurna. Hal ini membuktikan efektivitas sistem dalam memenuhi tuntutan praktikum era modern."*

✅ **Sesudah (Gaya Mahasiswa Asli):**
> *"Tangkapan layar pada Gambar 2.1 memperlihatkan hasil eksekusi program `selection_sort.cpp` melalui terminal Visual Studio Code. Program diuji dengan memasukkan 5 elemen data acak, yaitu `[29, 10, 14, 37, 13]`. Pada baris pertama terminal, sistem mencetak array awal sebelum proses pengurutan dijalankan.*
> 
> *Luaran terminal pada baris berikutnya menunjukkan langkah iterasi setiap pencarian nilai minimum, di mana nilai `10` pertama kali ditukar posisinya dengan nilai `29`. Setelah perulangan selesai, terminal menampilkan status akhir berupa array terurut `[10, 13, 14, 29, 37]` dengan waktu eksekusi 0.002 detik tanpa terjadi galat memori."*

### Contoh 2: Refleksi Ulasan Mahasiswa
❌ **Sebelum (Gaya Robot AI):**
> *"1. Pembelajaran: Saya telah menyelami seluruh samudera ilmu pada modul ini. 2. Kendala: Tidak ada kendala karena perangkat bekerja sangat optimal. 3. Solusi: Semua kendala terselesaikan dengan keajaiban teknologi. 4. Hasil: Sempurna. 5. Temuan: Praktikum ini sangat menginspirasi."*

✅ **Sesudah (Gaya Mahasiswa Asli):**
> *"1. Pembelajaran: Memahami mekanisme pointer ganda pada struktur data doubly linked list serta cara melakukan manipulasi node kepala (head) dan ekor (tail).*
> 
> *2. Kendala: Terjadi error `Segmentation Fault (core dumped)` saat fungsi `hapusNode()` dipanggil pada kondisi linked list yang hanya memiliki satu elemen.*
> 
> *3. Solusi: Menambahkan validasi kondisi khusus `if (head == tail)` untuk mengeset kedua penunjuk pointer menjadi `nullptr` sebelum membebaskan alokasi memori menggunakan `delete`.*
> 
> *4. Hasil: Program berhasil melakukan operasi penyisipan dan penghapusan 10 data antrean secara stabil tanpa memory leak.*
> 
> *5. Temuan: Menggunakan penunjuk ekor (tail) secara eksplisit menurunkan kompleksitas penyisipan di akhir list dari $O(n)$ menjadi $O(1)$."*

---

## 7. Template Prompt Sekali Pakai untuk Claude

Jika pengguna menyalin teks kasar atau meminta perbaikan di chat, gunakan instruksi instan berikut:

```text
Tolong poles teks laporan praktikum berikut agar terdengar seperti ditulis oleh mahasiswa Teknik Informatika yang cerdas, faktual, dan paham teknis.
Aturan:
1. Hapus kata-kata klise AI (komprehensif, menyelami, membuktikan keandalan, era digital, dll.).
2. Sebutkan fakta teknis konkret: nama fungsi, variabel, input-output terminal, dan tombol antarmuka yang nyata.
3. Pertahankan struktur hierarki dokumen (Bab Romawi, Sub-bab Huruf, dan poin bullet '-' dengan rapi).
4. Buat pembahasan screenshot fokus pada alur eksekusi dan luaran terminal.
5. Buat ulasan memuat 5 pilar (Pembelajaran, Kendala Nyata, Solusi Riil, Hasil, Temuan) dengan jujur dan logis.
```
