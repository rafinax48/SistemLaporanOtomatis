use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{types::ValueRef, Connection, Row};
use std::path::{Path, PathBuf};

pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn new(path: PathBuf) -> Result<Self> {
        let db = Self { path };
        db.ensure_schema()?;
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn connect(&self) -> Result<Connection> {
        let conn = Connection::open(&self.path)
            .with_context(|| format!("Gagal membuka SQLite DB di {}", self.path.display()))?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        Ok(conn)
    }

    /// Non-destructive schema alignment matching prisma/schema.prisma 1:1.
    pub fn ensure_schema(&self) -> Result<()> {
        let conn = self.connect()?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS "Profile" (
                "id" TEXT NOT NULL PRIMARY KEY,
                "nama" TEXT NOT NULL,
                "nim" TEXT NOT NULL,
                "kelas" TEXT NOT NULL,
                "foto" TEXT,
                "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            CREATE UNIQUE INDEX IF NOT EXISTS "Profile_nim_key" ON "Profile"("nim");

            CREATE TABLE IF NOT EXISTS "Settings" (
                "id" TEXT NOT NULL PRIMARY KEY DEFAULT 'singleton',
                "apiKey" TEXT,
                "selectedModel" TEXT NOT NULL DEFAULT 'gemini-3.8-flash',
                "updatedAt" DATETIME NOT NULL,
                "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS "Praktikum" (
                "id" TEXT NOT NULL PRIMARY KEY,
                "nama" TEXT NOT NULL,
                "totalMinggu" INTEGER NOT NULL DEFAULT 10,
                "jadwal" TEXT NOT NULL,
                "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE IF NOT EXISTS "LaporanMingguan" (
                "id" TEXT NOT NULL PRIMARY KEY,
                "praktikumId" TEXT NOT NULL,
                "mingguKe" INTEGER NOT NULL,
                "materi" TEXT,
                "tanggal" TEXT,
                "tempat" TEXT,
                "status" TEXT NOT NULL DEFAULT 'NOT_STARTED',
                "imgPretest" TEXT,
                "pretestQ" TEXT,
                "imgLaprak" TEXT,
                "kodeProgram" TEXT,
                "laprakBahan" TEXT,
                "laprakLangkah" TEXT,
                "laprakAnalisis" TEXT,
                "laprakUlasan" TEXT,
                "imgPosttest" TEXT,
                "kodePosttest" TEXT,
                "posttestTujuan" TEXT,
                "finalFilename" TEXT,
                "docxPath" TEXT,
                "pdfPath" TEXT,
                "updatedAt" DATETIME NOT NULL,
                "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
                CONSTRAINT "LaporanMingguan_praktikumId_fkey" FOREIGN KEY ("praktikumId") REFERENCES "Praktikum" ("id") ON DELETE CASCADE ON UPDATE CASCADE
            );
            CREATE UNIQUE INDEX IF NOT EXISTS "LaporanMingguan_praktikumId_mingguKe_key" ON "LaporanMingguan"("praktikumId", "mingguKe");

            CREATE TABLE IF NOT EXISTS "Laporan" (
                "id" TEXT NOT NULL PRIMARY KEY,
                "namaLaporan" TEXT NOT NULL,
                "materi" TEXT NOT NULL,
                "tanggal" TEXT NOT NULL,
                "tempat" TEXT NOT NULL,
                "imgPretest" TEXT,
                "imgLaprak" TEXT,
                "imgPosttest" TEXT,
                "kodeProgram" TEXT,
                "status" TEXT NOT NULL DEFAULT 'PENDING',
                "outputPath" TEXT,
                "createdAt" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            "#,
        )?;
        Ok(())
    }
}

/// Read Prisma-compatible SQLite DATETIME (stored either as epoch ms integer, float, or ISO-8601 text).
pub fn read_datetime_iso(row: &Row<'_>, col: &str) -> rusqlite::Result<String> {
    match row.get_ref(col)? {
        ValueRef::Integer(ms) => Ok(DateTime::<Utc>::from_timestamp_millis(ms)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| ms.to_string())),
        ValueRef::Real(sec) => Ok(DateTime::<Utc>::from_timestamp_millis((sec * 1000.0) as i64)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_default()),
        ValueRef::Text(bytes) => Ok(String::from_utf8_lossy(bytes).to_string()),
        ValueRef::Null | ValueRef::Blob(_) => Ok(String::new()),
    }
}

pub fn now_epoch_ms() -> i64 {
    Utc::now().timestamp_millis()
}

pub fn new_id(prefix: &str) -> String {
    let raw = uuid::Uuid::new_v4().simple().to_string();
    format!("{prefix}_{}", &raw[..16])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::AppPaths;

    #[test]
    fn test_read_existing_dev_db_non_destructive() {
        let root = AppPaths::find_dev_workspace().expect("workspace root must exist");
        let paths = AppPaths::from_workspace_root(&root).expect("resolve paths");
        let db = Database::new(paths.db_path.clone()).expect("open dev.db");
        let conn = db.connect().expect("connect");

        let profile_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM Profile", [], |r| r.get(0))
            .expect("count Profile");
        let settings_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM Settings", [], |r| r.get(0))
            .expect("count Settings");
        let praktikum_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM Praktikum", [], |r| r.get(0))
            .expect("count Praktikum");
        let lap_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM LaporanMingguan", [], |r| r.get(0))
            .expect("count LaporanMingguan");

        assert!(profile_count >= 1, "Profile should exist");
        assert!(settings_count >= 1, "Settings should exist");
        assert!(praktikum_count >= 1, "Praktikum should exist");
        assert!(lap_count >= 1, "LaporanMingguan should exist");

        // Verify DATETIME reader on actual rows
        let created_at = conn
            .query_row("SELECT createdAt FROM Profile LIMIT 1", [], |r| {
                read_datetime_iso(r, "createdAt")
            })
            .expect("read Profile createdAt");
        assert!(!created_at.is_empty());
    }

    #[test]
    fn test_schema_crud_and_cascade_on_temp_db() {
        let tmp_path = std::env::temp_dir().join(format!("laprak_test_{}.db", std::process::id()));
        let _ = std::fs::remove_file(&tmp_path);

        let db = Database::new(tmp_path.clone()).expect("init temp db");
        let conn = db.connect().expect("connect temp db");
        let now_ms = now_epoch_ms();

        conn.execute(
            "INSERT INTO Praktikum (id, nama, totalMinggu, jadwal, createdAt) VALUES ('p1', 'Uji Rust', 2, 'Senin 08:00', ?1)",
            rusqlite::params![now_ms],
        )
        .expect("insert praktikum");

        conn.execute(
            "INSERT INTO LaporanMingguan (id, praktikumId, mingguKe, materi, status, kodePosttest, updatedAt, createdAt)
             VALUES ('l1', 'p1', 1, 'Minggu 1', 'DRAFT', '[]', ?1, ?1)",
            rusqlite::params![now_ms],
        )
        .expect("insert laporan");

        let count_before: i64 = conn
            .query_row("SELECT COUNT(*) FROM LaporanMingguan WHERE praktikumId = 'p1'", [], |r| r.get(0))
            .expect("count laporan");
        assert_eq!(count_before, 1);

        conn.execute("DELETE FROM Praktikum WHERE id = 'p1'", [])
            .expect("delete praktikum");

        let count_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM LaporanMingguan WHERE praktikumId = 'p1'", [], |r| r.get(0))
            .expect("count laporan after cascade");
        assert_eq!(count_after, 0);

        drop(conn);
        drop(db);
        let _ = std::fs::remove_file(&tmp_path);
    }
}
