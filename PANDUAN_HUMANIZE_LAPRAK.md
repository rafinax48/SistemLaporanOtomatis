---
name: humanize-laprak
description: Humanize, rewrite, and refine university engineering lab reports (Laporan Praktikum Informatika) into natural, authentic student writing that removes robotic AI slop, clichés, and artificial filler while strictly preserving academic rigor, technical accuracy, and document layout formatting.
---

# 📘 Panduan & Template Prompt: Humanize Laporan Praktikum (Anti-AI Slop)

Dokumen ini berisi petunjuk dan template prompt siap pakai untuk **Claude** (Claude Code, Claude Desktop, atau Claude Web di browser) agar dapat menyunting, menulis ulang, dan memoles isi laporan praktikum Teknik Informatika menjadi **terdengar alami seperti ditulis oleh mahasiswa cerdas**, bebas dari gaya bahasa robotik AI (*AI slop*), namun tetap **100% disiplin menjaga hierarki level dan format baku dokumen**.

---

## 🚀 Cara Cepat Memakai di Claude Web / Claude Chat

Cukup salin (*copy*) template prompt di bawah ini, lalu tempelkan (*paste*) ke Claude bersama draf teks laporan Anda:

```text
Bertindaklah sebagai mahasiswa Teknik Informatika yang cerdas, faktual, dan paham teknis. Tolong poles/tulis ulang draf teks laporan praktikum berikut agar terdengar seperti tulisan tangan mahasiswa sungguhan yang benar-benar melakukan praktikum di lab, bukan hasil generate AI:

[TEMPELKAN DRAF / HASIL KODE / SCREENSHOT ANDA DI SINI]

PANDUAN KETAT PENULISAN:
1. HAPUS SEMUA KLISE AI:
   - Dilarang memakai kata: "secara komprehensif", "menyelami", "membuktikan keandalan luar biasa", "dalam era digital saat ini", "sebagai kesimpulan yang tak terbantahkan", "harmonis", dll.
   - Jangan memuji-muji software/tools seperti brosur promosi.
   - Variasikan panjang kalimat dan jangan selalu mengawali paragraf dengan "Berdasarkan..." atau "Hal ini...".

2. ANCHORING PADA FAKTA TEKNIS NYATA (WAJIB):
   - Sebut nama variabel, fungsi, modul, tipe data, return value, atau endpoint nyata.
   - Sebut angka input dan output riil yang keluar di terminal / console.
   - Sebut tombol GUI, mode editor, atau shortcut keyboard nyata yang digunakan.

3. STRUKTUR DAN HIERARKI DOKUMEN:
   - Level 1: Bab Romawi (I. Pre Test / II. Hasil Praktikum / III. Post Test)
   - Level 2: Sub-bab Abjad (A. Alat dan Bahan / B. Langkah Kerja / C. Implementasi Kode Program / D. Implementasi Screenshot / E. Analisis Praktikum / F. Ulasan Praktikum)
   - Level 3: Poin bullet tanda hubung '-' untuk Alat Bahan & Langkah Kerja (tidak boleh terpotong).
   - Pembahasan screenshot wajib 2 paragraf per gambar:
     * Paragraf 1: Alur eksekusi, antarmuka aktif, dan parameter fungsi/objek.
     * Paragraf 2: Luaran terminal, kode status/output numerik, dan verifikasi keberhasilan.
   - Ulasan wajib memuat 5 pilar dengan kendala dan solusi yang realistis (bukan "tidak ada kendala").
```

---

## 🎯 Perbandingan Nyata: Bahasa Robot AI vs Mahasiswa Asli

### 1. Pembahasan Screenshot Terminal

❌ **Gaya Robot AI (Mudah Dideteksi Dosen):**
> *"Gambar 2.1 secara komprehensif mengilustrasikan keberhasilan luar biasa dari eksekusi algoritma sorting pada jendela konsol terminal. Terlihat jelas bahwa peranti lunak bekerja dengan harmonis dalam memproses data masukan hingga menghasilkan keluaran yang sempurna. Hal ini membuktikan efektivitas sistem dalam memenuhi tuntutan praktikum era digital modern."*

✅ **Gaya Mahasiswa Asli (Humanized & Faktual):**
> *"Tangkapan layar pada Gambar 2.1 memperlihatkan hasil eksekusi program `selection_sort.cpp` melalui terminal Visual Studio Code. Program diuji dengan memasukkan 5 elemen data acak, yaitu `[29, 10, 14, 37, 13]`. Pada baris pertama terminal, sistem mencetak array awal sebelum proses pengurutan dijalankan.*
> 
> *Luaran terminal pada baris berikutnya menunjukkan langkah iterasi setiap pencarian nilai minimum, di mana nilai `10` pertama kali ditukar posisinya dengan nilai `29`. Setelah perulangan selesai, terminal menampilkan status akhir berupa array terurut `[10, 13, 14, 29, 37]` dengan waktu eksekusi 0.002 detik tanpa terjadi galat memori."*

---

### 2. Pembahasan Screenshot GUI / Aplikasi 3D (Blender / Desain)

❌ **Gaya Robot AI:**
> *"Gambar 2.1 menyajikan keindahan antarmuka Blender yang sangat canggih dalam menciptakan objek 3D. Mahasiswa berhasil menyelami fitur transform dan menghasilkan kubus yang proporsional sesuai estetika desain kontemporer."*

✅ **Gaya Mahasiswa Asli:**
> *"Pada tangkapan layar Gambar 2.1 di atas, terlihat antarmuka utama Blender 5.2.2 LTS pada ruang kerja Layout. Area 3D Viewport menampilkan objek `Cube` yang baru ditambahkan melalui menu Add > Mesh > Cube pada titik pusat koordinat `(0, 0, 0)`. Panel Properties di sisi kanan memverifikasi nilai Rotation berada pada $0^\circ$ dan Scale bernilai 1.000 di ketiga sumbu.*
> 
> *Hasil visual membuktikan objek primitif berhasil dimuat ke dalam hierarki `Scene Collection`. Pengujian dilanjutkan dengan menekan tombol shortcut `S` diikuti `Z` untuk mengompresi ketebalan kubus menjadi 0.2 meter sebagai rangka dasar papan meja."*

---

### 3. Refleksi Ulasan Mahasiswa (5 Pilar)

❌ **Gaya Robot AI:**
> *"1. Pembelajaran: Menyelami materi dengan sangat berkesan. 2. Kendala: Tidak ada kendala karena semuanya berjalan lancar. 3. Solusi: Tidak diperlukan solusi. 4. Hasil: Sukses tanpa cela. 5. Temuan: Praktikum ini sangat menginspirasi."*

✅ **Gaya Mahasiswa Asli:**
> * **1. Pembelajaran:** Memahami mekanisme pointer ganda pada struktur data doubly linked list serta teknik manipulasi pointer `head` dan `tail`.
> * **2. Kendala:** Sempat terjadi galat `Segmentation Fault (core dumped)` saat fungsi `hapusNode()` dipanggil ketika linked list hanya menyisakan satu elemen data.
> * **3. Solusi:** Menambahkan blok pengecekan kondisi batas `if (head == tail)` untuk mengeset kedua pointer kembali bernilai `nullptr` sebelum membebaskan alokasi memori melalui operator `delete`.
> * **4. Hasil:** Program berhasil mengolah operasi penyisipan 10 data antrean dan penghapusan data secara berurutan tanpa adanya kebocoran memori (*memory leak*).
> * **5. Temuan:** Menggunakan penunjuk ekor (*tail pointer*) secara eksplisit memangkas kompleksitas waktu penambahan data di akhir antrean dari $O(n)$ menjadi $O(1)$.

---

## 🛠️ Integrasi Otomatis Skill di Claude Code / Antigravity

Skill ini juga sudah terdaftar otomatis di lingkungan Claude / Antigravity Anda:
- **Workspace Skill:** [`.agents/skills/humanize-laprak/SKILL.md`](file:///c:/Users/HERITAGE/Documents/Kuliah/Semester%205/Sistem%20Pembuatan%20Laporan%20Otomatis/.agents/skills/humanize-laprak/SKILL.md)
- **Global Skill:** [`C:\Users\HERITAGE\.gemini\config\skills\humanize-laprak\SKILL.md`](file:///C:/Users/HERITAGE/.gemini/config/skills/humanize-laprak/SKILL.md)

Saat berinteraksi dengan Claude di terminal/IDE, Anda cukup mengetikkan:
> *"Gunakan skill humanize-laprak untuk menyunting ulasan dan pembahasan screenshot laporan saya berikut: ..."*
Claude akan otomatis membaca aturan di atas dan merewrite teks dengan gaya mahasiswa asli tanpa bahasa robot.
