use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, ImageFormat};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::process::Command;

use crate::types::CompressionOptions;

pub fn compress_image<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    options: &CompressionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if ext == "avif" {
        return compress_avif_ffmpeg(in_path, out_path, options);
    }

    let img = image::open(in_path).with_context(|| {
        format!(
            "Failed to open image for compression: {}",
            in_path.display()
        )
    })?;

    let out_file = File::create(out_path)?;
    let mut writer = BufWriter::new(out_file);

    match ext.as_str() {
        "jpg" | "jpeg" | "jfif" => {
            let rgb = img.to_rgb8();
            let encoder = JpegEncoder::new_with_quality(&mut writer, options.quality);
            encoder.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )?;
        }
        "png" => {
            let compression_type = match options.level {
                1..=2 => CompressionType::Fast,
                3..=6 => CompressionType::Default,
                _ => CompressionType::Best,
            };
            let encoder =
                PngEncoder::new_with_quality(&mut writer, compression_type, FilterType::Adaptive);
            let rgba = img.to_rgba8();
            encoder.write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                image::ExtendedColorType::Rgba8,
            )?;
        }
        "webp" => {
            let mut cmd = Command::new("ffmpeg");
            cmd.arg("-y")
                .arg("-hide_banner")
                .arg("-i")
                .arg(in_path)
                .arg("-quality")
                .arg(options.quality.to_string())
                .arg("-compression_level")
                .arg(options.level.clamp(0, 6).to_string())
                .arg(out_path);
            let output = cmd.output()?;
            if !output.status.success() {
                img.save_with_format(out_path, ImageFormat::WebP)?;
            }
        }
        _ => {
            img.save(out_path)?;
        }
    }

    Ok(())
}

fn compress_avif_ffmpeg(
    in_path: &Path,
    out_path: &Path,
    options: &CompressionOptions,
) -> Result<()> {
    let crf = (20 + (options.level as u32 * 3)).min(60);
    let preset = if options.level >= 7 { "6" } else { "8" };
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-i")
        .arg(in_path)
        .arg("-c:v")
        .arg("libsvtav1")
        .arg("-preset")
        .arg(preset)
        .arg("-crf")
        .arg(crf.to_string())
        .arg(out_path);

    let output = cmd
        .output()
        .with_context(|| "Failed to run ffmpeg for AVIF compression")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("AVIF compression failed: {}", err);
    }
    Ok(())
}
