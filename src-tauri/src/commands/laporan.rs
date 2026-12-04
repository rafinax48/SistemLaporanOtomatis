use crate::commands::praktikum::map_laporan_row;
use crate::commands::profile::fetch_latest_profile;
use crate::db::{new_id, now_epoch_ms, read_datetime_iso};
use crate::models::LegacyLaporan;
use crate::AppState;
use rusqlite::params;
use serde::Deserialize;
use serde_json::{json, Value};
use std::process::Stdio;
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveOrFinalizePayload {
    pub praktikum_id: Option<String>,
    pub minggu_ke: Option<i64>,
    pub materi: Option<String>,
    pub tanggal: Option<String>,
    pub tempat: Option<String>,
    pub action: Option<String>,
    pub pretest_data: Option<Value>,
    pub laprak_data: Option<Value>,
    pub posttest_data: Option<Value>,
    pub final_filename: Option<String>,
}

#[tauri::command]
pub fn get_laporan(
    state: State<'_, AppState>,
    praktikum_id: String,
    minggu_ke: i64,
) -> Result<Value, String> {
    if praktikum_id.trim().is_empty() || minggu_ke < 1 {
        return Err("praktikumId dan mingguKe wajib disertakan".to_string());
    }

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT lm.*, p.nama AS praktikumNama, p.jadwal AS praktikumJadwal
             FROM LaporanMingguan lm
             LEFT JOIN Praktikum p ON p.id = lm.praktikumId
             WHERE lm.praktikumId = ?1 AND lm.mingguKe = ?2
             LIMIT 1",
        )
        .map_err(|e| e.to_string())?;

    let mut rows = stmt.query(params![praktikum_id, minggu_ke]).map_err(|e| e.to_string())?;
    if let Some(r) = rows.next().map_err(|e| e.to_string())? {
        let item = map_laporan_row(r).map_err(|e| e.to_string())?;
        let mut obj = serde_json::to_value(&item).map_err(|e| e.to_string())?;
        if let Some(map) = obj.as_object_mut() {
            let p_nama: Option<String> = r.get("praktikumNama").ok().flatten();
            let p_jadwal: Option<String> = r.get("praktikumJadwal").ok().flatten();
            map.insert("praktikumNama".into(), json!(p_nama));
            map.insert("praktikumJadwal".into(), json!(p_jadwal));
        }
        return Ok(obj);
    }

    Ok(Value::Null)
}

#[tauri::command]
pub fn get_or_create_laporan_bundle(
    state: State<'_, AppState>,
    praktikum_id: String,
    minggu_ke: i64,
) -> Result<Value, String> {
    if praktikum_id.trim().is_empty() || minggu_ke < 1 {
        return Err("Parameter praktikum atau minggu tidak valid.".to_string());
    }

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let (p_nama, p_total, p_jadwal, p_created): (String, i64, String, String) = conn
        .query_row(
            "SELECT nama, totalMinggu, jadwal, createdAt FROM Praktikum WHERE id = ?1 LIMIT 1",
            params![praktikum_id],
            |r| {
                Ok((
                    r.get("nama")?,
                    r.get("totalMinggu")?,
                    r.get("jadwal")?,
                    read_datetime_iso(r, "createdAt")?,
                ))
            },
        )
        .map_err(|_| "Praktikum tidak ditemukan.".to_string())?;

    let existing_laporan = conn
        .query_row(
            "SELECT * FROM LaporanMingguan WHERE praktikumId = ?1 AND mingguKe = ?2 LIMIT 1",
            params![praktikum_id, minggu_ke],
            map_laporan_row,
        )
        .ok();

    let laporan = match existing_laporan {
        Some(item) => item,
        None => {
            let new_lap_id = new_id("lap");
            let materi_default = format!("PRAKTIKUM {minggu_ke}: MODUL DAN IMPLEMENTASI");
            let now_ms = now_epoch_ms();
            conn.execute(
                "INSERT INTO LaporanMingguan (id, praktikumId, mingguKe, materi, tempat, status, updatedAt, createdAt)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'NOT_STARTED', ?6, ?7)",
                params![new_lap_id, praktikum_id, minggu_ke, materi_default, p_jadwal, now_ms, now_ms],
            )
            .map_err(|e| e.to_string())?;

            conn.query_row(
                "SELECT * FROM LaporanMingguan WHERE id = ?1 LIMIT 1",
                params![new_lap_id],
                map_laporan_row,
            )
            .map_err(|e| e.to_string())?
        }
    };

    let profile = fetch_latest_profile(&conn)?;

    Ok(json!({
        "praktikum": {
            "id": praktikum_id,
            "nama": p_nama,
            "totalMinggu": p_total,
            "jadwal": p_jadwal,
            "createdAt": p_created
        },
        "laporan": laporan,
        "profile": profile
    }))
}

#[tauri::command]
pub async fn save_or_finalize_laporan(
    state: State<'_, AppState>,
    payload: SaveOrFinalizePayload,
) -> Result<Value, String> {
    let praktikum_id = payload
        .praktikum_id
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "praktikumId dan mingguKe wajib ada".to_string())?;
    let minggu_ke = payload
        .minggu_ke
        .filter(|&m| m > 0)
        .ok_or_else(|| "praktikumId dan mingguKe wajib ada".to_string())?;

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let profile = fetch_latest_profile(&conn)?;
    let (prak_nama, prak_jadwal): (String, String) = conn
        .query_row(
            "SELECT nama, jadwal FROM Praktikum WHERE id = ?1 LIMIT 1",
            params![praktikum_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap_or_else(|_| ("Praktikum".to_string(), "Laboratorium Komputer".to_string()));

    let materi = payload
        .materi
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("Praktikum Minggu ke-{minggu_ke}"));
    let tanggal = payload
        .tanggal
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| chrono::Local::now().format("%d/%m/%Y").to_string());
    let tempat = payload
        .tempat
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| prak_jadwal.clone());

    let mut existing = conn
        .query_row(
            "SELECT * FROM LaporanMingguan WHERE praktikumId = ?1 AND mingguKe = ?2 LIMIT 1",
            params![praktikum_id, minggu_ke],
            map_laporan_row,
        )
        .ok();

    let mut pretest_images: Vec<Value> = Vec::new();
    let mut img_pretest = existing.as_ref().and_then(|e| e.img_pretest.clone());
    let mut pretest_q = existing.as_ref().and_then(|e| e.pretest_q.clone());

    if let Some(pd) = &payload.pretest_data {
        if let Some(arr) = pd.get("images").and_then(|v| v.as_array()) {
            pretest_images = arr.clone();
            img_pretest = Some(Value::Array(arr.clone()).to_string());
        } else if let Some(img_val) = pd.get("image") {
            img_pretest = img_val.as_str().map(str::to_string);
            if let Some(s) = img_val.as_str().filter(|s| !s.is_empty()) {
                pretest_images = vec![json!({ "order": 1, "image": s, "caption": "" })];
            }
        }
        if let Some(q_val) = pd.get("q") {
            pretest_q = q_val.as_str().map(str::to_string);
        }
    }

    let mut laprak_images: Vec<Value> = Vec::new();
    let mut laprak_codes: Vec<Value> = Vec::new();
    let mut img_laprak = existing.as_ref().and_then(|e| e.img_laprak.clone());
    let mut kode_program = existing.as_ref().and_then(|e| e.kode_program.clone());
    let mut laprak_bahan = existing.as_ref().and_then(|e| e.laprak_bahan.clone());
    let mut laprak_langkah = existing.as_ref().and_then(|e| e.laprak_langkah.clone());
    let mut laprak_analisis = existing.as_ref().and_then(|e| e.laprak_analisis.clone());
    let mut laprak_ulasan = existing.as_ref().and_then(|e| e.laprak_ulasan.clone());
    let mut laprak_intro = String::new();

    if let Some(ld) = &payload.laprak_data {
        if let Some(arr) = ld.get("images").and_then(|v| v.as_array()) {
            laprak_images = arr.clone();
            img_laprak = Some(Value::Array(arr.clone()).to_string());
        } else if let Some(img_val) = ld.get("image") {
            img_laprak = img_val.as_str().map(str::to_string);
            if let Some(s) = img_val.as_str().filter(|s| !s.is_empty()) {
                laprak_images = vec![json!({ "order": 1, "image": s, "caption": "" })];
            }
        }

        if let Some(arr) = ld.get("codes").and_then(|v| v.as_array()) {
            laprak_codes = arr.clone();
            kode_program = Some(Value::Array(arr.clone()).to_string());
        } else if let Some(kp_val) = ld.get("kodeProgram") {
            kode_program = kp_val.as_str().map(str::to_string);
            if let Some(s) = kp_val.as_str().filter(|s| !s.is_empty()) {
                laprak_codes = vec![json!({ "order": 1, "title": "Program Utama", "code": s })];
            }
        }

        if let Some(v) = ld.get("bahan") {
            laprak_bahan = Some(v.to_string());
        }
        if let Some(v) = ld.get("langkah") {
            laprak_langkah = Some(v.to_string());
        }
        if let Some(v) = ld.get("analisis") {
            laprak_analisis = v.as_str().map(str::to_string);
        }
        if let Some(v) = ld.get("ulasan") {
            laprak_ulasan = v.as_str().map(str::to_string);
        }
        if let Some(s) = ld.get("intro").and_then(|v| v.as_str()) {
            laprak_intro = s.to_string();
        }
    }

    let mut posttest_images: Vec<Value> = Vec::new();
    let mut posttest_codes: Vec<Value> = Vec::new();
    let mut img_posttest = existing.as_ref().and_then(|e| e.img_posttest.clone());
    let mut kode_posttest = existing.as_ref().and_then(|e| e.kode_posttest.clone());
    let mut posttest_tujuan = existing.as_ref().and_then(|e| e.posttest_tujuan.clone());

    if let Some(ptd) = &payload.posttest_data {
        if let Some(arr) = ptd.get("images").and_then(|v| v.as_array()) {
            posttest_images = arr.clone();
            img_posttest = Some(Value::Array(arr.clone()).to_string());
        } else if let Some(img_val) = ptd.get("image") {
            img_posttest = img_val.as_str().map(str::to_string);
            if let Some(s) = img_val.as_str().filter(|s| !s.is_empty()) {
                posttest_images = vec![json!({ "order": 1, "image": s, "caption": "" })];
            }
        }

        if let Some(arr) = ptd.get("codes").and_then(|v| v.as_array()) {
            posttest_codes = arr.clone();
            kode_posttest = Some(Value::Array(arr.clone()).to_string());
        } else if let Some(s) = ptd.get("kodeProgram").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            posttest_codes = vec![json!({ "order": 1, "title": "Program Posttest", "code": s })];
            kode_posttest = Some(Value::Array(posttest_codes.clone()).to_string());
        }

        if let Some(v) = ptd.get("tujuan") {
            posttest_tujuan = v.as_str().map(str::to_string);
        }
    }

    let final_filename = payload
        .final_filename
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| existing.take().and_then(|e| e.final_filename));

    let action = payload.action.as_deref().unwrap_or("SAVE_DRAFT");
    let status = if action == "FINALIZE" { "PROCESSING" } else { "DRAFT" };
    let now_ms = now_epoch_ms();

    let report_id: String = match conn
        .query_row(
            "SELECT id FROM LaporanMingguan WHERE praktikumId = ?1 AND mingguKe = ?2 LIMIT 1",
            params![praktikum_id, minggu_ke],
            |r| r.get::<_, String>(0),
        )
        .ok()
    {
        Some(existing_id) => {
            conn.execute(
                "UPDATE LaporanMingguan
                 SET materi = ?1, tanggal = ?2, tempat = ?3, status = ?4,
                     imgPretest = ?5, pretestQ = ?6,
                     imgLaprak = ?7, kodeProgram = ?8, laprakBahan = ?9, laprakLangkah = ?10, laprakAnalisis = ?11, laprakUlasan = ?12,
                     imgPosttest = ?13, kodePosttest = ?14, posttestTujuan = ?15,
                     finalFilename = ?16, updatedAt = ?17
                 WHERE id = ?18",
                params![
                    materi, tanggal, tempat, status,
                    img_pretest, pretest_q,
                    img_laprak, kode_program, laprak_bahan, laprak_langkah, laprak_analisis, laprak_ulasan,
                    img_posttest, kode_posttest, posttest_tujuan,
                    final_filename, now_ms, existing_id
                ],
            )
            .map_err(|e| e.to_string())?;
            existing_id
        }
        None => {
            let new_lap_id = new_id("lap");
            conn.execute(
                "INSERT INTO LaporanMingguan (
                    id, praktikumId, mingguKe, materi, tanggal, tempat, status,
                    imgPretest, pretestQ,
                    imgLaprak, kodeProgram, laprakBahan, laprakLangkah, laprakAnalisis, laprakUlasan,
                    imgPosttest, kodePosttest, posttestTujuan,
                    finalFilename, updatedAt, createdAt
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
                params![
                    new_lap_id, praktikum_id, minggu_ke, materi, tanggal, tempat, status,
                    img_pretest, pretest_q,
                    img_laprak, kode_program, laprak_bahan, laprak_langkah, laprak_analisis, laprak_ulasan,
                    img_posttest, kode_posttest, posttest_tujuan,
                    final_filename, now_ms, now_ms
                ],
            )
            .map_err(|e| e.to_string())?;
            new_lap_id
        }
    };

    if action == "SAVE_DRAFT" {
        let saved = conn
            .query_row(
                "SELECT * FROM LaporanMingguan WHERE id = ?1 LIMIT 1",
                params![report_id],
                map_laporan_row,
            )
            .map_err(|e| e.to_string())?;
        return Ok(json!({ "success": true, "item": saved }));
    }

    // FINALIZE: tulis JSON job dan jalankan generator.py di background
    let parse_json_array_or_empty = |opt_str: &Option<String>| -> Value {
        opt_str
            .as_deref()
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
            .filter(|v| v.is_array())
            .unwrap_or_else(|| Value::Array(Vec::new()))
    };

    let first_img_url = |arr: &[Value], legacy: &Option<String>| -> Value {
        arr.first()
            .and_then(|v| v.get("url").or_else(|| v.get("image")))
            .cloned()
            .or_else(|| legacy.as_ref().map(|s| Value::String(s.clone())))
            .unwrap_or(Value::Null)
    };

    let first_code_str = |arr: &[Value], legacy: &Option<String>| -> String {
        arr.first()
            .and_then(|v| v.get("code"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .or_else(|| legacy.clone())
            .unwrap_or_default()
    };

    let job_data = json!({
        "nama_laporan": prak_nama,
        "materi": materi,
        "tanggal": tanggal,
        "tempat": tempat,
        "nama_mahasiswa": profile.as_ref().map(|p| p.nama.as_str()).unwrap_or("Mahasiswa"),
        "nim": profile.as_ref().map(|p| p.nim.as_str()).unwrap_or("-"),
        "kelas": profile.as_ref().map(|p| p.kelas.as_str()).unwrap_or("-"),
        "pretest_q": pretest_q,
        "images_pretest": pretest_images,
        "img_pretest": first_img_url(&pretest_images, &img_pretest),
        "images_laprak": laprak_images,
        "img_laprak": first_img_url(&laprak_images, &img_laprak),
        "codes_laprak": laprak_codes,
        "kode_program": first_code_str(&laprak_codes, &kode_program),
        "laprak_bahan": parse_json_array_or_empty(&laprak_bahan),
        "laprak_langkah": parse_json_array_or_empty(&laprak_langkah),
        "laprak_analisis": laprak_analisis,
        "laprak_intro": laprak_intro,
        "laprak_ulasan": laprak_ulasan.unwrap_or_default(),
        "images_posttest": posttest_images,
        "img_posttest": first_img_url(&posttest_images, &img_posttest),
        "codes_posttest": posttest_codes,
        "kode_posttest": first_code_str(&posttest_codes, &None),
        "posttest_tujuan": posttest_tujuan,
        "final_filename": final_filename.clone().unwrap_or_else(|| format!("Laporan_{prak_nama}_Minggu_{minggu_ke}"))
    });

    std::fs::create_dir_all(&state.paths.uploads_dir).map_err(|e| e.to_string())?;
    let job_file = state
        .paths
        .uploads_dir
        .join(format!("job_final_{report_id}.json"));
    std::fs::write(&job_file, job_data.to_string()).map_err(|e| e.to_string())?;

    let python_script = state.paths.generator_script.clone();
    let template_docx = state.paths.template_docx.clone();
    let outputs_dir = state.paths.outputs_dir.clone();
    let uploads_dir = state.paths.uploads_dir.clone();
    let root_dir = state.paths.root_dir.clone();
    let db_path = state.db.path().to_path_buf();
    let rep_id_clone = report_id.clone();
    let fallback_name = final_filename.clone();

    tokio::spawn(async move {
        let python_exe = resolve_python_executable();
        let mut cmd = tokio::process::Command::new(&python_exe);
        cmd.arg(&python_script)
            .arg(&job_file)
            .current_dir(&root_dir)
            .env("LAPRAK_TEMPLATE_PATH", &template_docx)
            .env("LAPRAK_OUTPUT_DIR", &outputs_dir)
            .env("LAPRAK_UPLOAD_DIR", &uploads_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

        let output_res = cmd.output().await;

        let _ = std::fs::remove_file(&job_file);

        let Ok(conn) = crate::db::Database::new(db_path).and_then(|d| d.connect()) else {
            return;
        };

        match output_res {
            Ok(out) if out.status.success() => {
                let stdout_str = String::from_utf8_lossy(&out.stdout);
                let mut result_json: Option<Value> = None;
                for line in stdout_str.trim().lines().rev() {
                    if let Ok(parsed) = serde_json::from_str::<Value>(line.trim()) {
                        if parsed.get("docxPath").is_some() {
                            result_json = Some(parsed);
                            break;
                        }
                    }
                }

                let docx_path = result_json
                    .as_ref()
                    .and_then(|v| v.get("docxPath"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let pdf_path = result_json
                    .as_ref()
                    .and_then(|v| v.get("pdfPath"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let final_fn = result_json
                    .as_ref()
                    .and_then(|v| v.get("filename"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string)
                    .or(fallback_name);

                let _ = conn.execute(
                    "UPDATE LaporanMingguan SET status = 'COMPLETED', docxPath = ?1, pdfPath = ?2, finalFilename = ?3, updatedAt = ?4 WHERE id = ?5",
                    params![docx_path, pdf_path, final_fn, now_epoch_ms(), rep_id_clone],
                );
            }
            Ok(out) => {
                let stderr_str = String::from_utf8_lossy(&out.stderr);
                let msg = format!("python={python_exe}\nstatus={}\nstderr={stderr_str}", out.status);
                eprintln!("generator.py failed: {msg}");
                let _ = std::fs::write(uploads_dir.join("generator_last_error.log"), msg);
                let _ = conn.execute(
                    "UPDATE LaporanMingguan SET status = 'FAILED', updatedAt = ?1 WHERE id = ?2",
                    params![now_epoch_ms(), rep_id_clone],
                );
            }
            Err(err) => {
                let msg = format!("python={python_exe}\nspawn_error={err}");
                eprintln!("Failed to spawn python generator.py: {msg}");
                let _ = std::fs::write(uploads_dir.join("generator_last_error.log"), msg);
                let _ = conn.execute(
                    "UPDATE LaporanMingguan SET status = 'FAILED', updatedAt = ?1 WHERE id = ?2",
                    params![now_epoch_ms(), rep_id_clone],
                );
            }
        }
    });

    Ok(json!({
        "success": true,
        "message": "Pembuatan dokumen laporan sedang berlangsung di background.",
        "id": report_id
    }))
}

/// Resolve a working Python interpreter that has `python-docx`, `Pillow`, and `python-dotenv`
/// installed, skipping Windows Store App Execution Alias stubs and MSYS2 Python without packages.
fn resolve_python_executable() -> String {
    if let Ok(explicit) = std::env::var("LAPRAK_PYTHON_PATH") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() && std::path::Path::new(trimmed).exists() {
            return trimmed.to_string();
        }
    }

    let mut candidates: Vec<std::path::PathBuf> = Vec::new();

    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(&local_app_data);
        candidates.push(base.join("Python").join("bin").join("python.exe"));
        for ver in ["Python314", "Python313", "Python312", "Python311", "Python310"] {
            candidates.push(base.join("Programs").join("Python").join(ver).join("python.exe"));
        }
    }

    for ver in ["Python314", "Python313", "Python312", "Python311"] {
        candidates.push(std::path::PathBuf::from(format!("C:\\{ver}\\python.exe")));
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let exe = dir.join("python.exe");
            let exe_str = exe.to_string_lossy().to_ascii_lowercase();
            if exe_str.contains("windowsapps") {
                continue;
            }
            if !candidates.contains(&exe) {
                candidates.push(exe);
            }
        }
    }

    let mut first_existing: Option<std::path::PathBuf> = None;
    for cand in candidates {
        if !cand.is_file() {
            continue;
        }
        if first_existing.is_none() {
            first_existing = Some(cand.clone());
        }

        let mut probe = std::process::Command::new(&cand);
        probe
            .args(["-c", "import docx, PIL, dotenv"])
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            probe.creation_flags(0x08000000);
        }
        if let Ok(status) = probe.status() {
            if status.success() {
                return cand.to_string_lossy().into_owned();
            }
        }
    }

    first_existing
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "python".to_string())
}

#[tauri::command]
pub fn list_legacy_reports(state: State<'_, AppState>) -> Result<Vec<LegacyLaporan>, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT * FROM Laporan ORDER BY createdAt DESC LIMIT 20")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(LegacyLaporan {
                id: r.get("id")?,
                nama_laporan: r.get("namaLaporan")?,
                materi: r.get("materi")?,
                tanggal: r.get("tanggal")?,
                tempat: r.get("tempat")?,
                img_pretest: r.get("imgPretest")?,
                img_laprak: r.get("imgLaprak")?,
                img_posttest: r.get("imgPosttest")?,
                kode_program: r.get("kodeProgram")?,
                status: r.get("status")?,
                output_path: r.get("outputPath")?,
                created_at: read_datetime_iso(r, "createdAt")?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut list = Vec::new();
    for item in rows {
        list.push(item.map_err(|e| e.to_string())?);
    }
    Ok(list)
}
