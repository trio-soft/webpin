use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Serialize, Clone)]
pub struct FileResult {
    pub source: PathBuf,
    pub target: PathBuf,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RunReport {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub skipped: usize,
    pub files: Vec<FileResult>,
}

impl RunReport {
    pub fn new(files: Vec<FileResult>) -> Self {
        let mut success = 0usize;
        let mut failed = 0usize;
        let mut skipped = 0usize;

        for f in &files {
            match f.status.as_str() {
                "ok" => success += 1,
                "failed" => failed += 1,
                "skipped" => skipped += 1,
                _ => {}
            }
        }

        Self {
            total: files.len(),
            success,
            failed,
            skipped,
            files,
        }
    }
}
