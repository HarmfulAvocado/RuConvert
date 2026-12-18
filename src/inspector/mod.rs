//! File metadata inspection.

use anyhow::Result;
use lopdf::Document as PdfDoc;
use serde::Serialize;
use std::fs::File;
use std::path::Path;
use std::process::Command;
use zip::ZipArchive;

use crate::batch::extension;

#[derive(Debug, Clone, Serialize)]
pub struct MediaStreamInfo {
    pub stream_type: String,
    pub codec: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileMetadata {
    pub file_name: String,
    pub file_path: String,
    pub file_size_bytes: u64,
    pub human_size: String,
    pub extension: String,
    pub mime_type: String,
    pub image_info: Option<String>,
    pub pdf_info: Option<String>,
    pub archive_info: Option<String>,
    pub media_streams: Vec<MediaStreamInfo>,
    pub media_duration: Option<String>,
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub fn inspect_file<P: AsRef<Path>>(path: P) -> Result<FileMetadata> {
    let p = path.as_ref();
    let metadata = std::fs::metadata(p)?;
    let file_size_bytes = metadata.len();
    let human_size = format_bytes(file_size_bytes);
    let file_name = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = extension(p);

    let mime_type = match ext.as_str() {
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        "ogg" => "audio/ogg",
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "epub" => "application/epub+zip",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "gz" => "application/gzip",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "html" => "text/html",
        _ => "application/octet-stream",
    }
    .to_string();

    let image_info = image::ImageReader::open(p)
        .ok()
        .and_then(|reader| reader.into_dimensions().ok())
        .map(|(width, height)| {
            format!(
                "Width: {} px, Height: {} px, Aspect: {:.2}:1",
                width,
                height,
                width as f32 / height.max(1) as f32
            )
        });

    let pdf_info = (ext == "pdf")
        .then(|| PdfDoc::load(p).ok())
        .flatten()
        .map(|doc| format!("PDF Version: {}, Pages: {}", doc.version, doc.get_pages().len()));

    let archive_info = matches!(ext.as_str(), "zip" | "epub" | "docx")
        .then(|| File::open(p).ok())
        .flatten()
        .and_then(|file| ZipArchive::new(file).ok())
        .map(|mut archive| {
            let entries = archive.len();
            let mut total_uncompressed = 0u64;
            for index in 0..entries {
                if let Ok(entry) = archive.by_index(index) {
                    total_uncompressed += entry.size();
                }
            }
            format!(
                "Entries: {}, Uncompressed: {}",
                entries,
                format_bytes(total_uncompressed)
            )
        });

    let (media_streams, media_duration) = probe_multimedia(p);

    Ok(FileMetadata {
        file_name,
        file_path: p.to_string_lossy().to_string(),
        file_size_bytes,
        human_size,
        extension: ext,
        mime_type,
        image_info,
        pdf_info,
        archive_info,
        media_streams,
        media_duration,
    })
}

fn probe_multimedia(path: &Path) -> (Vec<MediaStreamInfo>, Option<String>) {
    let Ok(output) = Command::new("ffmpeg").arg("-hide_banner").arg("-i").arg(path).output() else {
        return (Vec::new(), None);
    };

    let stderr = String::from_utf8_lossy(&output.stderr);
    let mut streams = Vec::new();
    let mut duration = None;

    for line in stderr.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Duration:") {
            duration = Some(rest.split(',').next().unwrap_or_default().trim().to_string());
        } else if trimmed.starts_with("Stream #")
            && let Some(stream_desc) = trimmed.splitn(3, ':').nth(2).map(str::trim)
        {
            let lower = stream_desc.to_lowercase();
            let stream_type = if lower.contains("video") {
                "Video"
            } else if lower.contains("audio") {
                "Audio"
            } else if lower.contains("subtitle") {
                "Subtitle"
            } else {
                "Data"
            };

            let codec = stream_desc.split(',').next().unwrap_or(stream_desc).trim().to_string();
            streams.push(MediaStreamInfo {
                stream_type: stream_type.to_string(),
                codec,
                details: stream_desc.to_string(),
            });
        }
    }

    (streams, duration)
}
