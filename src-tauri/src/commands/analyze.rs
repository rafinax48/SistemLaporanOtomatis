use crate::gemini::{
    call_gemini_with_failover, get_gemini_config, DEFAULT_GEMINI_CANDIDATE_MODELS,
};
use crate::heuristics::{
    generate_single_image_explanation_fallback, get_posttest_heuristic, get_pretest_heuristic,
    inspect_student_artifacts,
};
use crate::paths::AppPaths;
use crate::AppState;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzePayload {
    pub step: Option<String>,
    pub materi: Option<String>,
    pub praktikum_nama: Option<String>,
    pub image: Option<Value>,
    pub images: Option<Value>,
    pub kode_program: Option<String>,
    pub user_notes: Option<String>,
    pub order: Option<i64>,
    pub section_prefix: Option<String>,
    pub caption: Option<String>,
}

fn normalize_image_part(raw_image: &str, paths: &AppPaths) -> Option<(String, String)> {
    let trimmed = raw_image.trim();
    if trimmed.is_empty() {
        return None;
    }

    if trimmed.starts_with("data:") {
        if let Some((head, data)) = trimmed.split_once(";base64,") {
            let mime = head.strip_prefix("data:").unwrap_or("image/png");
            if data.len() > 50 {
                return Some((mime.to_string(), data.to_string()));
            }
        }
    }

    if let Some(full_path) = paths.resolve_media_path(trimmed) {
        if let Ok(bytes) = std::fs::read(&full_path) {
            let ext = full_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("png")
                .to_ascii_lowercase();
            let mime = match ext.as_str() {
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                _ => "image/png",
            };
            return Some((mime.to_string(), BASE64.encode(&bytes)));
        }
    }

    if trimmed.len() > 100 && !trimmed.contains('/') && !trimmed.contains('\\') {
        return Some(("image/png".to_string(), trimmed.to_string()));
    }

    None
}

async fn call_gemini_native(
    state: &AppState,
    prompt: &str,
    images_input: &[String],
) -> crate::gemini::GeminiFailoverResult {
    let cfg = get_gemini_config(&state.db);
    if cfg.keys.is_empty() {
        return crate::gemini::GeminiFailoverResult {
            success: false,
            raw_text: None,
            data: None,
            model_used: None,
            key_number: None,
            key_masked: None,
            total_keys_configured: 0,
            attempts: Vec::new(),
            error_msg: Some(
                "Google Gemini API Key belum disetel. Masukkan API Key Anda di menu Pengaturan AI (⚙️)."
                    .to_string(),
            ),
        };
    }

    let mut parts = vec![json!({ "text": prompt })];
    for img in images_input {
        if let Some((mime, data)) = normalize_image_part(img, &state.paths) {
            parts.push(json!({
                "inlineData": {
                    "mimeType": mime,
                    "data": data
                }
            }));
        }
    }

    let mut candidate_models = vec![cfg.model_name.clone()];
    for m in DEFAULT_GEMINI_CANDIDATE_MODELS {
        let s = (*m).to_string();
        if !candidate_models.contains(&s) {
            candidate_models.push(s);
        }
    }

    call_gemini_with_failover(
        &cfg.keys,
        &candidate_models,
        vec![json!({ "parts": parts })],
        json!({ "temperature": 0.2, "topP": 0.95 }),
        35,
        true,
    )
    .await
}

#[tauri::command]
pub async fn analyze_laporan(
    state: State<'_, AppState>,
    payload: AnalyzePayload,
) -> Result<Value, String> {
    let step = payload.step.unwrap_or_default();
    let matakuliah = payload
        .praktikum_nama
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Informatika".to_string());
    let nama_materi = payload
        .materi
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Praktikum Laboratorium".to_string());
    let kode_program = payload.kode_program.unwrap_or_default();
    let user_notes = payload.user_notes.unwrap_or_default();

    let mut all_images: Vec<String> = Vec::new();
    let mut captions: Vec<String> = Vec::new();

    if let Some(Value::Array(arr)) = &payload.images {
        for item in arr {
            if let Some(s) = item.as_str().filter(|s| !s.is_empty()) {
                all_images.push(s.to_string());
            } else if let Some(obj) = item.as_object() {
                if let Some(u) = obj
                    .get("url")
                    .or_else(|| obj.get("image"))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    all_images.push(u.to_string());
                }
                if let Some(cap) = obj.get("caption").and_then(|v| v.as_str()).map(str::trim) {
                    if !cap.is_empty() {
                        captions.push(cap.to_string());
                    }
                }
            }
        }
    } else if let Some(single) = &payload.image {
        if let Some(s) = single.as_str().filter(|s| !s.is_empty()) {
            all_images.push(s.to_string());
        } else if let Some(obj) = single.as_object() {
            if let Some(u) = obj
                .get("url")
                .or_else(|| obj.get("image"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                all_images.push(u.to_string());
            }
            if let Some(cap) = obj.get("caption").and_then(|v| v.as_str()).map(str::trim) {
                if !cap.is_empty() {
                    captions.push(cap.to_string());
                }
            }
        }
    }

    let caption_lines = if captions.is_empty() {
        "Tidak ada caption manual".to_string()
    } else {
        captions
            .iter()
            .enumerate()
            .map(|(i, c)| format!("Screenshot #{}: {c}", i + 1))
            .collect::<Vec<_>>()
            .join("\n")
    };

    if step == "pretest" {
        let pretest_cap = if captions.is_empty() {
            "Lembar soal pretest praktikum terlampir".to_string()
        } else {
            captions
                .iter()
                .enumerate()
                .map(|(i, c)| format!("Gambar #{}: {c}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        };

        let prompt = format!(
            "Anda adalah asisten akademik laboratorium komputer FTI Universitas Ahmad Dahlan.\nMata Kuliah Praktikum: \"{matakuliah}\"\nMateri/Modul: \"{nama_materi}\"\n\nKeterangan Lembar Pretest dari Mahasiswa:\n{pretest_cap}\n\nTugas Anda:\n1. Analisis gambar screenshot lembar Pretest yang dilampirkan oleh mahasiswa secara teliti.\n2. Ekstraksi daftar pertanyaan/soal pretest yang tertulis pada gambar atau keterangan.\n3. Gunakan penomoran huruf abjad besar yang rapi: A., B., C.\n4. Jangan membuat pertanyaan acak di luar konteks mata kuliah {matakuliah}.\n\nBerikan respon HANYA dalam JSON format valid berikut:\n{{\n  \"pretestQ\": \"A. Soal pertama...\\\\nB. Soal kedua...\\\\nC. Soal ketiga...\"\n}}"
        );

        let ai_call = call_gemini_native(&state, &prompt, &all_images).await;
        if ai_call.success {
            if let Some(data) = &ai_call.data {
                if let Some(q) = data.get("pretestQ").or_else(|| data.get("raw")).and_then(|v| v.as_str()) {
                    return Ok(json!({
                        "success": true,
                        "isAi": true,
                        "modelUsed": ai_call.model_used,
                        "keyNumber": ai_call.key_number,
                        "keyMasked": ai_call.key_masked,
                        "totalKeysConfigured": ai_call.total_keys_configured,
                        "data": { "pretestQ": q }
                    }));
                }
            }
        }

        return Ok(json!({
            "success": true,
            "isAi": false,
            "aiWarning": ai_call.error_msg.unwrap_or_else(|| "Google Gemini API Key belum valid atau belum diisi. Menggunakan Smart Heuristic berbasis modul.".to_string()),
            "data": {
                "pretestQ": get_pretest_heuristic(&nama_materi, &matakuliah, &captions)
            }
        }));
    }

    if step == "laprak" {
        let kode_sec = if kode_program.trim().is_empty() {
            "(Tidak ada kode teks manual)"
        } else {
            &kode_program
        };
        let notes_sec = if user_notes.trim().is_empty() { "-" } else { &user_notes };

        let prompt = format!(
            "Anda adalah asisten laboratorium komputer FTI Universitas Ahmad Dahlan.\nMata Kuliah Praktikum: \"{matakuliah}\"\nTopik Materi: \"{nama_materi}\"\n\nKODE PROGRAM MAHASISWA:\n{kode_sec}\n\nKETERANGAN / CAPTION GAMBAR SCREENSHOT MAHASISWA:\n{caption_lines}\n\nCatatan Tambahan Mahasiswa: {notes_sec}\n\nINSTRUKSI STANDAR RUBRIK PENILAIAN SKOR 5 (NILAI MAKSIMAL & ANTI-AI SLOP):\nGAYA BAHASA: Tulis dengan gaya mahasiswa Teknik Informatika cerdas yang benar-benar melakukan praktikum di laboratorium komputer.\n- DILARANG menggunakan kata-kata klise AI: \"secara komprehensif\", \"menyelami\", \"membuktikan keandalan luar biasa\", \"dalam era digital saat ini\", \"harmonis\", dll.\n- WAJIB berakar pada fakta teknis nyata: sebut nama variabel, fungsi, modul, nilai input/output terminal riil, atau tombol GUI yang tampak pada kode/screenshot.\n- Jangan memuji tools/software secara berlebihan; gunakan nada ilmiah objektif dan faktual.\n\n1. BACA TERLEBIH DAHULU KODE PROGRAM & KETERANGAN / CAPTION GAMBAR YANG DIINPUTKAN:\n   - Amati nama modul, fungsi, variabel, alur perulangan/percabangan, serta pesan luaran terminal pada screenshot yang dilampirkan.\n   - \"laprakIntro\": Susun kalimat pengantar Sub-Bab 2.1 (1-2 kalimat) yang menyebutkan topik praktikum, modul/fungsi kode utama yang diuji, serta verifikasi luaran terminal.\n2. PEMBAHASAN SETIAP SCREENSHOT (ALUR & LUARAN TERMINAL):\n   - Untuk SETIAP gambar screenshot, buatkan \"caption\" resmi dan \"explanation\" (2-4 kalimat) yang WAJIB menguraikan:\n     a) Alur Eksekusi Program: pemanggilan fungsi spesifik dari kode, masukan uji, atau proses komputasi yang berlangsung.\n     b) Luaran Terminal / Output: nilai keluaran, pesan sukses, atau teks yang tampil di konsol terminal beserta validasinya.\n3. REFLEKSI ULASAN MAHASISWA (5 PILAR REALISTIS):\n   - \"laprakUlasan\": Draf ulasan refleksi mahasiswa memuat 5 pilar dengan kendala dan solusi teknis yang realistis (bukan \"tidak ada kendala\"):\n     1. Pembelajaran: Pemahaman konsep materi yang didapatkan.\n     2. Kendala: Kendala teknis nyata yang dihadapi (galat sintaks, dependensi pustaka, port, alokasi memori).\n     3. Solusi: Langkah konkret mengatasi kendala tersebut.\n     4. Hasil: Verifikasi kestabilan dan validitas luaran pengujian.\n     5. Temuan: Wawasan efisiensi / best practice algoritma.\n4. ALAT & BAHAN SERTA LANGKAH KERJA:\n   - \"laprakBahan\": Sebutkan hardware, OS, compiler/interpreter, dan software/tools nyata yang digunakan.\n   - \"laprakLangkah\": Daftar langkah kerja sistematis diawali tanda strip \"- \".\n\nFormatkan respon HANYA dalam JSON valid berikut:\n{{\n  \"laprakBahan\": [\"Perangkat Keras PC / Laptop\", \"Sistem Operasi Komputer\"],\n  \"laprakLangkah\": [\"- Menyiapkan lingkungan pengembangan...\"],\n  \"imageExplanations\": [{{\"order\": 1, \"caption\": \"Hasil Eksekusi dan Verifikasi Program pada Terminal\", \"explanation\": \"Berdasarkan tangkapan layar Gambar 2.1 di atas...\"}}],\n  \"laprakIntro\": \"Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi...\",\n  \"laprakAnalisis\": \"Berdasarkan pengujian dan analisis teknis terhadap kode program dan screenshot...\",\n  \"laprakUlasan\": \"1. Pembelajaran:\\\\n[Isi]\\\\n\\\\n2. Kendala:\\\\n[Isi]\\\\n\\\\n3. Solusi:\\\\n[Isi]\\\\n\\\\n4. Hasil:\\\\n[Isi]\\\\n\\\\n5. Temuan:\\\\n[Isi]\"\n}}"
        );

        let ai_call = call_gemini_native(&state, &prompt, &all_images).await;
        if ai_call.success {
            if let Some(data) = &ai_call.data {
                if data.get("laprakBahan").is_some()
                    || data.get("laprakLangkah").is_some()
                    || data.get("laprakAnalisis").is_some()
                {
                    let final_analisis = data
                        .get("laprakAnalisis")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("Hasil praktikum telah berhasil dieksekusi dan diverifikasi sesuai modul.");

                    let mut final_ulasan = data
                        .get("laprakUlasan")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    if final_ulasan.is_empty() {
                        if let Some(ref_obj) = data.get("laprakRefleksi") {
                            let get_f = |k: &str| ref_obj.get(k).and_then(|v| v.as_str()).unwrap_or("");
                            final_ulasan = format!(
                                "1. Pembelajaran:\n{}\n\n2. Kendala:\n{}\n\n3. Solusi:\n{}\n\n4. Hasil:\n{}\n\n5. Temuan:\n{}",
                                get_f("pembelajaran"),
                                get_f("kendala"),
                                get_f("solusi"),
                                get_f("hasil"),
                                get_f("temuan")
                            );
                        }
                    }

                    let bahan = data
                        .get("laprakBahan")
                        .filter(|v| v.is_array())
                        .cloned()
                        .unwrap_or_else(|| json!(["PC / Laptop", "Lingkungan Praktikum"]));

                    let langkah = data
                        .get("laprakLangkah")
                        .filter(|v| v.is_array())
                        .cloned()
                        .unwrap_or_else(|| {
                            json!([
                                "Menyiapkan lingkungan pengembangan perangkat lunak.",
                                "Mengimplementasikan instruksi sesuai modul praktikum.",
                                "Melakukan pengujian dan memverifikasi hasil eksekusi terminal."
                            ])
                        });

                    let img_exps = data
                        .get("imageExplanations")
                        .filter(|v| v.is_array())
                        .cloned()
                        .unwrap_or_else(|| json!([]));

                    return Ok(json!({
                        "success": true,
                        "isAi": true,
                        "modelUsed": ai_call.model_used,
                        "keyNumber": ai_call.key_number,
                        "keyMasked": ai_call.key_masked,
                        "totalKeysConfigured": ai_call.total_keys_configured,
                        "data": {
                            "laprakBahan": bahan,
                            "laprakLangkah": langkah,
                            "laprakIntro": data.get("laprakIntro").cloned().unwrap_or(Value::Null),
                            "laprakAnalisis": final_analisis,
                            "laprakUlasan": if final_ulasan.is_empty() { Value::Null } else { Value::String(final_ulasan) },
                            "imageExplanations": img_exps
                        }
                    }));
                }
            }
        }

        let inspection = inspect_student_artifacts(&matakuliah, &nama_materi, &kode_program, &captions);
        return Ok(json!({
            "success": true,
            "isAi": false,
            "aiWarning": ai_call.error_msg.unwrap_or_else(|| "Google Gemini API Key belum valid atau belum diisi. Menggunakan Mesin Analisis Kode & Gambar Deep Inspector (Standar SKOR 5).".to_string()),
            "data": inspection
        }));
    }

    if step == "posttest" {
        let kode_sec = if kode_program.trim().is_empty() {
            "Tidak disertakan kode teks"
        } else {
            &kode_program
        };
        let cap_sec = if captions.is_empty() {
            "Hasil eksekusi program tugas mandiri posttest".to_string()
        } else {
            caption_lines.clone()
        };

        let prompt = format!(
            "Anda adalah asisten laboratorium komputer FTI Universitas Ahmad Dahlan.\nMata Kuliah Praktikum: \"{matakuliah}\"\nTopik Materi: \"{nama_materi}\"\n\nKode Posttest:\n{kode_sec}\n\nKeterangan Screenshot Posttest:\n{cap_sec}\n\nTugas Anda (Standar Rubrik SKOR 5):\n1. Analisis screenshot hasil program dan kode Posttest mahasiswa secara mendalam.\n2. Jelaskan tujuan dan capaian pembelajaran mandiri dari program posttest yang dikerjakan tersebut secara spesifik mengacu pada kode dan outputnya.\n3. Buatkan \"imageExplanations\" untuk setiap screenshot posttest (caption dan pembahasan output).\n\nBerikan respon HANYA dalam format JSON valid:\n{{\n  \"posttestTujuan\": \"Tujuan dari pembuatan program posttest ini adalah...\",\n  \"imageExplanations\": [{{\"order\": 1, \"caption\": \"Hasil Output Program Posttest pada Terminal\", \"explanation\": \"Pada tangkapan layar Gambar 3.1 di atas, program posttest berhasil dieksekusi...\"}}]\n}}"
        );

        let ai_call = call_gemini_native(&state, &prompt, &all_images).await;
        if ai_call.success {
            if let Some(data) = &ai_call.data {
                if let Some(tujuan) = data.get("posttestTujuan").or_else(|| data.get("raw")).and_then(|v| v.as_str()) {
                    let img_exps = data
                        .get("imageExplanations")
                        .filter(|v| v.is_array())
                        .cloned()
                        .unwrap_or_else(|| json!([]));
                    return Ok(json!({
                        "success": true,
                        "isAi": true,
                        "modelUsed": ai_call.model_used,
                        "keyNumber": ai_call.key_number,
                        "keyMasked": ai_call.key_masked,
                        "totalKeysConfigured": ai_call.total_keys_configured,
                        "data": {
                            "posttestTujuan": tujuan,
                            "imageExplanations": img_exps
                        }
                    }));
                }
            }
        }

        let fallback = get_posttest_heuristic(&nama_materi, &matakuliah, Some(&kode_program), &captions);
        return Ok(json!({
            "success": true,
            "isAi": false,
            "aiWarning": ai_call.error_msg.unwrap_or_else(|| "Google Gemini API Key belum valid atau belum diisi.".to_string()),
            "data": fallback
        }));
    }

    if step == "image_explanation" {
        let target_order = payload.order.unwrap_or(1);
        let target_prefix = payload
            .section_prefix
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "2".to_string());
        let target_caption = payload
            .caption
            .filter(|s| !s.trim().is_empty())
            .or_else(|| captions.first().cloned())
            .unwrap_or_default();

        let target_imgs: Vec<String> = if let Some(single) = &payload.image {
            if let Some(s) = single.as_str().filter(|s| !s.is_empty()) {
                vec![s.to_string()]
            } else if let Some(u) = single.get("url").or_else(|| single.get("image")).and_then(|v| v.as_str()) {
                vec![u.to_string()]
            } else {
                all_images.iter().take(1).cloned().collect()
            }
        } else {
            all_images.iter().take(1).cloned().collect()
        };

        let cap_label = if target_caption.is_empty() {
            "Screenshot Hasil Pengujian Program"
        } else {
            &target_caption
        };
        let code_ctx = if kode_program.trim().is_empty() {
            String::new()
        } else {
            let truncated: String = kode_program.chars().take(1500).collect();
            format!("\nKode Program Terkait:\n```\n{truncated}\n```")
        };

        let prompt = format!(
            "Anda adalah asisten instruktur laboratorium FTI Universitas Ahmad Dahlan.\nMata Kuliah Praktikum: \"{matakuliah}\"\nMateri/Modul: \"{nama_materi}\"\nNomor Gambar Laporan: Gambar {target_prefix}.{target_order}\nCaption Awal Mahasiswa: \"{cap_label}\"{code_ctx}\n\nTugas Anda (Standar Rubrik SKOR 5 FTI UAD):\n1. Amati gambar screenshot yang dilampirkan oleh mahasiswa (antarmuka IDE, jendela editor, terminal konsol, web browser, grafik, atau software multimedia).\n2. Tuliskan pembahasan hasil screenshot yang formal, objektif, dan mendalam (1-2 paragraf padat).\n3. Pembahasan WAJIB secara eksplisit menguraikan:\n   a. Apa yang sedang ditampilkan pada layar/antarmuka kerja.\n   b. Alur tahapan pengujian atau alur eksekusi logika kode program.\n   c. Hasil luaran terminal/konsol atau respon sistem yang terlihat pada tangkapan layar, beserta validasi apakah pengujian berhasil tanpa galat/error.\n4. Buatkan juga rekomendasi caption resmi yang rapi jika caption awal masih kosong atau kurang formal.\n\nBerikan respon HANYA dalam JSON format valid:\n{{\n  \"caption\": \"Hasil Eksekusi Program ...\",\n  \"explanation\": \"Pada tangkapan layar Gambar {target_prefix}.{target_order} di atas, terlihat antarmuka ... Alur eksekusi program dimulai dari ... Luaran terminal membuktikan bahwa ...\"\n}}"
        );

        let ai_call = call_gemini_native(&state, &prompt, &target_imgs).await;
        if ai_call.success {
            if let Some(data) = &ai_call.data {
                if let Some(exp) = data.get("explanation").or_else(|| data.get("raw")).and_then(|v| v.as_str()) {
                    let cap_out = data
                        .get("caption")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            if target_caption.is_empty() {
                                format!("Hasil Eksekusi Program {target_order}")
                            } else {
                                target_caption.clone()
                            }
                        });
                    return Ok(json!({
                        "success": true,
                        "isAi": true,
                        "modelUsed": ai_call.model_used,
                        "keyNumber": ai_call.key_number,
                        "keyMasked": ai_call.key_masked,
                        "totalKeysConfigured": ai_call.total_keys_configured,
                        "data": {
                            "caption": cap_out,
                            "explanation": exp
                        }
                    }));
                }
            }
        }

        let fallback = generate_single_image_explanation_fallback(
            &matakuliah,
            &nama_materi,
            &target_prefix,
            target_order,
            &target_caption,
            Some(&kode_program),
        );
        return Ok(json!({
            "success": true,
            "isAi": false,
            "aiWarning": ai_call.error_msg.unwrap_or_else(|| "Google Gemini API Key belum valid atau belum diisi. Menggunakan analisis kontekstual akademik.".to_string()),
            "data": fallback
        }));
    }

    Err("Step tidak valid".to_string())
}
