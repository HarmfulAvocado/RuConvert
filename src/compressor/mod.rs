pub mod archive;
pub mod gif;
pub mod image;
pub mod media;
pub mod pdf;

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::WalkDir;

use crate::progress::ProgressReporter;
use crate::types::{CompressionOptions, TaskResult};

pub fn run_compression_batch(
    inputs: &[PathBuf],
    options: &CompressionOptions,
    reporter: &ProgressReporter,
) -> Vec<TaskResult> {
    let mut files = Vec::new();
    for input in inputs {
        if input.is_dir() {
            for entry in WalkDir::new(input).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    files.push(entry.into_path());
                }
            }
        } else if input.is_file() {
            files.push(input.clone());
        }
    }

    let mut results = Vec::new();

    for file in &files {
        let start = Instant::now();
        let orig_size = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
        let file_name = file
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        reporter.inc_item(&file_name);

        let out_path = derive_compressed_path(file, &options.output_dir);
        let res = compress_file(file, &out_path, options);

        let elapsed = start.elapsed().as_millis();
        reporter.inc_bytes(orig_size);

        match res {
            Ok(_) => {
                let res_size = std::fs::metadata(&out_path).map(|m| m.len()).ok();
                results.push(TaskResult {
                    input_path: file.clone(),
                    output_path: Some(out_path),
                    original_size: orig_size,
                    result_size: res_size,
                    success: true,
                    message: "Compressed successfully".to_string(),
                    elapsed_ms: elapsed,
                });
            }
            Err(e) => {
                results.push(TaskResult {
                    input_path: file.clone(),
                    output_path: None,
                    original_size: orig_size,
                    result_size: None,
                    success: false,
                    message: e.to_string(),
                    elapsed_ms: elapsed,
                });
            }
        }
    }

    results
}

pub fn compress_file<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    options: &CompressionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    if let Some(parent) = out_path.parent()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent)?;
    }

    let ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "jpg" | "jpeg" | "jfif" | "png" | "webp" | "avif" => {
            image::compress_image(in_path, out_path, options)
        }
        "gif" => gif::compress_gif(in_path, out_path, options),
        "pdf" => pdf::compress_pdf(in_path, out_path, options),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "mp3" | "wav" | "flac" | "aac" | "m4a" => {
            media::compress_media(in_path, out_path, options)
        }
        "zip" | "tar" | "gz" | "tgz" => {
            let temp_extract = tempfile::tempdir()?;
            archive::extract_archive(in_path, temp_extract.path())?;
            let items: Vec<PathBuf> = std::fs::read_dir(temp_extract.path())?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .collect();
            archive::create_archive(&items, out_path, options.level)
        }
        _ => {
            std::fs::copy(in_path, out_path).with_context(|| {
                format!(
                    "Failed to copy unsupported compression target: {}",
                    in_path.display()
                )
            })?;
            Ok(())
        }
    }
}

fn derive_compressed_path(input: &Path, output_dir: &Option<PathBuf>) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let ext = input
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let file_name = format!("{}_compressed{}", stem, ext);

    if let Some(dir) = output_dir {
        dir.join(file_name)
    } else if let Some(parent) = input.parent() {
        parent.join(file_name)
    } else {
        PathBuf::from(file_name)
    }
}
