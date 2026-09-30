use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

use crate::types::ConversionOptions;

pub fn convert_animation<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    _options: &ConversionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let in_ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-hide_banner");

    if out_ext == "gif" {
        cmd.arg("-i")
            .arg(in_path)
            .arg("-filter_complex")
            .arg("[0:v] fps=15,scale=480:-1:flags=lanczos,split [a][b];[a] palettegen [p];[b][p] paletteuse")
            .arg(out_path);
    } else if out_ext == "mp4" && in_ext == "gif" {
        cmd.arg("-i")
            .arg(in_path)
            .arg("-movflags")
            .arg("faststart")
            .arg("-pix_fmt")
            .arg("yuv420p")
            .arg("-vf")
            .arg("scale=trunc(iw/2)*2:trunc(ih/2)*2")
            .arg(out_path);
    } else if out_ext == "apng" {
        cmd.arg("-i")
            .arg(in_path)
            .arg("-plays")
            .arg("0")
            .arg(out_path);
    } else {
        cmd.arg("-i")
            .arg(in_path)
            .arg(out_path);
    }

    let output = cmd.output().with_context(|| "Failed to execute ffmpeg for animation conversion")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Animation conversion failed: {}", err);
    }

    Ok(())
}
