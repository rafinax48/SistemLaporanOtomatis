pub mod commands;
pub mod db;
pub mod gemini;
pub mod heuristics;
pub mod models;
pub mod paths;

use db::Database;
use paths::AppPaths;
use tauri::Manager;

pub struct AppState {
    pub paths: AppPaths,
    pub db: Database,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let paths = AppPaths::resolve_from_app(app.handle())?;
            let db = Database::new(paths.db_path.clone())?;
            app.manage(AppState { paths, db });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::profile::get_profile,
            commands::profile::save_profile,
            commands::profile::update_profile,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::praktikum::list_praktikum,
            commands::praktikum::create_praktikum,
            commands::praktikum::get_praktikum_detail,
            commands::praktikum::update_praktikum,
            commands::praktikum::delete_praktikum,
            commands::laporan::get_laporan,
            commands::laporan::get_or_create_laporan_bundle,
            commands::laporan::save_or_finalize_laporan,
            commands::laporan::list_legacy_reports,
            commands::analyze::analyze_laporan,
            commands::media::read_report_file_bytes,
            commands::media::read_local_media_bytes,
            commands::media::export_report_to_path,
            commands::media::open_report_native,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
