use anyhow::{Context, Result};
use image::{DynamicImage, ImageFormat};
use std::path::Path;
use std::process::Command;

use crate::converter::vectorize::png_to_svg;
use crate::types::ConversionOptions;

pub fn convert_image<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    options: &ConversionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let in_ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if out_ext == "svg" {
        return png_to_svg(in_path, out_path);
    }

    if in_ext == "heic" || in_ext == "heif" || in_ext == "cr2" || in_ext == "nef" || in_ext == "arw" || in_ext == "dng" || in_ext == "raw" || in_ext == "svg" {
        return convert_with_ffmpeg(in_path, out_path, options);
    }

    match image::open(in_path) {
        Ok(img) => save_image_with_options(&img, out_path, &out_ext, options),
        Err(_) => convert_with_ffmpeg(in_path, out_path, options),
    }
}

fn save_image_with_options(
    img: &DynamicImage,
    out_path: &Path,
    out_ext: &str,
    options: &ConversionOptions,
) -> Result<()> {
    match out_ext {
        "jpg" | "jpeg" => {
            let rgb = img.to_rgb8();
            let mut file = std::fs::File::create(out_path)?;
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, options.quality);
            encoder.encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )?;
            Ok(())
        }
        "png" => {
            img.save_with_format(out_path, ImageFormat::Png)
                .with_context(|| format!("Failed to save PNG: {}", out_path.display()))
        }
        "webp" => {
            img.save_with_format(out_path, ImageFormat::WebP)
                .with_context(|| format!("Failed to save WEBP: {}", out_path.display()))
        }
        "bmp" => {
            img.save_with_format(out_path, ImageFormat::Bmp)
                .with_context(|| format!("Failed to save BMP: {}", out_path.display()))
        }
        "ico" => {
            img.save_with_format(out_path, ImageFormat::Ico)
                .with_context(|| format!("Failed to save ICO: {}", out_path.display()))
        }
        "tiff" | "tif" => {
            img.save_with_format(out_path, ImageFormat::Tiff)
                .with_context(|| format!("Failed to save TIFF: {}", out_path.display()))
        }
        _ => {
            img.save(out_path)
                .with_context(|| format!("Failed to save image to: {}", out_path.display()))
        }
    }
}

fn convert_with_ffmpeg(in_path: &Path, out_path: &Path, options: &ConversionOptions) -> Result<()> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-i")
        .arg(in_path);

    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if out_ext == "jpg" || out_ext == "jpeg" {
        let qscale = ((100 - options.quality as u32) * 31 / 100).clamp(2, 31);
        cmd.arg("-q:v").arg(qscale.to_string());
    }

    cmd.arg(out_path);

    let output = cmd.output().with_context(|| "Failed to execute ffmpeg")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("FFmpeg conversion failed: {}", err);
    }

    Ok(())
}
