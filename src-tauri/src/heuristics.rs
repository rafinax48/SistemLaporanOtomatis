use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashSet;

fn push_unique(list: &mut Vec<String>, item: String) {
    if !item.is_empty() && !list.contains(&item) {
        list.push(item);
    }
}

pub fn get_pretest_heuristic(materi: &str, praktikum_nama: &str, captions: &[String]) -> String {
    let filtered: Vec<&String> = captions.iter().filter(|c| !c.trim().is_empty()).collect();
    if !filtered.is_empty() {
        let prefix_re = Regex::new(r"(?i)^(?:soal|pertanyaan|[a-z0-9.\-\s]+:)").ok();
        let questions: Vec<String> = filtered
            .iter()
            .enumerate()
            .map(|(idx, cap)| {
                let letter = ((b'A' + (idx as u8).min(25)) as char).to_string();
                let clean = match &prefix_re {
                    Some(re) => re.replace(cap, "").trim().to_string(),
                    None => cap.trim().to_string(),
                };
                if clean.len() > 5 {
                    format!("{letter}. {clean}")
                } else {
                    format!("{letter}. Uraikan penjelasan mengenai {}!", if clean.is_empty() { "topik pengujian" } else { &clean })
                }
            })
            .collect();
        return questions.join("\n");
    }

    let combined = format!("{praktikum_nama} {materi}").to_ascii_lowercase();

    if combined.contains("keamanan") || combined.contains("security") || combined.contains("kripto") || combined.contains("crypto") {
        return "A. Jelaskan konsep dasar CIA Triad (Confidentiality, Integrity, Availability) dalam keamanan sistem komputer!\nB. Uraikan perbedaan antara algoritma enkripsi simetris (seperti AES/DES) dengan asimetris (seperti RSA)!\nC. Apa fungsi kriptografi hash (seperti SHA-256) dalam memvalidasi keaslian dan integritas data?".to_string();
    }
    if combined.contains("jaringan") || combined.contains("network") || combined.contains("cisco") {
        return "A. Jelaskan fungsi dari masing-masing lapisan pada model referensi OSI 7 Layer!\nB. Bagaimana mekanisme pembagian subnet mask dan perhitungan IP Address pada topologi laboratorium?\nC. Jelaskan perbedaan cara kerja transmisi data antara protokol TCP (connection-oriented) dan UDP (connectionless)!".to_string();
    }
    if combined.contains("basis data") || combined.contains("database") || combined.contains("sql") {
        return "A. Jelaskan perbedaan mendasar antara Data Definition Language (DDL) dan Data Manipulation Language (DML)!\nB. Uraikan konsep relasi antar tabel (Primary Key & Foreign Key) serta tujuannya dalam integritas data!\nC. Mengapa normalisasi data hingga 3NF diperlukan dalam perancangan database laboratorium?".to_string();
    }
    if combined.contains("web") || combined.contains("frontend") || combined.contains("backend") {
        return "A. Jelaskan siklus kerja request-response antara client browser dan server melalui protokol HTTP/HTTPS!\nB. Bagaimana peran Document Object Model (DOM) dalam interaksi halaman web menggunakan JavaScript?\nC. Jelaskan perbedaan arsitektur web client-side rendering dengan server-side rendering!".to_string();
    }
    if combined.contains("sistem operasi") || combined.contains("os") || combined.contains("linux") {
        return "A. Jelaskan siklus hidup proses (Running, Ready, Blocked) di dalam kernel sistem operasi!\nB. Bagaimana mekanisme kerja virtual memory dan paging dalam alokasi memori fisik komputer?\nC. Uraikan hierarki permission berkas (read, write, execute) pada sistem operasi UNIX/Linux!".to_string();
    }

    let judul = if !materi.trim().is_empty() {
        materi.trim()
    } else if !praktikum_nama.trim().is_empty() {
        praktikum_nama.trim()
    } else {
        "praktikum ini"
    };

    format!(
        "A. Jelaskan prinsip dasar teoritis yang melandasi materi {judul}!\nB. Sebutkan sintaks atau modul perangkat lunak utama yang diimplementasikan pada praktikum ini!\nC. Bagaimana alur logika algoritma yang diterapkan untuk menghasilkan keluaran yang valid pada lembar kerja praktikum ini?"
    )
}

pub fn inspect_student_artifacts(
    praktikum_nama: &str,
    materi: &str,
    kode_program: &str,
    captions: &[String],
) -> Value {
    let combined = format!("{praktikum_nama} {materi}").to_ascii_lowercase();
    let code_raw = kode_program.trim();
    let code_lower = code_raw.to_ascii_lowercase();

    let is_keamanan = combined.contains("keamanan") || combined.contains("security") || combined.contains("kripto") || combined.contains("crypto");
    let is_jaringan = combined.contains("jaringan") || combined.contains("network") || combined.contains("cisco");
    let is_basis_data = combined.contains("basis data") || combined.contains("database") || combined.contains("sql");
    let is_multimedia = combined.contains("multimedia") || combined.contains("audio") || combined.contains("video") || combined.contains("animasi") || combined.contains("blender") || combined.contains("maya");
    let is_nlp = combined.contains("bahasa") || combined.contains("nlp") || combined.contains("text") || combined.contains("token") || combined.contains("stemming");
    let is_deep_learning = combined.contains("mendalam") || combined.contains("deep") || combined.contains("neural") || combined.contains("cnn") || combined.contains("lstm");
    let is_web = combined.contains("web") || combined.contains("frontend") || combined.contains("backend") || code_lower.contains("<?php");

    let lang_name: String;
    let compiler_runtime: String;
    let editor_ide: String;
    let mut libraries: Vec<String> = Vec::new();
    let mut functions: Vec<String> = Vec::new();
    let mut print_outputs: Vec<String> = Vec::new();
    let mut code_titles: Vec<String> = Vec::new();

    if let Ok(re) = Regex::new(r"(?://|#|--)\s*([A-Za-z0-9_\-\s:]{4,60})") {
        for cap in re.captures_iter(code_raw).take(3) {
            if let Some(m) = cap.get(1) {
                push_unique(&mut code_titles, m.as_str().trim().to_string());
            }
        }
    }

    let has_real_python = code_lower.contains("def ")
        || code_lower.contains("import ")
        || code_lower.contains("print(")
        || code_lower.contains("hashlib")
        || code_lower.contains("socket")
        || code_lower.contains("elif ")
        || code_lower.contains("__name__");

    let has_real_sql = code_lower.contains("create table")
        || code_lower.contains("select ")
        || code_lower.contains("insert into")
        || code_lower.contains("alter table")
        || (code_lower.contains("from ") && code_lower.contains("where "));

    let has_real_java = code_lower.contains("public class") || code_lower.contains("system.out.print");

    if has_real_python || is_keamanan || is_nlp || is_deep_learning {
        if is_nlp {
            lang_name = "Python 3.x (Natural Language Processing)".to_string();
            compiler_runtime = "Interpreter Python 3.10+ (Lingkungan NLP & Data Science)".to_string();
            editor_ide = "Visual Studio Code / Jupyter Notebook / Google Colab".to_string();
            if code_lower.contains("nltk") { push_unique(&mut libraries, "NLTK".into()); }
            if code_lower.contains("sastrawi") { push_unique(&mut libraries, "PySastrawi".into()); }
            if code_lower.contains("spacy") { push_unique(&mut libraries, "SpaCy".into()); }
            if code_lower.contains("sklearn") { push_unique(&mut libraries, "Scikit-Learn (TF-IDF)".into()); }
            if libraries.is_empty() {
                libraries.extend(["NLTK".into(), "PySastrawi".into(), "Regex".into()]);
            }
        } else if is_deep_learning {
            lang_name = "Python 3.x (Deep Learning Framework)".to_string();
            compiler_runtime = "Interpreter Python 3.10+ dengan Akselerasi GPU CUDA".to_string();
            editor_ide = "Google Colab / Jupyter Lab / Visual Studio Code".to_string();
            if code_lower.contains("torch") { push_unique(&mut libraries, "PyTorch".into()); }
            if code_lower.contains("tensorflow") || code_lower.contains("keras") { push_unique(&mut libraries, "TensorFlow / Keras".into()); }
            if code_lower.contains("numpy") { push_unique(&mut libraries, "NumPy".into()); }
            if code_lower.contains("matplotlib") { push_unique(&mut libraries, "Matplotlib".into()); }
            if libraries.is_empty() {
                libraries.extend(["TensorFlow".into(), "Keras".into(), "NumPy".into()]);
            }
        } else {
            lang_name = "Python 3.x".to_string();
            compiler_runtime = "Interpreter Python 3.x (Python Runtime)".to_string();
            editor_ide = "Visual Studio Code / Terminal Linux / Windows".to_string();
        }

        if let Ok(re) = Regex::new(r"(?m)(?:^[ \t]*import[ \t]+([^\r\n]+)|^[ \t]*from[ \t]+([a-zA-Z0-9_]+)[ \t]+import)") {
            let skip: HashSet<&str> = ["as", "from", "import", "def"].into_iter().collect();
            for cap in re.captures_iter(code_raw) {
                let src = cap.get(2).or_else(|| cap.get(1)).map(|m| m.as_str()).unwrap_or("");
                for part in src.split(',') {
                    let word: String = part.trim().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                    if !word.is_empty() && !skip.contains(word.as_str()) {
                        push_unique(&mut libraries, word);
                    }
                }
            }
        }

        if libraries.is_empty() && is_keamanan {
            if code_lower.contains("sha") || code_lower.contains("hash") {
                libraries.push("hashlib".into());
            } else if code_lower.contains("caesar") || code_lower.contains("cipher") {
                libraries.push("Modul Kriptografi Klasik".into());
            } else {
                libraries.push("hashlib".into());
            }
        }

        if let Ok(re) = Regex::new(r"def\s+([a-zA-Z0-9_]{3,35})\s*\(") {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1) {
                    let name = m.as_str();
                    if !name.starts_with("__") {
                        push_unique(&mut functions, name.to_string());
                    }
                }
            }
        }

        if let Ok(re) = Regex::new(r#"print\s*\(\s*(?:f?["']([^"'\\]{3,50})["']|([a-zA-Z0-9_]+))"#) {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1).or_else(|| cap.get(2)) {
                    push_unique(&mut print_outputs, m.as_str().trim().to_string());
                }
            }
        }
    } else if is_multimedia {
        lang_name = "Multimedia & Grafika Komputer".to_string();
        compiler_runtime = "Software Pengolah Audio-Visual & Rendering 2D/3D (Adobe Premiere / Photoshop / Audacity / Maya / Blender)".to_string();
        editor_ide = "Visual Studio Code / Adobe Creative Cloud / Blender Studio / Web Browser".to_string();
        if code_lower.contains("canvas") || code_lower.contains("<script") || code_lower.contains("three") {
            push_unique(&mut libraries, "Three.js / HTML5 Canvas".into());
        }
        if code_lower.contains("mel") || code_lower.contains("maya") {
            push_unique(&mut libraries, "Maya Embedded Language (MEL)".into());
        }
        if libraries.is_empty() {
            libraries.extend(["Adobe Premiere Pro".into(), "Audacity Audio Editor".into(), "Blender 3D".into(), "Photoshop".into()]);
        }
    } else if is_web {
        lang_name = if code_lower.contains("<?php") { "PHP 8.x & JavaScript" } else { "JavaScript / Node.js" }.to_string();
        compiler_runtime = "Web Server Apache / Nginx & Node.js Runtime (XAMPP Control Panel)".to_string();
        editor_ide = "Visual Studio Code / Web Browser Google Chrome / Postman".to_string();
        if code_lower.contains("session") { push_unique(&mut libraries, "Manajemen Session PHP".into()); }
        if code_lower.contains("pdo") || code_lower.contains("mysqli") { push_unique(&mut libraries, "Ekstensi Database MySQLi / PDO".into()); }
        if code_lower.contains("json") { push_unique(&mut libraries, "JSON Parser & REST API".into()); }
        if libraries.is_empty() {
            libraries.extend(["PHP 8.x".into(), "MySQL Database".into(), "Bootstrap / Tailwind CSS".into()]);
        }
    } else if has_real_sql || is_basis_data {
        lang_name = "SQL (Structured Query Language)".to_string();
        compiler_runtime = "RDBMS MySQL / MariaDB Server 8.0+".to_string();
        editor_ide = "phpMyAdmin / DBeaver / MySQL Workbench / Terminal SQL".to_string();
        if code_lower.contains("create table") { push_unique(&mut libraries, "Perintah DDL (CREATE TABLE)".into()); }
        if code_lower.contains("insert into") { push_unique(&mut libraries, "Perintah DML (INSERT INTO)".into()); }
        if code_lower.contains("select ") { push_unique(&mut libraries, "Kueri DML (SELECT)".into()); }
        if code_lower.contains("where ") { push_unique(&mut libraries, "Klausa Filtering (WHERE)".into()); }
        if let Ok(re) = Regex::new(r"(?i)create\s+table\s+([a-zA-Z0-9_]+)") {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1) {
                    push_unique(&mut functions, format!("Tabel {}", m.as_str()));
                }
            }
        }
    } else if has_real_java {
        lang_name = "Java (JDK)".to_string();
        compiler_runtime = "Java Development Kit (JDK 17+) / JVM".to_string();
        editor_ide = "IntelliJ IDEA / Eclipse / Visual Studio Code".to_string();
    } else {
        lang_name = if code_lower.contains("cout") || code_lower.contains("std::") { "C++" } else { "C/C++" }.to_string();
        compiler_runtime = "Compiler C++ (MinGW GCC / Clang / Dev-C++)".to_string();
        editor_ide = "Visual Studio Code / Dev-C++ / Code::Blocks".to_string();
        if let Ok(re) = Regex::new(r#"#include\s*[<"]([^>"]+)[>"]"#) {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1) {
                    push_unique(&mut libraries, format!("<{}>", m.as_str()));
                }
            }
        }
        if let Ok(re) = Regex::new(r"\b(?:void|int|float|double|char|string|bool|auto)\s+([a-zA-Z0-9_]{3,30})\s*\(") {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1) {
                    if m.as_str() != "main" {
                        push_unique(&mut functions, m.as_str().to_string());
                    }
                }
            }
        }
        if let Ok(re) = Regex::new(r#"cout\s*<<\s*["']([^"'\\]{3,45})["']"#) {
            for cap in re.captures_iter(code_raw) {
                if let Some(m) = cap.get(1) {
                    push_unique(&mut print_outputs, m.as_str().trim().to_string());
                }
            }
        }
    }

    let mut tools = vec![
        "Perangkat Keras PC / Laptop".to_string(),
        "Sistem Operasi Komputer (Linux / Windows)".to_string(),
        compiler_runtime,
        editor_ide.clone(),
    ];
    if !libraries.is_empty() {
        let libs_join: Vec<String> = libraries.iter().take(4).cloned().collect();
        tools.push(format!("Pustaka & Modul: {}", libs_join.join(", ")));
    }
    if is_keamanan {
        tools.push("Perangkat Analisis Keamanan & Kriptografi (Toolkit Keamanan)".into());
    } else if is_jaringan {
        tools.push("Wireshark Protocol Analyzer / Cisco Packet Tracer".into());
    } else if is_basis_data {
        tools.push("Modul Praktikum Basis Data FTI UAD".into());
    } else if is_multimedia {
        tools.push("Aplikasi Desain & Pengolah Audio-Visual (Audacity / Blender / Premiere)".into());
    } else if is_nlp {
        tools.push("Corpus Teks & Pustaka NLP (NLTK / Sastrawi)".into());
    } else if is_deep_learning {
        tools.push("Dataset Pelatihan Model & Akselerator GPU CUDA".into());
    } else if is_web {
        tools.push("RDBMS MySQL & Postman API Client".into());
    }

    let matkul_label = if praktikum_nama.trim().is_empty() { "Informatika" } else { praktikum_nama.trim() };
    let materi_label = if materi.trim().is_empty() { "Praktikum" } else { materi.trim() };

    let mut steps = Vec::new();
    steps.push(format!("Menyiapkan lingkungan pengembangan {lang_name} pada PC/Laptop dan membuka {editor_ide}."));
    if !libraries.is_empty() {
        let libs_join: Vec<String> = libraries.iter().take(3).cloned().collect();
        steps.push(format!("Memastikan modul dan pustaka kerja ({}) telah siap dan diimpor ke dalam berkas program.", libs_join.join(", ")));
    } else {
        steps.push(format!("Membuat file lembar kerja baru sesuai prosedur modul praktikum \"{materi_label}\"."));
    }

    if !functions.is_empty() {
        let fn_names: Vec<String> = functions
            .iter()
            .take(3)
            .map(|f| if f.starts_with("Tabel") { f.clone() } else { format!("'{f}()'") })
            .collect();
        steps.push(format!("Mengimplementasikan struktur logika algoritma dengan mendefinisikan {} untuk memproses data masukan pengujian.", fn_names.join(" dan ")));
    } else if lang_name.contains("SQL") {
        steps.push("Menuliskan baris instruksi kueri DDL dan DML secara terstruktur untuk memanipulasi entitas data laboratorium.".into());
    } else {
        let title_ref = code_titles.first().map(|t| format!(" ({t})")).unwrap_or_default();
        steps.push(format!("Menuliskan baris instruksi program{title_ref} secara terstruktur sesuai prosedur modul praktikum."));
    }

    if let Some(first_out) = print_outputs.first() {
        steps.push(format!("Menjalankan program dan memasukkan data uji (parameter/pesan: \"{first_out}\") untuk menguji alur eksekusi."));
    } else {
        steps.push("Melakukan eksekusi program pada konsol terminal dengan parameter masukan sesuai skenario praktikum.".into());
    }

    if !captions.is_empty() {
        let cap_list: Vec<String> = captions
            .iter()
            .take(2)
            .enumerate()
            .map(|(i, c)| format!("Gambar 2.{}: {c}", i + 1))
            .collect();
        steps.push(format!("Mengamati dan memverifikasi hasil eksekusi keluaran terminal sesuai tangkapan layar ({}) guna memastikan algoritma berjalan valid.", cap_list.join("; ")));
    } else {
        steps.push("Mengamati dan memverifikasi hasil keluaran (output) pada terminal konsol (Gambar 2.1) untuk memastikan seluruh instruksi dieksekusi tanpa galat.".into());
    }
    steps.push("Mendokumentasikan tangkapan layar (screenshot) bukti hasil eksekusi program ke dalam lembar laporan praktikum.".into());

    let fungsi_ulasan = if !functions.is_empty() {
        let fn_list: Vec<String> = functions
            .iter()
            .take(3)
            .map(|f| if f.starts_with("Tabel") { f.clone() } else { format!("`{f}()`") })
            .collect();
        format!(" Pada implementasi program, {} berperan utama dalam mengeksekusi logika algoritma, di mana pemrosesan data dilakukan secara terstruktur.", fn_list.join(", "))
    } else if !libraries.is_empty() {
        let lib_list: Vec<String> = libraries.iter().take(3).cloned().collect();
        format!(" Pemanfaatan pustaka {} memfasilitasi komputasi data secara efisien dan modular.", lib_list.join(", "))
    } else {
        String::new()
    };

    let output_ulasan = if !captions.is_empty() {
        let cap_ref: Vec<String> = captions.iter().take(2).cloned().collect();
        format!(" Bukti tangkapan layar ({}) memperlihatkan bahwa luaran program pada konsol terminal telah sesuai dengan spesifikasi permasalahan yang diujikan.", cap_ref.join("; "))
    } else if !print_outputs.is_empty() {
        let out_ref: Vec<String> = print_outputs.iter().take(2).cloned().collect();
        format!(" Keluaran program pada terminal (menampilkan respon: \"{}\") membuktikan bahwa alur kontrol algoritma bekerja secara valid.", out_ref.join(" / "))
    } else {
        " Hasil eksekusi pada antarmuka terminal membuktikan bahwa luaran program berjalan konsisten dan tidak ditemukan indikasi galat sintaksis maupun runtime.".to_string()
    };

    let pembelajaran_text = format!(
        "Melalui pelaksanaan praktikum pada mata kuliah \"{matkul_label}\" dengan materi \"{materi_label}\", mahasiswa memahami struktur komputasi dan kaidah implementasi program berbasis {lang_name}.{fungsi_ulasan} Mahasiswa mampu mengaitkan struktur data masukan dengan respon keluaran terminal secara analitis."
    );

    let kendala_text = if is_keamanan {
        "Kendala teknis yang dihadapi adalah penyesuaian format encoding biner pada algoritma kriptografi serta sinkronisasi penanganan kunci enkripsi/dekripsi agar luaran digest hash tidak mengalami mismatch."
    } else if is_basis_data {
        "Kendala yang ditemui meliputi perancangan constraint integritas referensial antar entitas relasional dan optimasi klausul penggabungan tabel (JOIN) agar kueri tidak menghasilkan data duplikat."
    } else if is_multimedia {
        "Kendala yang dihadapi adalah penyesuaian resolusi rendering, sinkronisasi timeline layer audio-visual, serta keterbatasan kapasitas komputasi perangkat saat proses ekspor aset media."
    } else if is_nlp {
        "Kendala yang ditemui mencakup penanganan karakter non-alfanumerik pada tahapan pembersihan teks (cleansing) serta penyesuaian korpus stopword bahasa Indonesia agar tokenisasi tetap mempertahankan konteks makna kalimat."
    } else if is_deep_learning {
        "Kendala yang dialami adalah terjadinya overfitting pada iterasi awal pelatihan model serta penyesuaian ukuran batch (batch size) agar tidak melampaui memori VRAM GPU."
    } else {
        "Pada tahap awal pengujian, kendala teknis yang dihadapi mencakup penyesuaian dependensi runtime lingkungan kerja serta verifikasi penanganan tipe data masukan agar tidak memicu eksepsi saat kompilasi."
    };

    let solusi_text = if is_keamanan {
        "Solusi yang diterapkan adalah menstandarkan format string input menggunakan konversi byte-string UTF-8 serta memverifikasi keluaran digest algoritma hash dengan toolkit keamanan terpercaya."
    } else if is_basis_data {
        "Solusi yang diterapkan adalah memeriksa kembali aturan primary key dan foreign key dalam skema DDL serta menguji kueri DML menggunakan data uji sampel sebelum dieksekusi secara keseluruhan."
    } else if is_multimedia {
        "Solusi yang diterapkan adalah melakukan penataan keyframe secara presisi pada timeline, mengoptimasi parameter kompresi bitrate keluaran, serta memanfaatkan fitur caching render."
    } else if is_nlp {
        "Solusi yang diterapkan adalah menyusun aturan ekspresi reguler (Regex) untuk penyaringan noise dan memanfaatkan kamus leksikal Sastrawi secara berurutan."
    } else if is_deep_learning {
        "Solusi yang diterapkan adalah menerapkan teknik regularisasi Dropout, normalisasi batch, serta mengatur learning rate decay selama proses optimasi bobot model."
    } else {
        "Solusi yang diterapkan adalah melakukan penelusuran galat melalui inspeksi pesan debug pada terminal konsol, memperbaiki sintaks implementasi kode program, serta menguji ulang kasus uji dengan masukan data bertahap."
    };

    let hasil_text = format!(
        "{output_ulasan} Seluruh tahapan skenario laboratorium berhasil diselesaikan dengan baik, di mana program berjalan deterministik dan menghasilkan luaran valid sesuai modul."
    );
    let temuan_text = "Temuan penting dari pengujian laboratorium ini menunjukkan bahwa efisiensi algoritma dan pemilihan struktur data yang tepat sangat memengaruhi performa eksekusi program.".to_string();

    let analisis_teknis = format!(
        "Berdasarkan pengujian dan implementasi program pada mata kuliah \"{matkul_label}\" dengan materi \"{materi_label}\", analisis teknis menunjukkan bahwa kode berbasis {lang_name} berjalan stabil.{fungsi_ulasan}\n\nAlur eksekusi komputasi berlangsung dari inisialisasi lingkungan kerja, pengolahan data masukan, hingga pemrosesan instruksi kondisional maupun perulangan.{output_ulasan}\n\nKeterkaitan antara blok kode program dengan luaran pada tangkapan layar terminal membuktikan bahwa seluruh instruksi dieksekusi tanpa galat sintaksis maupun runtime."
    );

    let ulasan_default = format!(
        "1. Pembelajaran:\n{pembelajaran_text}\n\n2. Kendala:\n{kendala_text}\n\n3. Solusi:\n{solusi_text}\n\n4. Hasil:\n{hasil_text}\n\n5. Temuan:\n{temuan_text}"
    );

    let caption_source: Vec<String> = if captions.is_empty() {
        vec!["Hasil eksekusi program".to_string()]
    } else {
        captions.to_vec()
    };

    let image_explanations: Vec<Value> = caption_source
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let clean_cap = if c.starts_with("Gambar") {
                c.clone()
            } else {
                format!("Pengujian dan Luaran Program ({c})")
            };
            let fn_ref = functions
                .get(idx)
                .map(|f| format!("fungsi `{f}()`"))
                .unwrap_or_else(|| "fungsi logika utama".to_string());
            let out_ref = print_outputs
                .get(idx)
                .map(|o| format!("menampilkan pesan luaran: \"{o}\""))
                .unwrap_or_else(|| "menampilkan data keluaran yang terstruktur dan terverifikasi".to_string());

            json!({
                "order": idx + 1,
                "caption": clean_cap,
                "explanation": format!("Berdasarkan tangkapan layar Gambar 2.{}, alur eksekusi program diawali dengan inisialisasi lingkungan kerja {lang_name} dan pemanggilan {fn_ref} untuk memproses data masukan uji. Pada luaran terminal/konsol pengujian, sistem {out_ref} yang mengonfirmasi bahwa seluruh instruksi dieksekusi tanpa galat sintaksis maupun runtime.", idx + 1)
            })
        })
        .collect();

    let intro_details = if !functions.is_empty() && !captions.is_empty() {
        let fns: Vec<String> = functions.iter().take(2).map(|f| format!("'{f}()'")).collect();
        format!(", mencakup pengujian fungsi {} serta verifikasi keluaran terminal ({})", fns.join(" dan "), captions[0])
    } else if !functions.is_empty() {
        let fns: Vec<String> = functions.iter().take(2).map(|f| format!("'{f}()'")).collect();
        format!(", mencakup perancangan struktur kode program dengan implementasi fungsi {}", fns.join(" dan "))
    } else if !captions.is_empty() {
        format!(", mencakup pengujian kode program serta verifikasi hasil eksekusi terminal ({})", captions[0])
    } else {
        ", mencakup perancangan kode program serta evaluasi hasil eksekusi terminal di laboratorium".to_string()
    };

    let laprak_intro = format!(
        "Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi \"{materi_label}\"{intro_details}:"
    );

    json!({
        "laprakIntro": laprak_intro,
        "laprakBahan": tools,
        "laprakLangkah": steps,
        "laprakAnalisis": analisis_teknis,
        "laprakUlasan": ulasan_default,
        "laprakRefleksi": {
            "pembelajaran": pembelajaran_text,
            "kendala": kendala_text,
            "solusi": solusi_text,
            "hasil": hasil_text,
            "temuan": temuan_text
        },
        "imageExplanations": image_explanations
    })
}

pub fn get_posttest_heuristic(
    materi: &str,
    praktikum_nama: &str,
    kode_program: Option<&str>,
    captions: &[String],
) -> Value {
    let judul = if !materi.trim().is_empty() {
        format!("\"{}\"", materi.trim())
    } else if !praktikum_nama.trim().is_empty() {
        format!("praktikum {}", praktikum_nama.trim())
    } else {
        "praktikum".to_string()
    };

    let code_lower = kode_program.unwrap_or("").to_ascii_lowercase();
    let context_extra = if code_lower.contains("hashlib") || code_lower.contains("sha") || code_lower.contains("enkripsi") || code_lower.contains("cipher") {
        " Mahasiswa mampu menerapkan prinsip keamanan data dan algoritma kriptografi mandiri untuk menjamin kerahasiaan dan integritas informasi."
    } else if code_lower.contains("select") || code_lower.contains("create table") {
        " Mahasiswa mampu merancang skema relasional dan menuliskan kueri manipulasi data yang optimal untuk menyelesaikan skenario kasus uji."
    } else if code_lower.contains("def ") || code_lower.contains("#include") {
        " Mahasiswa mampu menyusun algoritma mandiri dengan abstraksi fungsi yang modular serta menghasilkan keluaran yang konsisten."
    } else {
        ""
    };

    let caption_extra = if !captions.is_empty() {
        let caps: Vec<String> = captions.iter().take(2).cloned().collect();
        format!(" Berdasarkan hasil tangkapan layar posttest ({}), luaran program membuktikan keberhasilan pengujian tugas mandiri.", caps.join("; "))
    } else {
        String::new()
    };

    let posttest_tujuan = format!(
        "Tujuan dari pembuatan program posttest pada materi {judul} ini adalah untuk mengukur dan memvalidasi pemahaman mahasiswa secara mandiri dalam merancang solusi komputasi tanpa instruksi bertahap.{context_extra}{caption_extra} Melalui pengerjaan tugas mandiri ini, mahasiswa mampu menerjemahkan studi kasus ke dalam baris kode program yang efisien dan mendokumentasikan hasil pengujian terminal sesuai capaian modul."
    );

    let cap_src: Vec<String> = if captions.is_empty() {
        vec!["Output program posttest".to_string()]
    } else {
        captions.to_vec()
    };

    let image_explanations: Vec<Value> = cap_src
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let cap = if c.starts_with("Gambar") {
                c.clone()
            } else {
                format!("Hasil Luaran Tugas Mandiri Posttest ({c})")
            };
            json!({
                "order": idx + 1,
                "caption": cap,
                "explanation": format!("Gambar 3.{} di atas mendokumentasikan hasil pengujian tugas mandiri posttest pada terminal. Eksekusi program berhasil membuktikan bahwa algoritma menyelesaikan kasus uji sesuai spesifikasi.", idx + 1)
            })
        })
        .collect();

    json!({
        "posttestTujuan": posttest_tujuan,
        "imageExplanations": image_explanations
    })
}

pub fn generate_single_image_explanation_fallback(
    matakuliah: &str,
    materi: &str,
    prefix: &str,
    order: i64,
    user_caption: &str,
    kode_program: Option<&str>,
) -> Value {
    let combined = format!("{matakuliah} {materi} {user_caption} {}", kode_program.unwrap_or("")).to_ascii_lowercase();
    let trimmed_cap = user_caption.trim();
    let fallback_cap = |default_str: String| {
        if trimmed_cap.is_empty() { default_str } else { trimmed_cap.to_string() }
    };

    if combined.contains("multimedia") || combined.contains("video") || combined.contains("audio") || combined.contains("animasi") {
        return json!({
            "caption": fallback_cap(format!("Tampilan Antarmuka dan Pratinjau Luaran Media {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, diperlihatkan antarmuka software pengolah multimedia selama proses penyuntingan timeline. Alur kerja dimulai dari inisialisasi aset hingga pengujian pratinjau tanpa distorsi render.")
        });
    }
    if combined.contains("bahasa") || combined.contains("nlp") || combined.contains("token") {
        return json!({
            "caption": fallback_cap(format!("Hasil Eksekusi Pipeline Pemrosesan Teks pada Terminal {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, ditampilkan konsol terminal hasil eksekusi skrip pengolahan teks. Alur program mencakup pembacaan korpus, case folding, pembersihan noise, hingga tokenisasi tanpa galat runtime.")
        });
    }
    if combined.contains("mendalam") || combined.contains("deep") || combined.contains("neural") || combined.contains("cnn") {
        return json!({
            "caption": fallback_cap(format!("Grafik Pelatihan Model dan Evaluasi Metrik {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, diperlihatkan log eksekusi terminal dan kurva performa pelatihan model. Alur komputasi mencakup forward pass, kalkulasi fungsi loss, dan pembaruan bobot yang stabil seiring bertambahnya epoch.")
        });
    }
    if combined.contains("web") || combined.contains("php") || combined.contains("login") || combined.contains("session") {
        return json!({
            "caption": fallback_cap(format!("Tampilan Antarmuka Web dan Respon Server {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, ditampilkan halaman browser dan respon server lokal. Pengujian memverifikasi proses pengiriman formulir, logika aplikasi, dan respons HTTP 200 OK berjalan normal.")
        });
    }
    if combined.contains("keamanan") || combined.contains("kripto") || combined.contains("hash") {
        return json!({
            "caption": fallback_cap(format!("Keluaran Nilai Hash dan Uji Integritas Pesan {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, ditampilkan hasil eksekusi program keamanan komputer pada konsol terminal. String masukan diproses melalui fungsi hash satu arah menghasilkan nilai digest heksadesimal yang konsisten.")
        });
    }
    if combined.contains("basis data") || combined.contains("database") || combined.contains("sql") {
        return json!({
            "caption": fallback_cap(format!("Hasil Eksekusi Kueri dan Tabel Data Relasional {order}")),
            "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, ditampilkan konsol basis data beserta hasil eksekusi kueri SQL. Data tersimpan dan terpanggil secara akurat sesuai skema relasional.")
        });
    }

    json!({
        "caption": fallback_cap(format!("Hasil Eksekusi dan Luaran Terminal Program {order}")),
        "explanation": format!("Pada tangkapan layar Gambar {prefix}.{order} di atas, terdokumentasi jendela terminal pengujian program. Alur eksekusi memperlihatkan pemberian parameter masukan dan pemrosesan algoritma utama dengan luaran konsol yang valid tanpa galat.")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inspect_python_code() {
        let out = inspect_student_artifacts(
            "Keamanan Komputer",
            "Hashing SHA-256",
            "import hashlib\ndef hash_text(msg):\n    print('Digest valid')\n",
            &["Output terminal hash".to_string()],
        );
        let tools = out.get("laprakBahan").and_then(|v| v.as_array()).expect("tools");
        assert!(!tools.is_empty());
        assert!(out.get("laprakIntro").and_then(|v| v.as_str()).unwrap_or("").contains("hash_text"));
    }
}
