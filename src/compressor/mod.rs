//! File compression batch runner.

pub mod archive;
pub mod gif;
pub mod image;
pub mod media;
pub mod pdf;

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use crate::batch::{extension, run_batch};
use crate::progress::ProgressReporter;
use crate::types::{CompressionOptions, TaskResult};

pub fn run_compression_batch(
    files: &[PathBuf],
    options: &CompressionOptions,
    reporter: &ProgressReporter,
) -> Vec<TaskResult> {
    run_batch(
        files,
        reporter,
        "Compressed successfully",
        |file| derive_compressed_path(file, &options.output_dir),
        |input, output| compress_file(input, output, options),
    )
}

pub fn compress_file<P: AsRef<Path>, Q: AsRef<Path>>(input: P, output: Q, options: &CompressionOptions) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    if let Some(parent) = out_path.parent()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent)?;
    }

    match extension(in_path).as_str() {
        "jpg" | "jpeg" | "jfif" | "png" | "webp" | "avif" => image::compress_image(in_path, out_path, options),
        "gif" => gif::compress_gif(in_path, out_path, options),
        "pdf" => pdf::compress_pdf(in_path, out_path, options),
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "mp3" | "wav" | "flac" | "aac" | "m4a" => {
            media::compress_media(in_path, out_path, options)
        }
        "zip" | "tar" | "gz" | "tgz" => {
            let temp_extract = tempfile::tempdir()?;
            archive::extract_archive(in_path, temp_extract.path())?;
            let items: Vec<PathBuf> = std::fs::read_dir(temp_extract.path())?
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.path())
                .collect();
            archive::create_archive(&items, out_path, options.level)
        }
        _ => {
            std::fs::copy(in_path, out_path)
                .with_context(|| format!("Failed to copy unsupported compression target: {}", in_path.display()))?;
            Ok(())
        }
    }
}

fn derive_compressed_path(input: &Path, output_dir: &Option<PathBuf>) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let ext = extension(input);
    let suffix = if ext.is_empty() {
        String::new()
    } else {
        format!(".{}", ext)
    };
    let file_name = format!("{}_compressed{}", stem, suffix);

    if let Some(dir) = output_dir {
        dir.join(file_name)
    } else if let Some(parent) = input.parent() {
        parent.join(file_name)
    } else {
        PathBuf::from(file_name)
    }
}
