# Implementation Plan: Migrasi Arsitektur ke Tauri v2 (Rust Core + React UI)

## Overview
Memigrasikan **Sistem Pembuatan Laporan Praktikum Otomatis** dari arsitektur berbasis server lokal Node.js (`Next.js 15 App Router` + `Prisma ORM`) menjadi aplikasi desktop Windows native berbasis **Tauri v2 (Rust Backend + WebView2)** dengan frontend **React 19 + Vite + TailwindCSS v4**. Seluruh data pada database SQLite eksisting (`prisma/dev.db`), gambar upload (`public/uploads/`), dokumen hasil (`public/outputs/`), template Word (`Laporan SA 1.docx`), fitur multi-API key failover Gemini (7 key + model `gemini-3.8-flash`, `gemini-4-hydrogen`, `gemini-3.6-flash`, `gemini-3.5-flash-lite`), serta aturan penulisan `humanize-laprak` dipertahankan tanpa kehilangan riwayat maupun kualitas output.

---

## Current Architecture Inventory (Baseline)
- **Pages & Routing (Next.js App Router):**
  - `app/page.tsx` → `OnboardingView` / `DashboardView`
  - `app/praktikum/[id]/page.tsx` → Tabel laporan mingguan per mata kuliah
  - `app/praktikum/[id]/laporan/[minggu]/page.tsx` → `ReportWizard` (4 tahap: Pretest, Laprak, Posttest, Finalisasi)
- **Backend Endpoints (`app/api/*`):**
  - `/api/profile` (`GET`, `POST`, `PUT`)
  - `/api/settings` (`GET`, `POST`)
  - `/api/praktikum` (`GET`, `POST`) & `/api/praktikum/[id]` (`GET`, `PATCH`, `DELETE`)
  - `/api/laporan` (`GET`, `POST` untuk `SAVE_DRAFT` dan `FINALIZE`)
  - `/api/laporan/analyze` (`POST` untuk `pretest`, `laprak`, `posttest`, `image_explanation`)
  - `/api/download/[id]` (`GET` `.docx` / `.pdf`)
  - `/api/reports` & `/api/generate` (legacy compatibility)
- **Database & File Persistence:**
  - `prisma/dev.db` (~50,8 MB SQLite) dengan tabel `Profile`, `Settings`, `Praktikum`, `LaporanMingguan`, `Laporan`
  - `public/uploads/` & `public/outputs/`
- **Document Engine:**
  - `generator.py` (~1.167 baris, `python-docx` + template `Laporan SA 1.docx` + Word COM to PDF + proteksi file-locking)

---

## Architecture Decisions

1. **Frontend Bundler: Vite + React Router (`react-router-dom`) dibanding Next.js Static Export**
   - *Alasan:* Next.js App Router saat ini memakai Server Components (`async function HomePage()`, `PraktikumDetailPage`, `LaporanMingguanPage`) dengan rute dinamis `[id]` dan `[minggu]`. Memakai **Vite + React 19 + React Router** memungkinkan seluruh komponen UI di `app/components/` (`report-wizard.tsx`, `dashboard-view.tsx`, `onboarding-view.tsx`, `ai-settings-modal.tsx`, dll.) dipakai ulang dengan *build* super cepat dan tanpa batasan static export Next.js.
2. **Backend & Database: Rust (`rusqlite` / `sqlx` SQLite + `reqwest` + `tokio`)**
   - *Alasan:* `rusqlite` (dengan `bundled` SQLite) langsung membaca/menulis file `dev.db` eksisting tanpa memerlukan Node.js, Prisma engine, maupun daemon eksternal.
3. **Zero Data Loss Strategy (`dev.db`, `uploads/`, `outputs/`)**
   - *Alasan:* Database lama (`prisma/dev.db`) dibackup terlebih dahulu (`dev.db.bak`). Pada mode dev maupun saat pertama kali app desktop dijalankan, sistem menggunakan/menyalin database dan folder `uploads/` + `outputs/` yang sama serta mempertahankan 100% nama tabel, nama kolom, dan format JSON di tiap kolom (`imgPretest`, `imgLaprak`, `kodeProgram`, `kodePosttest`, dll.).
4. **Document Engine Strategy: Python Sidecar Terlebih Dahulu (`generator.py` / PyInstaller `.exe`)**
   - *Alasan:* `generator.py` sudah stabil dengan layout baku A4 margin 3cm, Calibri 11pt, tabel kode Courier New 10pt, dan Word COM to PDF. Memanggil `generator.py` dari Rust (`tauri-plugin-shell` / `std::process::Command`) pada tahap migrasi awal menghilangkan risiko rusaknya format `.docx` (`docx-rs` belum sematang `python-docx` untuk modifikasi template eksisting). Jika diperlukan, bundling ke sidecar `.exe` (PyInstaller) dapat dilakukan di fase akhir agar pengguna tidak bergantung pada instalasi Python global.
5. **AI Orchestration & Multi-API Key Failover di Rust**
   - *Alasan:* Modul `lib/gemini-keys.ts` (parsing banyak key, cooldown 65s/5m/30m, rotasi key, fallback `gemini-3.8-flash` → `gemini-4-hydrogen` → `gemini-3.6-flash` → `gemini-3.5-flash-lite`) serta Smart Heuristic fallback (`app/api/laporan/analyze/route.ts`) diporting langsung ke modul Rust (`src-tauri/src/gemini.rs` + `src-tauri/src/heuristics.rs`) agar bekerja offline-ready dan cepat tanpa Node.js.
6. **Komunikasi Frontend ↔ Rust (`src/lib/api-client.ts`)**
   - *Alasan:* Membuat satu abstraksi client di frontend yang memanggil `invoke(...)` Tauri (dengan fallback optional ke `fetch("/api/...")` selama masa transisi paralel agar aplikasi web lama tetap bisa berjalan sampai migrasi selesai 100%).

---

## Dependency Graph

```text
Backup dev.db + Toolchain Setup (Rust, Tauri CLI, WebView2)
    │
    ├── 1. Tauri Project Scaffold + Vite React Shell
    │       │
    │       ├── 2. Rust SQLite Layer (Profile, Settings, Praktikum, LaporanMingguan)
    │       │       │
    │       │       ├── 3. Vertical Slice: Onboarding + Dashboard + Settings UI
    │       │       ├── 4. Vertical Slice: Praktikum Detail (Tabel Mingguan)
    │       │       └── 5. Vertical Slice: Draft Save & Local Asset Storage (uploads/)
    │       │
    │       ├── 6. Rust Gemini Multi-Key Failover + Heuristics Engine
    │       │       │
    │       │       └── 7. Vertical Slice: AI Vision Analyze in ReportWizard
    │       │
    │       └── 8. Rust -> generator.py Runner + File/PDF Viewer + Native Open/Save
    │               │
    │               └── 9. Vertical Slice: Finalize & Download (.docx / .pdf)
    │
    └── 10. Production Packaging (.exe / NSIS installer) + Sidecar & Data Migration Check
```

---

## Task List

### Phase 1: Foundation & Safe Backup
- [ ] **Task 1:** Backup Data Eksisting & Verifikasi Prasyarat Toolchain (`rustup`, `cargo`, MSVC Build Tools, WebView2)
- [ ] **Task 2:** Inisialisasi Struktur Tauri v2 (`src-tauri/`) & Vite React Shell (`src/`) tanpa Merusak Proyek Next.js Lama
- [ ] **Task 3:** Setup Koneksi SQLite Rust (`src-tauri/src/db.rs`) terhadap `dev.db` Eksisting (Read-Only Sanity Test)

### Checkpoint: Foundation
- [ ] Aplikasi Tauri window terbuka kosong/shell tanpa error (`cargo tauri dev`)
- [ ] `dev.db` eksisting berhasil dibaca Rust dengan jumlah row `Profile`, `Praktikum`, dan `LaporanMingguan` akurat 100%

### Phase 2: Vertical Slices — Core Data & Navigasi
- [ ] **Task 4:** Migrasi Slice **Profil & Pengaturan AI** (Rust commands `get_profile`, `upsert_profile`, `get_settings`, `save_settings` + integrasi `OnboardingView` & `AiSettingsModal`)
- [ ] **Task 5:** Migrasi Slice **Dashboard & Manajemen Praktikum** (Rust commands `list_praktikum`, `create_praktikum`, `update_praktikum`, `delete_praktikum` + integrasi `DashboardView`)
- [ ] **Task 6:** Migrasi Slice **Tabel Mingguan & Pemuatan Draft** (Rust commands `get_praktikum_detail`, `get_or_create_laporan` + halaman `/praktikum/:id`)

### Checkpoint: Core Navigation & Data
- [ ] Alur Onboarding → Dashboard → Tambah/Edit/Hapus Praktikum → Buka Tabel Mingguan berjalan end-to-end dengan data lama di `dev.db` tetap utuh

### Phase 3: Vertical Slices — Wizard, Media, AI Failover & Generator
- [ ] **Task 7:** Migrasi Slice **Penyimpanan Gambar Lokal & Save Draft** (Rust commands `save_uploaded_image`, `save_laporan_draft`, `asset://` scope untuk preview screenshot lama & baru + integrasi `ReportWizard`)
- [ ] **Task 8:** Migrasi Engine **Gemini Multi-Key Failover & Model Chain** (`src-tauri/src/gemini.rs`: 7 keys, cooldown 429/401/503, model `3.8-flash`, `4-hydrogen`, `3.6-flash`, `3.5-flash-lite`)
- [ ] **Task 9:** Migrasi Prompt `humanize-laprak` & **Smart Heuristic Fallback** (`src-tauri/src/analyze.rs` + `heuristics.rs`) untuk `pretest`, `laprak`, `posttest`, `image_explanation`
- [ ] **Task 10:** Migrasi Slice **Finalize Dokumen (DOCX & PDF)** (`src-tauri/src/generator.rs` memanggil `generator.py`, polling/event progress, buka/simpan `.docx`/`.pdf` via dialog native Windows)

### Checkpoint: Full Feature Parity
- [ ] Semua 4 tahap `ReportWizard` (Pretest, Laprak, Posttest, Finalisasi & Unduh) berjalan mulus di Tauri
- [ ] Dokumen `.docx` dan `.pdf` identik format UAD dengan versi sebelumnya, termasuk history lama tetap bisa diunduh

### Phase 4: Packaging, Sidecar & Final Polish
- [ ] **Task 11:** Setup Manajemen Path Produksi (`%APPDATA%`), Salin Awal `dev.db` / `uploads` / `outputs`, & Bundling Python Sidecar (Opsional agar bebas instalasi Python)
- [ ] **Task 12:** Build Installer Windows (`cargo tauri build` → `.exe` / NSIS) & Uji Coba Clean Launch di Lokal

### Checkpoint: Complete
- [ ] Installer `.exe` berhasil dibangun dan berjalan ringan tanpa `node.exe` / terminal
- [ ] Seluruh kriteria penerimaan & dokumentasi pemakaian lokal diperbarui

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| **Format `.docx` berubah jika `generator.py` ditulis ulang ke Rust terlalu cepat** | High | Pertahankan `generator.py` sebagai engine resmi di Phase 1–4 (dipanggil via Rust process/sidecar); jangan rewrite `python-docx` sebelum seluruh app Tauri stabil. |
| **Koneksi `dev.db` rusak atau data history terhapus saat uji coba** | High | Wajib buat salinan backup `prisma/dev.db.bak` sebelum Task 3; gunakan parameterisasi SQL aman dan jangan pernah menjalankan `DROP TABLE`. |
| **Gambar lama (`/uploads/...`) gagal tampil di WebView2 Tauri** | Medium | Konfigurasikan `assetProtocol` di `tauri.conf.json` untuk direktori data/uploads + helper `resolveAssetUrl()` di frontend yang mengubah `/uploads/...` menjadi URL `convertFileSrc(...)`. |
| **Ukuran payload base64 gambar besar memperlambat IPC Tauri** | Medium | Simpan file upload langsung ke folder `uploads/` via Tauri filesystem/command dan hanya simpan path relatif di state/DB, bukan string base64 raksasa di IPC JSON. |
| **Next.js server-only APIs (`revalidatePath`, `next/navigation`) error saat build Vite** | Medium | Ganti `useRouter`/`Link`/`next/navigation` di `app/components/` dengan `react-router-dom` dan adapter navigasi di `src/`. |
| **Ketergantungan Python di mesin target saat mode `.exe`** | Low–Med | Sediakan fallback deteksi Python sistem (`python`/`py`) atau bundle `generator.py` menggunakan PyInstaller sebagai sidecar binary di `src-tauri/binaries/`. |

---

## Open Questions (Perlu Konfirmasi Sebelum Eksekusi)
1. **Engine Dokumen:** Apakah untuk tahap awal Anda setuju `generator.py` tetap dipakai di balik layar (dipanggil otomatis oleh Rust, atau dibundel ke `.exe` sidecar) agar format laporan UAD tetap 100% identik?
2. **Mode Transisi:** Apakah proyek Next.js lama ingin tetap dipertahankan sementara di repo sebagai cadangan hingga aplikasi Tauri selesai 100%, lalu dibersihkan setelah lulus uji?
3. **Target Distribusi:** Apakah aplikasi Tauri hanya untuk laptop Anda sendiri (boleh memanggil `python` yang sudah terinstal di laptop ini) atau ingin dibagikan ke teman (butuh sidecar tanpa harus install Python)?
