# Ruconvert

High-performance, CLI-based, offline file converter, compressor, and ASCII renderer written in Rust.


## Table of Contents

- [Features](#features)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [Commands](#commands)
- [Supported Formats](#supported-formats)
- [ASCII Art Options](#ascii-art-options)
- [Checksum Algorithms](#checksum-algorithms)
- [Windows Context Menu](#windows-context-menu)
- [Building from Source](#building-from-source)
- [License](#license)

## Features

- **Batch processing** with parallel execution and progress reporting
- **Zero-configuration** single binary with sensible defaults
- **Offline operation** - no telemetry, no network calls
- **Cross-platform** - Windows, macOS, Linux
- **Terminal UI** - interactive mode for visual workflows
- **Explorer context menu** - convert or compress files from the right-click menu on Windows
- **Extensive format support** - 50+ input/output formats

## Installation

### Pre-built Binaries

Check the [releases page](https://github.com/HarmfulAvocado/ruconvert/releases) for more info.

### Build from Source

```bash
git clone https://github.com/HarmfulAvocado/ruconvert.git
cd ruconvert
cargo build --release
./target/release/ruconvert install
```

The `install` command copies the binary to your user bin directory and adds it to PATH.

## Quick Start

```bash
# Convert image to WebP
ruconvert convert photo.jpg -f webp

# Compress a video
ruconvert compress video.mp4 -l 7

# Render image as ASCII art
ruconvert ascii image.png

# Inspect file metadata
ruconvert inspect document.pdf

# Calculate SHA256 checksum
ruconvert checksum file.txt -a sha256

# Launch interactive TUI
ruconvert tui

# Alternative launch interactive TUI
ruconvert

# Add convert/compress entries to the Windows right-click menu
ruconvert context-menu install
```

## Commands

### Convert

Convert files between formats. Supports batch processing of files and directories.

```bash
ruconvert convert <INPUT>... -f <FORMAT> [OPTIONS]
```

**Options:**
- `-f, --format <FORMAT>` - Target format extension (required)
- `-q, --quality <1-100>` - Quality factor (default: 100)
- `-o, --output-dir <DIR>` - Output directory
- `-y, --overwrite` - Overwrite existing files (default: true)

Conversions default to maximum quality. Use `compress` when the goal is a smaller file.

**Examples:**
```bash
# Single file
ruconvert convert image.png -f jpg

# Batch convert directory to WebP
ruconvert convert ./photos -f webp

# Convert multiple files to PDF
ruconvert convert doc.txt notes.md -f pdf

# Convert video to MP4
ruconvert convert movie.mov -f mp4
```

### Compress

Reduce file size while preserving format. Supports images, video, audio, PDF, GIF, and archives.

```bash
ruconvert compress <INPUT>... [OPTIONS]
```

**Options:**
- `-l, --level <1-9>` - Compression level (default: 6)
- `-q, --quality <1-100>` - Quality factor for lossy formats (default: 80)
- `-o, --output-dir <DIR>` - Output directory
- `-a, --archive <PATH>` - Bundle all inputs into archive (.zip, .tar, .tar.gz)

**Examples:**
```bash
# Compress JPEG with quality 75
ruconvert compress photo.jpg -q 75

# Compress video with high compression
ruconvert compress video.mp4 -l 8

# Compress PDF
ruconvert compress document.pdf

# Create archive
ruconvert compress ./folder -a archive.zip
```

### Ascii

Render images as colored ASCII art in the terminal.

```bash
ruconvert ascii <INPUT> [OPTIONS]
```

**Options:**
- `-w, --width <COLUMNS>` - Output width (default: terminal width)
- `-c, --charset <NAME>` - Character set (standard, dense, detailed, blocks, braille, numeric, minimal)
- `--no-color` - Disable ANSI TrueColor
- `-i, --invert` - Invert brightness mapping
- `-e, --export <FILE>` - Export to text file

**Examples:**
```bash
# Default rendering
ruconvert ascii image.png

# High detail with Braille characters
ruconvert ascii photo.jpg -c braille -w 120

# Export to file without color
ruconvert ascii image.png --no-color -e art.txt
```

### Inspect

Display detailed file metadata including dimensions, streams, and structure.

```bash
ruconvert inspect <INPUT>... [OPTIONS]
```

**Options:**
- `--json` - Output metadata as JSON

**Examples:**
```bash
# Inspect single file
ruconvert inspect video.mp4

# Batch inspect with JSON output
ruconvert inspect *.jpg --json
```

**Metadata includes:**
- File size, extension, MIME type
- Image dimensions and aspect ratio
- PDF version and page count
- Archive entry count and uncompressed size
- Media streams (video/audio/subtitle), codecs, duration

### Checksum

Compute cryptographic hashes for file verification.

```bash
ruconvert checksum <INPUT>... [OPTIONS]
```

**Options:**
- `-a, --algo <ALGORITHM>` - Algorithm: md5, sha1, sha256, sha512 (default: sha256)

**Examples:**
```bash
# SHA256 (default)
ruconvert checksum file.iso

# Multiple algorithms
ruconvert checksum download.zip -a md5
ruconvert checksum download.zip -a sha512
```

### TUI

Launch the Terminal User Interface for interactive file operations.

```bash
ruconvert tui
```

The TUI provides:
- File browser with preview and automatic directory refresh
- Per-file target format picker
- Conversions at maximum quality with no quality prompt
- Compression level control
- Real-time progress tracking
- Batch queue management

### Install

Install ruconvert to your user bin directory and add to PATH.

```bash
ruconvert install [OPTIONS]
```

**Options:**
- `-d, --dir <DIR>` - Custom install directory
- `--dry-run` - Show what would happen without writing

## Supported Formats

### Image Conversion

| Input Formats | Output Formats |
|---------------|----------------|
| JPEG (jpg, jpeg, jfif) | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| PNG | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| WebP | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| AVIF | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| BMP | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| TIFF (tif, tiff) | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| HEIC/HEIF | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |
| SVG | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF |
| RAW (CR2, NEF, ARW, DNG, RAW) | JPEG, PNG, WebP, AVIF, BMP, ICO, TIFF, SVG |

**Notes:**
- SVG output uses vectorization (PNG to SVG tracing)
- HEIC/HEIF and RAW formats require FFmpeg
- Quality parameter (1-100) applies to lossy formats

### Animation Conversion

| Conversion | Description |
|------------|-------------|
| Video → GIF | MP4, WebM, MOV, AVI to animated GIF |
| GIF → MP4 | Animated GIF to H.264 MP4 |
| GIF ↔ APNG | Bidirectional GIF and APNG conversion |
| Images → GIF | JPG, PNG sequences to animated GIF |

**Examples:**
```bash
ruconvert convert video.mp4 -f gif
ruconvert convert animation.gif -f mp4
ruconvert convert frame*.png -f gif
```

### Document Conversion

| Input | Output | Notes |
|-------|--------|-------|
| TXT | PDF | Plain text with pagination |
| MD | PDF | Markdown with headings, code blocks |
| HTML/HTM | PDF | Basic HTML to PDF |
| JPG/PNG/WebP/BMP/HEIC | PDF | Image embedded on A4 page |
| PDF | DOCX | Text extraction to Word |
| PDF | EPUB | Text extraction to EPUB |
| PDF | JPG/JPEG | First page as image |
| EPUB | PDF | Chapter content to PDF |
| DOCX | PDF | Text extraction to PDF |

**Examples:**
```bash
ruconvert convert notes.md -f pdf
ruconvert convert document.pdf -f docx
ruconvert convert image.png -f pdf
ruconvert convert book.epub -f pdf
```

### Video and Audio Conversion

**Video Output Formats:** MP4, MKV, AVI, MOV, WebM  
**Audio Output Formats:** MP3, OGG, WAV, FLAC, AAC, M4A, Opus

| Input | Supported Output |
|-------|------------------|
| MP4, MKV, AVI, MOV, WebM, FLV, WMV | All video + audio formats |
| MP3, WAV, FLAC, AAC, OGG, M4A, Opus | All audio formats |

**Encoding defaults:**
- MP4: H.264 / AAC, CRF 23, faststart
- MKV: H.264 / AAC, CRF 22
- WebM: VP9 / Opus, CRF 30
- MP3: LAME 320 kbps
- FLAC: Compression level 8

**Examples:**
```bash
ruconvert convert video.mov -f mp4
ruconvert convert audio.wav -f mp3
ruconvert convert song.flac -f ogg
```

### Image Compression

| Format | Method | Level Range |
|--------|--------|-------------|
| JPEG | mozjpeg encoder | 1-9 (quality mapping) |
| PNG | zlib (fast/default/best) | 1-9 |
| WebP | FFmpeg libwebp | 1-9 (quality + compression) |
| AVIF | FFmpeg libsvtav1 | 1-9 (CRF mapping) |

**Examples:**
```bash
ruconvert compress photo.jpg -l 7 -q 80
ruconvert compress image.png -l 9
ruconvert compress picture.webp -l 5
```

### Media Compression

| Format | Video Codec | Audio Codec | Level Mapping |
|--------|-------------|-------------|---------------|
| MP4, MKV, MOV, AVI, WebM | H.264 | AAC 128k | CRF 22-38, preset medium/slower |
| MP3 | - | LAME | 256k→96k by level |
| WAV | - | PCM | 44.1kHz→22.05kHz by level |
| FLAC | - | FLAC | Level 0-8 |
| AAC/M4A | - | AAC | 192k→64k by level |

**Examples:**
```bash
ruconvert compress video.mp4 -l 8
ruconvert compress song.mp3 -l 9
ruconvert compress audio.wav -l 5
```

### PDF Compression

- Object pruning and zero-length stream removal
- Stream recompression with FlateDecode (zlib best)
- Metadata preservation

```bash
ruconvert compress document.pdf
```

### GIF Compression

- Frame rate reduction (15→10 fps by level)
- Scale reduction (100% to 60% by level)
- Palette optimization (192→32 colors by level)
- Bayer dithering

```bash
ruconvert compress animation.gif -l 7
```

### Archive Creation

| Format | Compression |
|--------|-------------|
| ZIP | Deflate (level 1-9) or Stored (level 0) |
| TAR | Uncompressed |
| TAR.GZ / TGZ | Gzip (level 1-9) |

```bash
ruconvert compress folder/ -a archive.zip -l 6
ruconvert compress folder/ -a archive.tar.gz -l 9
```

## ASCII Art Options

### Character Sets

| Name | Characters | Best For |
|------|------------|----------|
| `standard` | `@%#*+=-:. ` | General purpose |
| `dense` | `$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\|()1{}[]?-_+~<>i!lI;:,"^`'. ` | High detail |
| `detailed` | `MWNXK0Okxdolc:;,'... ` | Balanced detail |
| `blocks` | `█▓▒░ ` | Block-style rendering |
| `braille` | `⣿⣾⢼⢸⠰⠠ ` | Maximum resolution |
| `numeric` | `896543210 ` | Numeric density |
| `minimal` | `#*:. ` | Compact output |

### Font Aspect Ratio

Default 0.5 compensates for terminal character cell proportions (height ≈ 2× width).

## Checksum Algorithms

| Algorithm | Output Length | Use Case |
|-----------|---------------|----------|
| MD5 | 128-bit (32 hex) | Legacy compatibility |
| SHA-1 | 160-bit (40 hex) | Legacy compatibility |
| SHA-256 | 256-bit (64 hex) | Default, recommended |
| SHA-512 | 512-bit (128 hex) | High security |

## Windows Context Menu

Register RuConvert in the File Explorer right-click menu. Entries are added per supported file type and run hidden, so no terminal window opens.

```bash
# Add the context menu entries
ruconvert context-menu install

# Remove them
ruconvert context-menu remove
```

Right-click a supported file and choose:

- `RuConvert > Compress` - reduce the file size in place
- `RuConvert > Convert to` - pick a target format at maximum quality

The menu points at the executable that ran the install command. Run `ruconvert install` first and then `ruconvert context-menu install` from the installed copy to keep a stable target. On Windows 11 the entry appears under `Show more options`.

Shell integration is Windows-only. On Linux, use the CLI or your file manager's script/action system.

## Building from Source

### Prerequisites

- Rust 1.75+ (install via [rustup](https://rustup.rs))
- FFmpeg (for video/audio/HEIC/RAW support)
- CMake (for some dependencies)
- On Windows, either Visual Studio Build Tools with the Desktop development with C++ workload, or a MinGW-w64 toolchain with the GNU Rust target

### Build

```bash
git clone https://github.com/HarmfulAvocado/ruconvert.git
cd ruconvert
cargo build --release
```

If the MSVC linker is unavailable, build with the GNU toolchain instead:

```bash
cargo +stable-x86_64-pc-windows-gnu build --release
```

Binary location: `target/release/ruconvert` (or `ruconvert.exe` on Windows)

---

## License

MIT License - see [LICENSE](LICENSE) for details.
