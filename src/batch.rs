//! Shared file collection, path helpers, and batch execution.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Result;
use walkdir::WalkDir;

use crate::progress::ProgressReporter;
use crate::types::TaskResult;

/// Lowercase file extension, or an empty string when there is none.
pub fn extension(path: &Path) -> String {
    path.extension()
        .map(|ext| ext.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn file_len(path: &Path) -> u64 {
    std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

/// Expands the given inputs into a flat list of files, walking directories.
pub fn collect_files(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for input in inputs {
        if input.is_dir() {
            files.extend(
                WalkDir::new(input)
                    .into_iter()
                    .filter_map(|entry| entry.ok())
                    .filter(|entry| entry.file_type().is_file())
                    .map(|entry| entry.into_path()),
            );
        } else if input.is_file() {
            files.push(input.clone());
        }
    }
    files
}

pub fn totals(files: &[PathBuf]) -> (u64, u64) {
    (files.len() as u64, files.iter().map(|path| file_len(path)).sum())
}

/// Runs one operation per file and collects a task result for each.
pub fn run_batch<D, F>(
    files: &[PathBuf],
    reporter: &ProgressReporter,
    success_message: &str,
    derive_output: D,
    run: F,
) -> Vec<TaskResult>
where
    D: Fn(&Path) -> PathBuf,
    F: Fn(&Path, &Path) -> Result<()>,
{
    files
        .iter()
        .map(|file| {
            let start = Instant::now();
            let original_size = file_len(file);
            let file_name = file
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            reporter.inc_item(&file_name);

            let output_path = derive_output(file);
            let result = run(file, &output_path);
            let elapsed_ms = start.elapsed().as_millis();
            reporter.inc_bytes(original_size);

            match result {
                Ok(()) => TaskResult {
                    input_path: file.clone(),
                    output_path: Some(output_path.clone()),
                    original_size,
                    result_size: std::fs::metadata(&output_path).map(|meta| meta.len()).ok(),
                    success: true,
                    message: success_message.to_string(),
                    elapsed_ms,
                },
                Err(error) => TaskResult {
                    input_path: file.clone(),
                    output_path: None,
                    original_size,
                    result_size: None,
                    success: false,
                    message: error.to_string(),
                    elapsed_ms,
                },
            }
        })
        .collect()
}
