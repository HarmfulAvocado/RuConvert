//! GIF compression via ffmpeg.

use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

use crate::types::CompressionOptions;

pub fn compress_gif<P: AsRef<Path>, Q: AsRef<Path>>(input: P, output: Q, options: &CompressionOptions) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let max_colors = match options.level {
        1..=3 => 192,
        4..=6 => 128,
        7..=8 => 64,
        _ => 32,
    };

    let fps = match options.level {
        1..=4 => 15,
        5..=7 => 12,
        _ => 10,
    };

    let scale = match options.level {
        1..=3 => 1.0,
        4..=6 => 0.85,
        7..=8 => 0.7,
        _ => 0.6,
    };

    let filter = format!(
        "fps={fps},scale=iw*{scale}:ih*{scale}:flags=lanczos,split [a][b];[a] palettegen=max_colors={max_colors} [p];[b][p] paletteuse=dither=bayer"
    );

    let output_res = Command::new("ffmpeg")
        .arg("-y")
        .arg("-hide_banner")
        .arg("-i")
        .arg(in_path)
        .arg("-filter_complex")
        .arg(&filter)
        .arg(out_path)
        .output()
        .with_context(|| "Failed to execute ffmpeg for GIF compression")?;

    if !output_res.status.success() {
        let err = String::from_utf8_lossy(&output_res.stderr);
        anyhow::bail!("GIF compression failed: {}", err);
    }

    Ok(())
}
