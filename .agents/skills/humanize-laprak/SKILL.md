---
name: humanize-laprak
description: "Humanize, rewrite, and refine university engineering lab reports (Laporan Praktikum Informatika) into natural, authentic student writing that removes robotic AI slop, cliches, and artificial filler while strictly preserving academic rigor, technical accuracy, and document layout formatting."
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
- `2.1 Hasil Praktikum` (atau `A. Alat dan Bahan`, `B. Langkah Kerja`, `C. Implementasi Kode Program`, `D. Pembahasan Screenshot`)
- `2.2 Ulasan Praktikum` (atau `E. Analisis Praktikum`, `F. Ulasan Praktikum`)

### Level 3: Isi Konten & Aturan Spasi
- **Poin Bullet Alat & Bahan / Langkah Kerja:** Awali tanda hubung `- ` dengan indentasi `1.0 cm` (hanging `-0.4 cm`). Jangan memecah sub-modul yang memuat tanda koma ke baris baru.
- **Tabel Kode Program:** Tetap berada pada blok tabel khusus dengan kolom nomor baris (0.85 cm) dan kolom sintaks (13.15 cm), total `14.0 cm`, indentasi kiri `0.5 cm`, font `Courier New 9.5pt`.
- **Caption Gambar & Kode:** Rata tengah (*center*), Calibri 10pt: `Gambar 2.1 [Judul]` atau `Kode Program 2.1 [Judul]` (tanpa titik dua).
- **Paragraf Pembahasan & Analisis:** Ditulis dalam format justified, indentasi kiri `0.5 cm`, baris pertama masuk (*first line indent*) `0.75 cm`. Setiap paragraf diakhiri `\n\n` (paragraf terpisah), bukan soft line break.

---

## 5. Pola Standar Setiap Bagian Laporan

### A. Pembahasan Screenshot
Struktur pembahasan tiap tangkapan layar terdiri dari:
1. **Alur & Antarmuka:** Menguraikan tampilan jendela/antarmuka yang aktif, aksi yang dilakukan, dan komponen sistem yang terlibat.
2. **Luaran Terminal & Verifikasi:** Menguraikan teks luaran spesifik pada konsol/terminal, nilai metrik, atau perubahan visual, serta verifikasi pemenuhan logika algoritma.

### B. Ulasan Praktikum - Format 5 Pilar
Tulis secara jujur dari sudut pandang mahasiswa:
- `1. Pembelajaran:` Konsep teoritis dan praktis yang dipahami setelah menjalankan modul praktikum.
- `2. Kendala:` Masalah teknis nyata yang dihadapi (kesalahan sintaks, dependensi, port, index bounds).
- `3. Solusi:` Langkah konkret untuk mengatasi kendala tersebut.
- `4. Hasil:` Bukti bahwa modul atau program berhasil berjalan dan menghasilkan luaran valid.
- `5. Temuan:` Wawasan efisiensi, trik coding, atau *best practice* yang ditemukan saat praktikum.
