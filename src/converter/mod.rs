//! File conversion router and batch runner.

pub mod animation;
pub mod document;
pub mod image;
pub mod vectorize;
pub mod video_audio;

use anyhow::Result;
use std::path::{Path, PathBuf};

use crate::batch::{extension, run_batch};
use crate::progress::ProgressReporter;
use crate::types::{ConversionOptions, TaskResult};

pub fn run_conversion_batch(
    files: &[PathBuf],
    options: &ConversionOptions,
    reporter: &ProgressReporter,
) -> Vec<TaskResult> {
    run_batch(
        files,
        reporter,
        "Converted successfully",
        |file| derive_output_path(file, &options.target_format, &options.output_dir),
        |input, output| convert_file(input, output, options),
    )
}

pub fn convert_file<P: AsRef<Path>, Q: AsRef<Path>>(input: P, output: Q, options: &ConversionOptions) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    if let Some(parent) = out_path.parent()
        && !parent.exists()
    {
        std::fs::create_dir_all(parent)?;
    }

    let in_ext = extension(in_path);
    let out_ext = extension(out_path);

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
