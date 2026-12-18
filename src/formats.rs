//! Supported format families and their conversion targets.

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

const PNG_LOSSLESS: ConversionTarget = target("png", "PNG (lossless)");
const PNG: ConversionTarget = target("png", "PNG");
const JPEG: ConversionTarget = target("jpg", "JPEG");
const JPG_FIRST_PAGE: ConversionTarget = target("jpg", "JPG (first page)");
const WEBP: ConversionTarget = target("webp", "WebP");
const BMP: ConversionTarget = target("bmp", "BMP");
const TIFF: ConversionTarget = target("tiff", "TIFF");
const ICO: ConversionTarget = target("ico", "ICO");
const SVG: ConversionTarget = target("svg", "SVG (vectorized)");
const PDF: ConversionTarget = target("pdf", "PDF");
const MP4: ConversionTarget = target("mp4", "MP4 (H.264)");
const MKV: ConversionTarget = target("mkv", "MKV");
const MOV: ConversionTarget = target("mov", "MOV");
const AVI: ConversionTarget = target("avi", "AVI");
const WEBM: ConversionTarget = target("webm", "WebM");
const GIF: ConversionTarget = target("gif", "GIF");
const MP3_AUDIO: ConversionTarget = target("mp3", "MP3 audio");
const MP3: ConversionTarget = target("mp3", "MP3");
const WAV: ConversionTarget = target("wav", "WAV");
const FLAC: ConversionTarget = target("flac", "FLAC");
const OGG: ConversionTarget = target("ogg", "OGG");
const AAC: ConversionTarget = target("aac", "AAC");
const M4A: ConversionTarget = target("m4a", "M4A");
const MP4_VIDEO: ConversionTarget = target("mp4", "MP4 video");
const APNG: ConversionTarget = target("apng", "Animated PNG");
const DOCX: ConversionTarget = target("docx", "DOCX");
const EPUB: ConversionTarget = target("epub", "EPUB");

const IMAGE_TARGETS: &[ConversionTarget] = &[PNG_LOSSLESS, JPEG, WEBP, BMP, TIFF, ICO, SVG, PDF];
const BMP_TARGETS: &[ConversionTarget] = &[PNG_LOSSLESS, JPEG, WEBP, BMP, TIFF, SVG];
const AVIF_TARGETS: &[ConversionTarget] = &[PNG_LOSSLESS, JPEG, WEBP];
const HEIC_TARGETS: &[ConversionTarget] = &[JPEG, PNG_LOSSLESS, WEBP, PDF];
const SVG_TARGETS: &[ConversionTarget] = &[PNG, JPEG, WEBP];
const VIDEO_TARGETS: &[ConversionTarget] = &[MP4, MKV, MOV, AVI, WEBM, GIF, MP3_AUDIO];
const LEGACY_VIDEO_TARGETS: &[ConversionTarget] = &[MP4, MKV, MOV, AVI, GIF, MP3_AUDIO];
const AUDIO_TARGETS: &[ConversionTarget] = &[MP3, WAV, FLAC, OGG, AAC, M4A];
const LEGACY_AUDIO_TARGETS: &[ConversionTarget] = &[MP3, WAV, FLAC, AAC, M4A];
const GIF_TARGETS: &[ConversionTarget] = &[MP4_VIDEO, APNG];
const DOCUMENT_TARGETS: &[ConversionTarget] = &[PDF];
const PDF_TARGETS: &[ConversionTarget] = &[DOCX, EPUB, JPG_FIRST_PAGE];

pub static FAMILIES: &[FormatFamily] = &[
    FormatFamily {
        extensions: &["jpg", "png", "webp"],
        targets: IMAGE_TARGETS,
        compressible: true,
    },
    FormatFamily {
        extensions: &["bmp", "tiff", "ico"],
        targets: BMP_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["avif"],
        targets: AVIF_TARGETS,
        compressible: true,
    },
    FormatFamily {
        extensions: &["heic", "heif"],
        targets: HEIC_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["svg"],
        targets: SVG_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["mp4", "mkv", "mov", "avi", "webm"],
        targets: VIDEO_TARGETS,
        compressible: true,
    },
    FormatFamily {
        extensions: &["flv", "wmv"],
        targets: LEGACY_VIDEO_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["mp3", "wav", "flac", "aac", "m4a"],
        targets: AUDIO_TARGETS,
        compressible: true,
    },
    FormatFamily {
        extensions: &["ogg", "opus"],
        targets: LEGACY_AUDIO_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["gif"],
        targets: GIF_TARGETS,
        compressible: true,
    },
    FormatFamily {
        extensions: &["txt", "md", "html", "htm", "docx", "epub"],
        targets: DOCUMENT_TARGETS,
        compressible: false,
    },
    FormatFamily {
        extensions: &["pdf"],
        targets: PDF_TARGETS,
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
    FAMILIES.iter().find(|family| family.extensions.contains(&normalized))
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
    family_for(ext).map(|family| family.compressible).unwrap_or(false)
}

pub fn all_families() -> &'static [FormatFamily] {
    FAMILIES
}
