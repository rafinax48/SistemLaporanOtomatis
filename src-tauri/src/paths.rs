use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use tauri::Manager;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root_dir: PathBuf,
    pub db_path: PathBuf,
    pub uploads_dir: PathBuf,
    pub outputs_dir: PathBuf,
    pub generator_script: PathBuf,
    pub template_docx: PathBuf,
    pub env_file: PathBuf,
}

impl AppPaths {
    /// Detect workspace paths in dev mode or initialize app_data_dir paths in bundled release mode.
    pub fn resolve_from_app(app: &tauri::AppHandle) -> Result<Self> {
        if let Some(workspace_root) = Self::find_dev_workspace() {
            return Self::from_workspace_root(&workspace_root);
        }

        let app_data = app
            .path()
            .app_data_dir()
            .context("Gagal mendapatkan direktori app_data_dir Tauri")?;
        let resource_dir = app
            .path()
            .resource_dir()
            .unwrap_or_else(|_| app_data.clone());

        let db_path = app_data.join("dev.db");
        let uploads_dir = app_data.join("uploads");
        let outputs_dir = app_data.join("outputs");

        std::fs::create_dir_all(&app_data)?;
        std::fs::create_dir_all(&uploads_dir)?;
        std::fs::create_dir_all(&outputs_dir)?;

        // One-time non-destructive seed from workspace history when launched standalone on dev machine
        if !db_path.exists() {
            if let Some(orig_workspace) = Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
                let src_db = orig_workspace.join("prisma").join("dev.db");
                if src_db.exists() {
                    let _ = std::fs::copy(&src_db, &db_path);
                }
                let src_env = orig_workspace.join(".env");
                let dst_env = app_data.join(".env");
                if src_env.exists() && !dst_env.exists() {
                    let _ = std::fs::copy(&src_env, &dst_env);
                }
                Self::copy_dir_missing(&orig_workspace.join("public").join("outputs"), &outputs_dir);
                Self::copy_dir_missing(&orig_workspace.join("public").join("uploads"), &uploads_dir);
            }
        }

        let generator_script = Self::pick_existing(
            &[
                app_data.join("generator.py"),
                resource_dir.join("generator.py"),
                resource_dir.join("_up_").join("generator.py"),
            ],
            app_data.join("generator.py"),
        );

        let template_docx = Self::pick_existing(
            &[
                app_data.join("Laporan SA 1.docx"),
                resource_dir.join("Laporan SA 1.docx"),
                resource_dir.join("_up_").join("Laporan SA 1.docx"),
            ],
            app_data.join("Laporan SA 1.docx"),
        );

        let env_file = Self::pick_existing(
            &[
                app_data.join(".env"),
                resource_dir.join(".env"),
                resource_dir.join("_up_").join(".env"),
            ],
            app_data.join(".env"),
        );

        if env_file.exists() {
            let _ = dotenvy::from_path(&env_file);
        }

        Ok(Self {
            root_dir: app_data,
            db_path,
            uploads_dir,
            outputs_dir,
            generator_script,
            template_docx,
            env_file,
        })
    }

    pub fn from_workspace_root(root: &Path) -> Result<Self> {
        let db_path = root.join("prisma").join("dev.db");
        let uploads_dir = root.join("public").join("uploads");
        let outputs_dir = root.join("public").join("outputs");
        let generator_script = root.join("generator.py");
        let template_docx = root.join("Laporan SA 1.docx");
        let env_file = root.join(".env");

        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::create_dir_all(&uploads_dir)?;
        std::fs::create_dir_all(&outputs_dir)?;

        if env_file.exists() {
            let _ = dotenvy::from_path(&env_file);
        }

        Ok(Self {
            root_dir: root.to_path_buf(),
            db_path,
            uploads_dir,
            outputs_dir,
            generator_script,
            template_docx,
            env_file,
        })
    }

    pub fn find_dev_workspace() -> Option<PathBuf> {
        let cwd = std::env::current_dir().ok()?;
        let candidates = [
            cwd.clone(),
            cwd.parent().map(Path::to_path_buf).unwrap_or_default(),
        ];

        for cand in candidates {
            if cand.as_os_str().is_empty() {
                continue;
            }
            if cand.join("generator.py").exists() && cand.join("prisma").exists() {
                return Some(cand);
            }
        }
        None
    }

    fn pick_existing(candidates: &[PathBuf], fallback: PathBuf) -> PathBuf {
        candidates
            .iter()
            .find(|p| p.exists())
            .cloned()
            .unwrap_or(fallback)
    }

    fn copy_dir_missing(src: &Path, dst: &Path) {
        if !src.is_dir() {
            return;
        }
        let Ok(entries) = std::fs::read_dir(src) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let target = dst.join(entry.file_name());
            if path.is_file() && !target.exists() {
                let _ = std::fs::copy(&path, &target);
            }
        }
    }

    /// Resolve relative `/uploads/foo.png` or `/outputs/bar.pdf` into an absolute path safely.
    pub fn resolve_media_path(&self, rel: &str) -> Option<PathBuf> {
        let clean = rel
            .trim()
            .trim_start_matches('/')
            .trim_start_matches('\\')
            .trim_start_matches("public/")
            .trim_start_matches("public\\");

        if clean.is_empty() || clean.contains("..") {
            return None;
        }

        if let Some(rest) = clean.strip_prefix("uploads/").or_else(|| clean.strip_prefix("uploads\\")) {
            return Some(self.uploads_dir.join(rest));
        }
        if let Some(rest) = clean.strip_prefix("outputs/").or_else(|| clean.strip_prefix("outputs\\")) {
            return Some(self.outputs_dir.join(rest));
        }
        None
    }
}
