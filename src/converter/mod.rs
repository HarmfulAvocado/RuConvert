pub mod animation;
pub mod document;
pub mod image;
pub mod vectorize;
pub mod video_audio;

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::time::Instant;
use walkdir::WalkDir;

use crate::progress::ProgressReporter;
use crate::types::{ConversionOptions, TaskResult};

pub fn run_conversion_batch(
    inputs: &[PathBuf],
    options: &ConversionOptions,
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

        let out_path = derive_output_path(file, &options.target_format, &options.output_dir);
        let res = convert_file(file, &out_path, options);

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
                    message: "Converted successfully".to_string(),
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

pub fn convert_file<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    options: &ConversionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    if let Some(parent) = out_path.parent()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent)?;
    }

    let in_ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if is_document_pair(&in_ext, &out_ext) {
        return document::convert_document(in_path, out_path);
    }

    if is_animation_pair(&in_ext, &out_ext) {
        return animation::convert_animation(in_path, out_path, options);
    }

    if is_image_format(&in_ext) && is_image_format(&out_ext) {
        return image::convert_image(in_path, out_path, options);
    }

    if is_media_format(&in_ext) || is_media_format(&out_ext) {
        return video_audio::convert_media(in_path, out_path, options);
    }

    anyhow::bail!("No conversion route found for {} -> {}", in_ext, out_ext)
}

fn derive_output_path(input: &Path, target_format: &str, output_dir: &Option<PathBuf>) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let clean_target = target_format.trim_start_matches('.');
    let file_name = format!("{}.{}", stem, clean_target);

    if let Some(dir) = output_dir {
        dir.join(file_name)
    } else if let Some(parent) = input.parent() {
        parent.join(file_name)
    } else {
        PathBuf::from(file_name)
    }
}

fn is_image_format(ext: &str) -> bool {
    matches!(
        ext,
        "jpg"
            | "jpeg"
            | "png"
            | "webp"
            | "avif"
            | "jfif"
            | "bmp"
            | "ico"
            | "tiff"
            | "tif"
            | "svg"
            | "heic"
            | "heif"
            | "cr2"
            | "nef"
            | "arw"
            | "dng"
            | "raw"
    )
}

fn is_media_format(ext: &str) -> bool {
    matches!(
        ext,
        "mp4"
            | "mkv"
            | "avi"
            | "mov"
            | "webm"
            | "flv"
            | "wmv"
            | "mp3"
            | "wav"
            | "flac"
            | "aac"
            | "ogg"
            | "m4a"
            | "opus"
    )
}

fn is_animation_pair(in_ext: &str, out_ext: &str) -> bool {
    matches!(
        (in_ext, out_ext),
        ("mp4" | "webm" | "mov" | "avi", "gif")
            | ("apng", "gif")
            | ("gif", "mp4")
            | ("gif", "apng")
            | ("jpg" | "jpeg" | "png", "gif")
    )
}

fn is_document_pair(in_ext: &str, out_ext: &str) -> bool {
    matches!(
        (in_ext, out_ext),
        ("txt" | "md" | "html" | "htm" | "docx" | "epub", "pdf")
            | ("pdf", "docx" | "epub" | "jpg" | "jpeg")
            | ("jpg" | "jpeg" | "png" | "webp" | "bmp" | "heic", "pdf")
    )
}
