//! Shared option types and enums.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ConversionOptions {
    pub target_format: String,
    pub quality: u8,
    pub output_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct CompressionOptions {
    pub level: u8,
    pub quality: u8,
    pub output_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsciiCharset {
    Standard,
    Dense,
    Detailed,
    Blocks,
    Braille,
    Numeric,
    Minimal,
}

impl AsciiCharset {
    pub fn characters(&self) -> &'static str {
        match self {
            AsciiCharset::Standard => "@%#*+=-:. ",
            AsciiCharset::Dense => "$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\\|()1{}[]?-_+~<>i!lI;:,\"^`'. ",
            AsciiCharset::Detailed => "MWNXK0Okxdolc:;,'... ",
            AsciiCharset::Blocks => "\u{2588}\u{2593}\u{2592}\u{2591} ",
            AsciiCharset::Braille => "\u{28FF}\u{28FE}\u{28BC}\u{28B8}\u{2830}\u{2820} ",
            AsciiCharset::Numeric => "896543210 ",
            AsciiCharset::Minimal => "#*:. ",
        }
    }
}

#[derive(Debug, Clone)]
pub struct AsciiOptions {
    pub width: Option<u32>,
    pub charset: AsciiCharset,
    pub colored: bool,
    pub invert: bool,
    pub export_path: Option<PathBuf>,
    pub font_aspect_ratio: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumAlgorithm {
    Md5,
    Sha256,
    Sha1,
    Sha512,
}

#[derive(Debug, Clone)]
pub struct TaskResult {
    pub input_path: PathBuf,
    pub output_path: Option<PathBuf>,
    pub original_size: u64,
    pub result_size: Option<u64>,
    pub success: bool,
    pub message: String,
    pub elapsed_ms: u128,
}
