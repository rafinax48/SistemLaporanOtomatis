use crate::db::{new_id, now_epoch_ms, read_datetime_iso};
use crate::models::{LaporanMingguan, PraktikumDetail, PraktikumSummary};
use crate::AppState;
use rusqlite::params;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePraktikumPayload {
    pub nama: Option<String>,
    pub total_minggu: Option<Value>,
    pub jadwal: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePraktikumPayload {
    pub nama: Option<String>,
    pub jadwal: Option<String>,
}

pub fn map_laporan_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<LaporanMingguan> {
    Ok(LaporanMingguan {
        id: r.get("id")?,
        praktikum_id: r.get("praktikumId")?,
        minggu_ke: r.get("mingguKe")?,
        materi: r.get("materi")?,
        tanggal: r.get("tanggal")?,
        tempat: r.get("tempat")?,
        status: r.get("status")?,
        img_pretest: r.get("imgPretest")?,
        pretest_q: r.get("pretestQ")?,
        img_laprak: r.get("imgLaprak")?,
        kode_program: r.get("kodeProgram")?,
        laprak_bahan: r.get("laprakBahan")?,
        laprak_langkah: r.get("laprakLangkah")?,
        laprak_analisis: r.get("laprakAnalisis")?,
        laprak_ulasan: r.get("laprakUlasan")?,
        img_posttest: r.get("imgPosttest")?,
        kode_posttest: r.get("kodePosttest")?,
        posttest_tujuan: r.get("posttestTujuan")?,
        final_filename: r.get("finalFilename")?,
        docx_path: r.get("docxPath")?,
        pdf_path: r.get("pdfPath")?,
        updated_at: read_datetime_iso(r, "updatedAt")?,
        created_at: read_datetime_iso(r, "createdAt")?,
    })
}

#[tauri::command]
pub fn list_praktikum(state: State<'_, AppState>) -> Result<Vec<PraktikumSummary>, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.nama, p.totalMinggu, p.jadwal, p.createdAt,
                    (SELECT COUNT(*) FROM LaporanMingguan lm WHERE lm.praktikumId = p.id AND lm.status = 'COMPLETED') AS completedCount
             FROM Praktikum p
             ORDER BY p.createdAt DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            let total_minggu: i64 = r.get("totalMinggu")?;
            let completed_count: i64 = r.get("completedCount")?;
            let total_usize = total_minggu.max(1) as usize;
            let comp_usize = completed_count.max(0) as usize;
            let pct = ((comp_usize as f64 / total_usize as f64) * 100.0).round() as usize;

            Ok(PraktikumSummary {
                id: r.get("id")?,
                nama: r.get("nama")?,
                total_minggu,
                jadwal: r.get("jadwal")?,
                created_at: read_datetime_iso(r, "createdAt")?,
                completed_count: comp_usize,
                progress_percent: pct,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut list = Vec::new();
    for item in rows {
        list.push(item.map_err(|e| e.to_string())?);
    }
    Ok(list)
}

#[tauri::command]
pub fn create_praktikum(
    state: State<'_, AppState>,
    payload: CreatePraktikumPayload,
) -> Result<Value, String> {
    let nama = payload.nama.unwrap_or_default().trim().to_string();
    if nama.is_empty() {
        return Err("Nama praktikum wajib diisi.".to_string());
    }

    let weeks = match payload.total_minggu {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(10),
        Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(10),
        _ => 10,
    }
    .max(1);

    let jadwal = payload
        .jadwal
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Sesuai Jadwal Lab".to_string());

    let mut conn = state.db.connect().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let now_ms = now_epoch_ms();
    let prak_id = new_id("prak");

    tx.execute(
        "INSERT INTO Praktikum (id, nama, totalMinggu, jadwal, createdAt) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![prak_id, nama, weeks, jadwal, now_ms],
    )
    .map_err(|e| e.to_string())?;

    for i in 1..=weeks {
        let lap_id = new_id("lap");
        let materi = format!("Minggu {i}: Modul Praktikum {i}");
        tx.execute(
            "INSERT INTO LaporanMingguan (id, praktikumId, mingguKe, materi, status, updatedAt, createdAt)
             VALUES (?1, ?2, ?3, ?4, 'NOT_STARTED', ?5, ?6)",
            params![lap_id, prak_id, i, materi, now_ms, now_ms],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(json!({
        "success": true,
        "praktikum": {
            "id": prak_id,
            "nama": nama,
            "totalMinggu": weeks,
            "jadwal": jadwal
        }
    }))
}

#[tauri::command]
pub fn get_praktikum_detail(
    state: State<'_, AppState>,
    id: String,
) -> Result<PraktikumDetail, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let (nama, total_minggu, jadwal, created_at): (String, i64, String, String) = conn
        .query_row(
            "SELECT nama, totalMinggu, jadwal, createdAt FROM Praktikum WHERE id = ?1 LIMIT 1",
            params![id],
            |r| {
                Ok((
                    r.get("nama")?,
                    r.get("totalMinggu")?,
                    r.get("jadwal")?,
                    read_datetime_iso(r, "createdAt")?,
                ))
            },
        )
        .map_err(|_| "Praktikum tidak ditemukan".to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, praktikumId, mingguKe, materi, tanggal, tempat, status,
                    imgPretest, pretestQ, imgLaprak, kodeProgram, laprakBahan, laprakLangkah,
                    laprakAnalisis, laprakUlasan, imgPosttest, kodePosttest, posttestTujuan,
                    finalFilename, docxPath, pdfPath, updatedAt, createdAt
             FROM LaporanMingguan
             WHERE praktikumId = ?1
             ORDER BY mingguKe ASC",
        )
        .map_err(|e| e.to_string())?;

    let lap_rows = stmt
        .query_map(params![id], map_laporan_row)
        .map_err(|e| e.to_string())?;
    let mut laporan = Vec::new();
    for item in lap_rows {
        laporan.push(item.map_err(|e| e.to_string())?);
    }

    Ok(PraktikumDetail {
        id,
        nama,
        total_minggu,
        jadwal,
        created_at,
        laporan,
    })
}

#[tauri::command]
pub fn update_praktikum(
    state: State<'_, AppState>,
    id: String,
    payload: UpdatePraktikumPayload,
) -> Result<Value, String> {
    let nama = payload.nama.unwrap_or_default().trim().to_string();
    if nama.is_empty() {
        return Err("Nama praktikum wajib diisi dan tidak boleh kosong.".to_string());
    }

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let existing: rusqlite::Result<String> =
        conn.query_row("SELECT jadwal FROM Praktikum WHERE id = ?1 LIMIT 1", params![id], |r| r.get(0));
    let old_jadwal = existing.map_err(|_| "Praktikum tidak ditemukan di database.".to_string())?;

    let new_jadwal = match payload.jadwal {
        Some(j) => {
            let trimmed = j.trim().to_string();
            if trimmed.is_empty() {
                "Sesuai Jadwal Lab".to_string()
            } else {
                trimmed
            }
        }
        None => old_jadwal,
    };

    conn.execute(
        "UPDATE Praktikum SET nama = ?1, jadwal = ?2 WHERE id = ?3",
        params![nama, new_jadwal, id],
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "success": true,
        "message": "Data praktikum berhasil diperbarui.",
        "praktikum": {
            "id": id,
            "nama": nama,
            "jadwal": new_jadwal
        }
    }))
}

#[tauri::command]
pub fn delete_praktikum(state: State<'_, AppState>, id: String) -> Result<Value, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let (nama, total_minggu): (String, i64) = conn
        .query_row(
            "SELECT nama, totalMinggu FROM Praktikum WHERE id = ?1 LIMIT 1",
            params![id],
            |r| Ok((r.get("nama")?, r.get("totalMinggu")?)),
        )
        .map_err(|_| "Praktikum tidak ditemukan di database".to_string())?;

    let lap_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM LaporanMingguan WHERE praktikumId = ?1",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    conn.execute("DELETE FROM Praktikum WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "success": true,
        "message": format!("Praktikum {nama} berhasil dihapus beserta seluruh laporannya."),
        "deleted": {
            "id": id,
            "nama": nama,
            "totalMinggu": total_minggu,
            "laporanCount": lap_count
        }
    }))
}
