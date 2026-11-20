#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversionTarget {
    pub format: &'static str,
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct FormatFamily {
    pub extensions: &'static [&'static str],
    pub targets: &'static [ConversionTarget],
    pub compressible: bool,
}

const fn target(format: &'static str, label: &'static str) -> ConversionTarget {
    ConversionTarget { format, label }
}

pub static FAMILIES: &[FormatFamily] = &[
    FormatFamily {
        extensions: &["jpg", "png", "webp"],
        targets: &[
            target("png", "PNG (lossless)"),
            target("jpg", "JPEG"),
            target("webp", "WebP"),
            target("bmp", "BMP"),
            target("tiff", "TIFF"),
            target("ico", "ICO"),
            target("svg", "SVG (vectorized)"),
            target("pdf", "PDF"),
        ],
        compressible: true,
    },
    FormatFamily {
        extensions: &["bmp", "tiff", "ico"],
        targets: &[
            target("png", "PNG (lossless)"),
            target("jpg", "JPEG"),
            target("webp", "WebP"),
            target("bmp", "BMP"),
            target("tiff", "TIFF"),
            target("svg", "SVG (vectorized)"),
        ],
        compressible: false,
    },
    FormatFamily {
        extensions: &["avif"],
        targets: &[
            target("png", "PNG (lossless)"),
            target("jpg", "JPEG"),
            target("webp", "WebP"),
        ],
        compressible: true,
    },
    FormatFamily {
        extensions: &["heic", "heif"],
        targets: &[
            target("jpg", "JPEG"),
            target("png", "PNG (lossless)"),
            target("webp", "WebP"),
            target("pdf", "PDF"),
        ],
        compressible: false,
    },
    FormatFamily {
        extensions: &["svg"],
        targets: &[
            target("png", "PNG"),
            target("jpg", "JPEG"),
            target("webp", "WebP"),
        ],
        compressible: false,
    },
    FormatFamily {
        extensions: &["mp4", "mkv", "mov", "avi", "webm"],
        targets: &[
            target("mp4", "MP4 (H.264)"),
            target("mkv", "MKV"),
            target("mov", "MOV"),
            target("avi", "AVI"),
            target("webm", "WebM"),
            target("gif", "GIF"),
            target("mp3", "MP3 audio"),
        ],
        compressible: true,
    },
    FormatFamily {
        extensions: &["flv", "wmv"],
        targets: &[
            target("mp4", "MP4 (H.264)"),
            target("mkv", "MKV"),
            target("mov", "MOV"),
            target("avi", "AVI"),
            target("gif", "GIF"),
            target("mp3", "MP3 audio"),
        ],
        compressible: false,
    },
    FormatFamily {
        extensions: &["mp3", "wav", "flac", "aac", "m4a"],
        targets: &[
            target("mp3", "MP3"),
            target("wav", "WAV"),
            target("flac", "FLAC"),
            target("ogg", "OGG"),
            target("aac", "AAC"),
            target("m4a", "M4A"),
        ],
        compressible: true,
    },
    FormatFamily {
        extensions: &["ogg", "opus"],
        targets: &[
            target("mp3", "MP3"),
            target("wav", "WAV"),
            target("flac", "FLAC"),
            target("aac", "AAC"),
            target("m4a", "M4A"),
        ],
        compressible: false,
    },
    FormatFamily {
        extensions: &["gif"],
        targets: &[target("mp4", "MP4 video"), target("apng", "Animated PNG")],
        compressible: true,
    },
    FormatFamily {
        extensions: &["txt", "md", "html", "htm", "docx", "epub"],
        targets: &[target("pdf", "PDF")],
        compressible: false,
    },
    FormatFamily {
        extensions: &["pdf"],
        targets: &[
            target("docx", "DOCX"),
            target("epub", "EPUB"),
            target("jpg", "JPG (first page)"),
        ],
        compressible: true,
    },
    FormatFamily {
        extensions: &["zip", "tar", "gz", "tgz"],
        targets: &[],
        compressible: true,
    },
];

fn normalize(ext: &str) -> &str {
    match ext {
        "jpeg" | "jfif" => "jpg",
        "tif" => "tiff",
        other => other,
    }
}

pub fn family_for(ext: &str) -> Option<&'static FormatFamily> {
    let normalized = normalize(ext);
    FAMILIES
        .iter()
        .find(|family| family.extensions.contains(&normalized))
}

pub fn conversion_targets(ext: &str) -> Vec<ConversionTarget> {
    let normalized = normalize(ext);
    family_for(ext)
        .map(|family| {
            family
                .targets
                .iter()
                .copied()
                .filter(|target| normalize(target.format) != normalized)
                .collect()
        })
        .unwrap_or_default()
}

pub fn compressible(ext: &str) -> bool {
    family_for(ext)
        .map(|family| family.compressible)
        .unwrap_or(false)
}

pub fn all_families() -> &'static [FormatFamily] {
    FAMILIES
}
