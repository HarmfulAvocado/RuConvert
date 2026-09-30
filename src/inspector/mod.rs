use anyhow::Result;
use lopdf::Document as PdfDoc;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::Path;
use std::process::Command;
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaStreamInfo {
    pub stream_type: String,
    pub codec: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    let extension = p
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let mime_type = match extension.as_str() {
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

    let image_info = if let Ok(reader) = image::ImageReader::open(p) {
        if let Ok(dimensions) = reader.into_dimensions() {
            Some(format!(
                "Width: {} px, Height: {} px, Aspect: {:.2}:1",
                dimensions.0,
                dimensions.1,
                dimensions.0 as f32 / dimensions.1.max(1) as f32
            ))
        } else {
            None
        }
    } else {
        None
    };

    let pdf_info = if extension == "pdf" {
        if let Ok(doc) = PdfDoc::load(p) {
            let pages = doc.get_pages().len();
            let version = doc.version.clone();
            Some(format!("PDF Version: {}, Pages: {}", version, pages))
        } else {
            None
        }
    } else {
        None
    };

    let archive_info = if extension == "zip" || extension == "epub" || extension == "docx" {
        if let Ok(file) = File::open(p) {
            if let Ok(mut archive) = ZipArchive::new(file) {
                let count = archive.len();
                let mut total_uncompressed = 0u64;
                for i in 0..count {
                    if let Ok(entry) = archive.by_index(i) {
                        total_uncompressed += entry.size();
                    }
                }
                Some(format!(
                    "Entries: {}, Uncompressed: {}",
                    count,
                    format_bytes(total_uncompressed)
                ))
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    let (media_streams, media_duration) = probe_multimedia(p);

    Ok(FileMetadata {
        file_name,
        file_path: p.to_string_lossy().to_string(),
        file_size_bytes,
        human_size,
        extension,
        mime_type,
        image_info,
        pdf_info,
        archive_info,
        media_streams,
        media_duration,
    })
}

fn probe_multimedia(path: &Path) -> (Vec<MediaStreamInfo>, Option<String>) {
    let output = Command::new("ffmpeg")
        .arg("-hide_banner")
        .arg("-i")
        .arg(path)
        .output();

    let mut streams = Vec::new();
    let mut duration = None;

    if let Ok(out) = output {
        let stderr = String::from_utf8_lossy(&out.stderr);
        for line in stderr.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("Duration:") {
                if let Some(dur_part) = trimmed.split(',').next() {
                    duration = Some(dur_part.replace("Duration:", "").trim().to_string());
                }
            } else if trimmed.starts_with("Stream #") {
                let parts: Vec<&str> = trimmed.splitn(3, ':').collect();
                if parts.len() >= 3 {
                    let stream_desc = parts[2].trim();
                    let stream_type = if stream_desc.to_lowercase().contains("video") {
                        "Video".to_string()
                    } else if stream_desc.to_lowercase().contains("audio") {
                        "Audio".to_string()
                    } else if stream_desc.to_lowercase().contains("subtitle") {
                        "Subtitle".to_string()
                    } else {
                        "Data".to_string()
                    };

                    let codec_part = stream_desc
                        .split(',')
                        .next()
                        .unwrap_or(stream_desc)
                        .trim()
                        .to_string();

                    streams.push(MediaStreamInfo {
                        stream_type,
                        codec: codec_part,
                        details: stream_desc.to_string(),
                    });
                }
            }
        }
    }

    (streams, duration)
}
