use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub nama: String,
    pub nim: String,
    pub kelas: String,
    pub foto: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsRow {
    pub id: String,
    pub api_key: Option<String>,
    pub selected_model: String,
    pub updated_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaporanStatusSummary {
    pub id: String,
    pub minggu_ke: i64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PraktikumSummary {
    pub id: String,
    pub nama: String,
    pub total_minggu: i64,
    pub jadwal: String,
    pub created_at: String,
    pub completed_count: usize,
    pub progress_percent: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PraktikumDetail {
    pub id: String,
    pub nama: String,
    pub total_minggu: i64,
    pub jadwal: String,
    pub created_at: String,
    pub laporan: Vec<LaporanMingguan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaporanMingguan {
    pub id: String,
    pub praktikum_id: String,
    pub minggu_ke: i64,
    pub materi: Option<String>,
    pub tanggal: Option<String>,
    pub tempat: Option<String>,
    pub status: String,
    pub img_pretest: Option<String>,
    pub pretest_q: Option<String>,
    pub img_laprak: Option<String>,
    pub kode_program: Option<String>,
    pub laprak_bahan: Option<String>,
    pub laprak_langkah: Option<String>,
    pub laprak_analisis: Option<String>,
    pub laprak_ulasan: Option<String>,
    pub img_posttest: Option<String>,
    pub kode_posttest: Option<String>,
    pub posttest_tujuan: Option<String>,
    pub final_filename: Option<String>,
    pub docx_path: Option<String>,
    pub pdf_path: Option<String>,
    pub updated_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyLaporan {
    pub id: String,
    pub nama_laporan: String,
    pub materi: String,
    pub tanggal: String,
    pub tempat: String,
    pub img_pretest: Option<String>,
    pub img_laprak: Option<String>,
    pub img_posttest: Option<String>,
    pub kode_program: Option<String>,
    pub status: String,
    pub output_path: Option<String>,
    pub created_at: String,
}
