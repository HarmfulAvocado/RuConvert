use anyhow::{Context, Result};
use std::path::Path;
use std::process::Command;

use crate::types::ConversionOptions;

pub fn convert_media<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    options: &ConversionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-i")
        .arg(in_path);

    match out_ext.as_str() {
        "mp3" => {
            cmd.arg("-vn")
                .arg("-c:a")
                .arg("libmp3lame")
                .arg("-b:a")
                .arg("320k");
        }
        "ogg" => {
            cmd.arg("-vn")
                .arg("-c:a")
                .arg("libvorbis")
                .arg("-q:a")
                .arg("6");
        }
        "wav" => {
            cmd.arg("-vn")
                .arg("-c:a")
                .arg("pcm_s16le");
        }
        "flac" => {
            cmd.arg("-vn")
                .arg("-c:a")
                .arg("flac")
                .arg("-compression_level")
                .arg("8");
        }
        "aac" | "m4a" => {
            cmd.arg("-vn")
                .arg("-c:a")
                .arg("aac")
                .arg("-b:a")
                .arg("256k");
        }
        "mp4" => {
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-preset")
                .arg("medium")
                .arg("-crf")
                .arg("23")
                .arg("-c:a")
                .arg("aac")
                .arg("-b:a")
                .arg("192k")
                .arg("-movflags")
                .arg("+faststart");
        }
        "mkv" => {
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-crf")
                .arg("22")
                .arg("-c:a")
                .arg("aac");
        }
        "avi" => {
            cmd.arg("-c:v")
                .arg("mpeg4")
                .arg("-qscale:v")
                .arg("3")
                .arg("-c:a")
                .arg("libmp3lame");
        }
        "mov" => {
            cmd.arg("-c:v")
                .arg("libx264")
                .arg("-crf")
                .arg("22")
                .arg("-c:a")
                .arg("aac");
        }
        "webm" => {
            cmd.arg("-c:v")
                .arg("libvpx-vp9")
                .arg("-crf")
                .arg("30")
                .arg("-b:v")
                .arg("0")
                .arg("-c:a")
                .arg("libopus");
        }
        _ => {}
    }

    if options.quality < 100 && (out_ext == "mp4" || out_ext == "mkv" || out_ext == "mov") {
        let crf = 18 + ((100 - options.quality as u32) * 20 / 100);
        cmd.arg("-crf").arg(crf.to_string());
    }

    cmd.arg(out_path);

    let output = cmd.output().with_context(|| "Failed to execute ffmpeg")?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("Media conversion failed: {}", err);
    }

    Ok(())
}
