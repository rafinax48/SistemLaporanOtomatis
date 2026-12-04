# Task Checklist: Migrasi ke Tauri v2 (Rust + React)

> **Status Migrasi:** **Selesai dibangun & lulus pengujian unit/kompilasi (2026-12-04)** menggunakan Rust `1.100.1` (`x86_64-pc-windows-gnu`) + Tauri v2 + Vite React 19.

---

## Task 1: Backup & Setup Toolchain Rust/Tauri
**Status:** `[x]`  
- [x] Backup proyek penuh sebelum Tauri tersimpan aman di `C:\Users\HERITAGE\Documents\Kuliah\Semester 5\Sistem Pembuatan Laporan Otomatis - Backup Pre-Tauri`
- [x] `rustup` & `rustc 1.100.1` + `cargo 1.100.1` terpasang (`stable-x86_64-pc-windows-gnu`) dengan MSYS2 MinGW-w64 GCC `15.2.0`
- [x] WebView2 (`158.0.4370.45`) terverifikasi siap

## Task 2: Inisialisasi Tauri v2 & Vite React Shell
**Status:** `[x]`  
- [x] `vite.config.ts`, `index.html`, `src/App.tsx`, `src/main.tsx`, dan shims `next/link` + `next/navigation` dibuat
- [x] `src-tauri/` (`Cargo.toml`, `tauri.conf.json`, `capabilities/default.json`, ikon UAD via `tauri icon`) dibangun

## Task 3: Lapisan SQLite Rust terhadap `dev.db` Eksisting
**Status:** `[x]`  
- [x] `src-tauri/src/db.rs` & `models.rs` kompatibel 1:1 dengan `prisma/schema.prisma` (mendukung integer epoch ms & ISO text Prisma)
- [x] `cargo test db::tests` membaca `prisma/dev.db` tanpa merusak data & menguji CRUD + CASCADE di DB temporer

## Task 4–6: Slice Profil, Pengaturan AI, Dashboard & Tabel Mingguan
**Status:** `[x]`  
- [x] Commands Rust: `get_profile`, `save_profile`, `update_profile`, `get_settings`, `save_settings`
- [x] Commands Rust: `list_praktikum`, `create_praktikum`, `get_praktikum_detail`, `update_praktikum`, `delete_praktikum`
- [x] Halaman SPA: `HomePage.tsx` & `PraktikumDetailPage.tsx` terhubung via Tauri IPC & `src/lib/tauri-bridge.ts`

## Task 7–10: Wizard, Media Lokal, Gemini Multi-Key Failover & `generator.py`
**Status:** `[x]`  
- [x] Engine failover Rust `src-tauri/src/gemini.rs` (7 API key, cooldown 429/401/503, model `3.8-flash`, `4-hydrogen`, `3.6-flash`, `3.5-flash-lite`)
- [x] `src-tauri/src/commands/analyze.rs` & `heuristics.rs` (prompt `humanize-laprak` + fallback heuristik)
- [x] `src-tauri/src/commands/laporan.rs` & `media.rs` (`SAVE_DRAFT`, `FINALIZE` menjalankan `generator.py`, save dialog & open file native Windows)

## Task 11–12: Production Packaging & Launcher Desktop
**Status:** `[x]`  
- [x] `src-tauri/src/paths.rs` & `generator.py` mendukung dev workspace (`prisma/dev.db`) dan standalone release (`app_data_dir` + env `LAPRAK_*` + resource bundle `generator.py` & `Laporan SA 1.docx`)
- [x] Build release `npx tauri build --no-bundle` sukses (`sistem-laporan-otomatis.exe` 27,92 MB, nol dependensi DLL MinGW eksternal)
- [x] Launcher sekali klik dibuat: `Jalankan_Aplikasi_Tauri.bat` & `Jalankan_Tauri_Dev.bat`
