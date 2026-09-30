use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

use crate::types::CompressionOptions;

pub fn compress_media<P: AsRef<Path>, Q: AsRef<Path>>(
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

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-i")
        .arg(in_path);

    match ext.as_str() {
        "mp3" => {
            let bitrate = match options.level {
                1..=3 => "256k",
                4..=6 => "192k",
                7..=8 => "128k",
                _ => "96k",
            };
            cmd.arg("-c:a")
                .arg("libmp3lame")
                .arg("-b:a")
                .arg(bitrate);
        }
        "wav" => {
            let ar = match options.level {
                1..=4 => "44100",
                5..=7 => "32000",
                _ => "22050",
            };
            cmd.arg("-c:a")
                .arg("pcm_s16le")
                .arg("-ar")
                .arg(ar);
        }
        "flac" => {
            let flac_level = (options.level.clamp(1, 9) - 1).to_string();
            cmd.arg("-c:a")
                .arg("flac")
                .arg("-compression_level")
                .arg(flac_level);
        }
        "aac" | "m4a" => {
            let bitrate = match options.level {
                1..=3 => "192k",
                4..=6 => "128k",
                7..=8 => "96k",
                _ => "64k",
            };
            cmd.arg("-c:a")
                .arg("aac")
                .arg("-b:a")
                .arg(bitrate);
        }
        "mp4" | "mkv" | "mov" | "avi" | "webm" => {
            let crf = (20 + (options.level as u32 * 2)).min(45);
            let preset = match options.level {
                1..=3 => "fast",
                4..=6 => "medium",
                _ => "slow",
            };

            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-crf")
                .arg(crf.to_string())
                .arg("-preset")
                .arg(preset)
                .arg("-c:a")
                .arg("aac")
                .arg("-b:a")
                .arg("128k");
        }
        _ => {
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-crf")
                .arg("28");
        }
    }

    cmd.arg(out_path);

    let output_res = cmd.output().with_context(|| "Failed to execute ffmpeg for media compression")?;
    if !output_res.status.success() {
        let err = String::from_utf8_lossy(&output_res.stderr);
        anyhow::bail!("Media compression failed: {}", err);
    }

    Ok(())
}
