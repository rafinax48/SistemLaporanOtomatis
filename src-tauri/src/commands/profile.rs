use crate::db::{new_id, now_epoch_ms, read_datetime_iso};
use crate::models::Profile;
use crate::AppState;
use rusqlite::params;
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PraktikumAwalInput {
    pub nama: Option<String>,
    pub total_minggu: Option<Value>,
    pub jadwal: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProfilePayload {
    pub id: Option<String>,
    pub nama: Option<String>,
    pub nim: Option<String>,
    pub kelas: Option<String>,
    pub foto: Option<Value>,
    pub praktikum_awal: Option<PraktikumAwalInput>,
}

fn map_profile_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Profile> {
    Ok(Profile {
        id: r.get("id")?,
        nama: r.get("nama")?,
        nim: r.get("nim")?,
        kelas: r.get("kelas")?,
        foto: r.get("foto")?,
        created_at: read_datetime_iso(r, "createdAt")?,
    })
}

pub fn fetch_latest_profile(conn: &rusqlite::Connection) -> Result<Option<Profile>, String> {
    let mut stmt = conn
        .prepare("SELECT id, nama, nim, kelas, foto, createdAt FROM Profile ORDER BY createdAt DESC LIMIT 1")
        .map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    if let Some(r) = rows.next().map_err(|e| e.to_string())? {
        return map_profile_row(r).map(Some).map_err(|e| e.to_string());
    }
    Ok(None)
}

#[tauri::command]
pub fn get_profile(state: State<'_, AppState>) -> Result<Option<Profile>, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    fetch_latest_profile(&conn)
}

#[tauri::command]
pub fn save_profile(
    state: State<'_, AppState>,
    payload: SaveProfilePayload,
) -> Result<Value, String> {
    let nama = payload.nama.unwrap_or_default().trim().to_string();
    let nim = payload.nim.unwrap_or_default().trim().to_string();
    let kelas = payload.kelas.unwrap_or_default().trim().to_string();

    if nama.is_empty() || nim.is_empty() || kelas.is_empty() {
        return Err("Nama, NIM, dan Kelas wajib diisi.".to_string());
    }

    let foto_opt: Option<Option<String>> = match payload.foto {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(if s.is_empty() { None } else { Some(s) }),
        Some(_) => Some(None),
    };

    let mut conn = state.db.connect().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let now_ms = now_epoch_ms();

    let existing_id: Option<String> = tx
        .query_row("SELECT id FROM Profile WHERE nim = ?1 LIMIT 1", params![nim], |r| r.get(0))
        .ok();

    let profile_id = if let Some(id) = existing_id {
        if let Some(foto_val) = &foto_opt {
            tx.execute(
                "UPDATE Profile SET nama = ?1, kelas = ?2, foto = ?3 WHERE id = ?4",
                params![nama, kelas, foto_val, id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute(
                "UPDATE Profile SET nama = ?1, kelas = ?2 WHERE id = ?3",
                params![nama, kelas, id],
            )
            .map_err(|e| e.to_string())?;
        }
        id
    } else {
        let new_id_val = new_id("prof");
        let foto_val = foto_opt.flatten();
        tx.execute(
            "INSERT INTO Profile (id, nama, nim, kelas, foto, createdAt) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![new_id_val, nama, nim, kelas, foto_val, now_ms],
        )
        .map_err(|e| e.to_string())?;
        new_id_val
    };

    if let Some(awal) = payload.praktikum_awal {
        if let Some(p_nama) = awal.nama.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) {
            let total_minggu = match awal.total_minggu {
                Some(Value::Number(n)) => n.as_i64().unwrap_or(10),
                Some(Value::String(s)) => s.trim().parse::<i64>().unwrap_or(10),
                _ => 10,
            }
            .max(1);
            let jadwal = awal
                .jadwal
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Sesuai Jadwal Lab".to_string());

            let prak_id = new_id("prak");
            tx.execute(
                "INSERT INTO Praktikum (id, nama, totalMinggu, jadwal, createdAt) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![prak_id, p_nama, total_minggu, jadwal, now_ms],
            )
            .map_err(|e| e.to_string())?;

            for m in 1..=total_minggu {
                let lap_id = new_id("lap");
                let materi = format!("Minggu {m}: Materi Praktikum {m}");
                tx.execute(
                    "INSERT INTO LaporanMingguan (id, praktikumId, mingguKe, materi, status, updatedAt, createdAt)
                     VALUES (?1, ?2, ?3, ?4, 'NOT_STARTED', ?5, ?6)",
                    params![lap_id, prak_id, m, materi, now_ms, now_ms],
                )
                .map_err(|e| e.to_string())?;
            }
        }
    }

    tx.commit().map_err(|e| e.to_string())?;

    let profile = conn
        .query_row(
            "SELECT id, nama, nim, kelas, foto, createdAt FROM Profile WHERE id = ?1 LIMIT 1",
            params![profile_id],
            map_profile_row,
        )
        .map_err(|e| e.to_string())?;

    Ok(json!({ "success": true, "profile": profile }))
}

#[tauri::command]
pub fn update_profile(
    state: State<'_, AppState>,
    payload: SaveProfilePayload,
) -> Result<Value, String> {
    let nama = payload.nama.unwrap_or_default().trim().to_string();
    let nim = payload.nim.unwrap_or_default().trim().to_string();
    let kelas = payload.kelas.unwrap_or_default().trim().to_string();

    if nama.is_empty() || nim.is_empty() || kelas.is_empty() {
        return Err("Nama, NIM, dan Kelas wajib diisi lengkap.".to_string());
    }

    let foto_opt: Option<Option<String>> = match payload.foto {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(s)) => Some(if s.is_empty() { None } else { Some(s) }),
        Some(_) => Some(None),
    };

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let target_id = if let Some(id) = payload.id.filter(|s| !s.trim().is_empty()) {
        Some(id)
    } else {
        conn.query_row("SELECT id FROM Profile ORDER BY createdAt DESC LIMIT 1", [], |r| {
            r.get(0)
        })
        .ok()
    };

    let final_id = if let Some(id) = target_id {
        if let Some(foto_val) = &foto_opt {
            conn.execute(
                "UPDATE Profile SET nama = ?1, nim = ?2, kelas = ?3, foto = ?4 WHERE id = ?5",
                params![nama, nim, kelas, foto_val, id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE Profile SET nama = ?1, nim = ?2, kelas = ?3 WHERE id = ?4",
                params![nama, nim, kelas, id],
            )
            .map_err(|e| e.to_string())?;
        }
        id
    } else {
        let new_id_val = new_id("prof");
        let now_ms = now_epoch_ms();
        conn.execute(
            "INSERT INTO Profile (id, nama, nim, kelas, foto, createdAt) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![new_id_val, nama, nim, kelas, foto_opt.flatten(), now_ms],
        )
        .map_err(|e| e.to_string())?;
        new_id_val
    };

    let profile = conn
        .query_row(
            "SELECT id, nama, nim, kelas, foto, createdAt FROM Profile WHERE id = ?1 LIMIT 1",
            params![final_id],
            map_profile_row,
        )
        .map_err(|e| e.to_string())?;

    Ok(json!({
        "success": true,
        "message": "Profil mahasiswa berhasil diperbarui.",
        "profile": profile
    }))
}
