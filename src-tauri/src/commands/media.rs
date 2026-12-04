use crate::AppState;
use rusqlite::params;
use std::path::PathBuf;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

fn resolve_report_file_path(
    state: &AppState,
    id: &str,
    file_type: &str,
) -> Result<PathBuf, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let mingguan: rusqlite::Result<(Option<String>, Option<String>)> = conn.query_row(
        "SELECT docxPath, pdfPath FROM LaporanMingguan WHERE id = ?1 LIMIT 1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    );

    let rel_path: Option<String> = match mingguan {
        Ok((docx_p, pdf_p)) => {
            if file_type.eq_ignore_ascii_case("pdf") {
                pdf_p
            } else {
                docx_p
            }
        }
        Err(_) => conn
            .query_row(
                "SELECT outputPath FROM Laporan WHERE id = ?1 LIMIT 1",
                params![id],
                |r| r.get(0),
            )
            .ok()
            .flatten(),
    };

    let rel = rel_path.ok_or_else(|| {
        format!("Dokumen format {} belum tersedia", file_type.to_ascii_uppercase())
    })?;

    let full_path = state
        .paths
        .resolve_media_path(&rel)
        .ok_or_else(|| "Path dokumen tidak valid".to_string())?;

    if !full_path.exists() {
        return Err("File fisik tidak ditemukan pada penyimpanan lokal".to_string());
    }

    Ok(full_path)
}

#[tauri::command]
pub fn read_report_file_bytes(
    state: State<'_, AppState>,
    id: String,
    file_type: String,
) -> Result<Vec<u8>, String> {
    let full_path = resolve_report_file_path(&state, &id, &file_type)?;
    std::fs::read(&full_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_local_media_bytes(
    state: State<'_, AppState>,
    rel_path: String,
) -> Result<Vec<u8>, String> {
    let full_path = state
        .paths
        .resolve_media_path(&rel_path)
        .ok_or_else(|| "Path media tidak valid".to_string())?;
    if !full_path.exists() {
        return Err("File tidak ditemukan".to_string());
    }
    std::fs::read(&full_path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn export_report_to_path(
    state: State<'_, AppState>,
    id: String,
    file_type: String,
    target_path: String,
) -> Result<(), String> {
    let src_path = resolve_report_file_path(&state, &id, &file_type)?;
    std::fs::copy(&src_path, &target_path).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn open_report_native(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    file_type: String,
) -> Result<(), String> {
    let full_path = resolve_report_file_path(&state, &id, &file_type)?;
    let path_str = full_path.to_string_lossy().to_string();
    app.opener()
        .open_path(path_str, None::<&str>)
        .map_err(|e| e.to_string())
}
