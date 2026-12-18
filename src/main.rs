pub mod ascii;
pub mod batch;
pub mod checksum;
pub mod compressor;
pub mod context_menu;
pub mod converter;
pub mod formats;
pub mod inspector;
pub mod installer;
pub mod progress;
pub mod types;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use colored::*;
use std::path::PathBuf;

use crate::ascii::render_and_export;
use crate::checksum::compute_checksum;
use crate::compressor::archive::create_archive;
use crate::compressor::run_compression_batch;
use crate::converter::run_conversion_batch;
use crate::inspector::inspect_file;
use crate::installer::InstallOptions;
use crate::progress::ProgressReporter;
use crate::types::{AsciiCharset, AsciiOptions, ChecksumAlgorithm, CompressionOptions, ConversionOptions};

#[derive(Parser, Debug)]
#[command(name = "ruconvert")]
#[command(author = "Ruconvert Contributors")]
#[command(version = "0.1.0")]
#[command(about = "High-performance, memory-safe offline file converter, compressor, and ASCII renderer")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Convert {
        #[arg(required = true, help = "Input file(s) or directories")]
        inputs: Vec<PathBuf>,

        #[arg(
            short = 'f',
            long = "format",
            required = true,
            help = "Target format extension (e.g. mp3, mp4, png, pdf, docx, epub, gif)"
        )]
        format: String,

        #[arg(
            short = 'q',
            long = "quality",
            default_value_t = 100,
            help = "Quality factor (1-100)"
        )]
        quality: u8,

        #[arg(short = 'o', long = "output-dir", help = "Optional target output directory")]
        output_dir: Option<PathBuf>,

        #[arg(
            short = 'y',
            long = "overwrite",
            default_value_t = true,
            help = "Overwrite existing output files"
        )]
        overwrite: bool,
    },

    Compress {
        #[arg(required = true, help = "Input file(s) or directories")]
        inputs: Vec<PathBuf>,

        #[arg(short = 'l', long = "level", default_value_t = 6, help = "Compression level (1-9)")]
        level: u8,

        #[arg(short = 'q', long = "quality", default_value_t = 80, help = "Quality factor (1-100)")]
        quality: u8,

        #[arg(short = 'o', long = "output-dir", help = "Optional target output directory")]
        output_dir: Option<PathBuf>,

        #[arg(
            short = 'a',
            long = "archive",
            help = "Bundle all inputs into an archive (.zip, .tar, .tar.gz)"
        )]
        archive: Option<PathBuf>,
    },

    Ascii {
        #[arg(required = true, help = "Input image file")]
        input: PathBuf,

        #[arg(
            short = 'w',
            long = "width",
            help = "Output width in columns (default: fits terminal width)"
        )]
        width: Option<u32>,

        #[arg(short = 'c', long = "charset", value_enum, default_value_t = CliAsciiCharset::Standard, help = "Character set palette")]
        charset: CliAsciiCharset,

        #[arg(long = "no-color", help = "Disable ANSI TrueColor rendering")]
        no_color: bool,

        #[arg(short = 'i', long = "invert", help = "Invert brightness mapping")]
        invert: bool,

        #[arg(short = 'e', long = "export", help = "Export output to text file")]
        export: Option<PathBuf>,
    },

    Inspect {
        #[arg(required = true, help = "Input file(s) to inspect")]
        inputs: Vec<PathBuf>,

        #[arg(long = "json", help = "Print metadata in JSON format")]
        json: bool,
    },

    Checksum {
        #[arg(required = true, help = "Input file(s) to compute hashes for")]
        inputs: Vec<PathBuf>,

        #[arg(short = 'a', long = "algo", value_enum, default_value_t = CliChecksumAlgo::Sha256, help = "Checksum algorithm")]
        algo: CliChecksumAlgo,
    },

    Install {
        #[arg(short = 'd', long = "dir", help = "Install directory (default: user bin directory)")]
        dir: Option<PathBuf>,

        #[arg(long = "dry-run", help = "Show what would happen without writing anything")]
        dry_run: bool,
    },

    Uninstall {
        #[arg(short = 'd', long = "dir", help = "Install directory (default: user bin directory)")]
        dir: Option<PathBuf>,

        #[arg(long = "dry-run", help = "Show what would happen without writing anything")]
        dry_run: bool,
    },

    #[cfg(windows)]
    #[command(name = "context-menu")]
    ContextMenu {
        #[arg(value_enum, help = "Install or uninstall the Explorer context menu")]
        action: ContextAction,
    },
}

#[cfg(windows)]
#[derive(ValueEnum, Clone, Copy, Debug)]
enum ContextAction {
    Install,
    Uninstall,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum CliAsciiCharset {
    Standard,
    Dense,
    Detailed,
    Blocks,
    Braille,
    Numeric,
    Minimal,
}

impl From<CliAsciiCharset> for AsciiCharset {
    fn from(val: CliAsciiCharset) -> Self {
        match val {
            CliAsciiCharset::Standard => AsciiCharset::Standard,
            CliAsciiCharset::Dense => AsciiCharset::Dense,
            CliAsciiCharset::Detailed => AsciiCharset::Detailed,
            CliAsciiCharset::Blocks => AsciiCharset::Blocks,
            CliAsciiCharset::Braille => AsciiCharset::Braille,
            CliAsciiCharset::Numeric => AsciiCharset::Numeric,
            CliAsciiCharset::Minimal => AsciiCharset::Minimal,
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum CliChecksumAlgo {
    Md5,
    Sha256,
    Sha1,
    Sha512,
}

impl From<CliChecksumAlgo> for ChecksumAlgorithm {
    fn from(val: CliChecksumAlgo) -> Self {
        match val {
            CliChecksumAlgo::Md5 => ChecksumAlgorithm::Md5,
            CliChecksumAlgo::Sha256 => ChecksumAlgorithm::Sha256,
            CliChecksumAlgo::Sha1 => ChecksumAlgorithm::Sha1,
            CliChecksumAlgo::Sha512 => ChecksumAlgorithm::Sha512,
        }
    }
}

fn calculate_total_bytes(paths: &[PathBuf]) -> (u64, u64) {
    let mut count = 0u64;
    let mut bytes = 0u64;

    for path in paths {
        if path.is_file() {
            count += 1;
            bytes += std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        } else if path.is_dir() {
            for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    count += 1;
                    bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
                }
            }
        }
    }

    (count, bytes)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let Some(command) = cli.command else {
        use clap::CommandFactory;
        Cli::command().print_help()?;
        println!();
        return Ok(());
    };

    match command {
        Commands::Convert {
            inputs,
            format,
            quality,
            output_dir,
            overwrite: _,
        } => {
            let (count, total_bytes) = calculate_total_bytes(&inputs);
            if count == 0 {
                eprintln!("{}", "No input files found.".red().bold());
                return Ok(());
            }

            let reporter = ProgressReporter::new_cli(count, total_bytes, "Converting files");
            let options = ConversionOptions {
                target_format: format,
                quality,
                output_dir,
            };

            let results = run_conversion_batch(&inputs, &options, &reporter);
            reporter.finish("Conversion complete.");

            let mut successful = 0;
            let mut failed = 0;

            println!("\n{}", "--- Conversion Summary ---".cyan().bold());
            for r in results {
                let fname = r.input_path.file_name().unwrap_or_default().to_string_lossy();
                if r.success {
                    successful += 1;
                    let out_name = r
                        .output_path
                        .as_ref()
                        .map(|p| p.file_name().unwrap_or_default().to_string_lossy())
                        .unwrap_or_default();
                    println!(
                        "  {} {} -> {} ({} ms)",
                        "[OK]".green().bold(),
                        fname,
                        out_name,
                        r.elapsed_ms
                    );
                } else {
                    failed += 1;
                    println!("  {} {}: {}", "[FAIL]".red().bold(), fname, r.message);
                }
            }
            println!(
                "Total: {} processed ({} succeeded, {} failed)\n",
                count, successful, failed
            );
        }

        Commands::Compress {
            inputs,
            level,
            quality,
            output_dir,
            archive,
        } => {
            if let Some(archive_out) = archive {
                println!(
                    "Archiving {} items into {} (Compression Level: {})...",
                    inputs.len(),
                    archive_out.display(),
                    level
                );
                create_archive(&inputs, &archive_out, level)?;
                let meta = std::fs::metadata(&archive_out)?;
                println!(
                    "{} Archive created successfully: {} ({:.2} MB)",
                    "[OK]".green().bold(),
                    archive_out.display(),
                    meta.len() as f64 / (1024.0 * 1024.0)
                );
                return Ok(());
            }

            let (count, total_bytes) = calculate_total_bytes(&inputs);
            if count == 0 {
                eprintln!("{}", "No input files found.".red().bold());
                return Ok(());
            }

            let reporter = ProgressReporter::new_cli(count, total_bytes, "Compressing files");
            let options = CompressionOptions {
                level,
                quality,
                output_dir,
            };

            let results = run_compression_batch(&inputs, &options, &reporter);
            reporter.finish("Compression complete.");

            let mut successful = 0;
            let mut failed = 0;

            println!("\n{}", "--- Compression Summary ---".cyan().bold());
            for r in results {
                let fname = r.input_path.file_name().unwrap_or_default().to_string_lossy();
                if r.success {
                    successful += 1;
                    let orig_kb = r.original_size as f64 / 1024.0;
                    let res_kb = r.result_size.unwrap_or(0) as f64 / 1024.0;
                    let savings = if orig_kb > 0.0 {
                        ((orig_kb - res_kb) / orig_kb) * 100.0
                    } else {
                        0.0
                    };
                    println!(
                        "  {} {}: {:.1} KB -> {:.1} KB ({:.1}% reduction)",
                        "[OK]".green().bold(),
                        fname,
                        orig_kb,
                        res_kb,
                        savings
                    );
                } else {
                    failed += 1;
                    println!("  {} {}: {}", "[FAIL]".red().bold(), fname, r.message);
                }
            }
            println!(
                "Total: {} processed ({} succeeded, {} failed)\n",
                count, successful, failed
            );
        }

        Commands::Ascii {
            input,
            width,
            charset,
            no_color,
            invert,
            export,
        } => {
            let options = AsciiOptions {
                width,
                charset: charset.into(),
                colored: !no_color,
                invert,
                export_path: export.clone(),
                font_aspect_ratio: 0.5,
            };

            let out = render_and_export(&input, &options)?;
            print!("{}", out.text);

            if let Some(exp) = export {
                println!("\n{} ASCII art exported to {}", "[OK]".green().bold(), exp.display());
            }
        }

        Commands::Inspect { inputs, json } => {
            let mut metadata_list = Vec::new();
            for path in &inputs {
                match inspect_file(path) {
                    Ok(meta) => {
                        if json {
                            metadata_list.push(meta);
                        } else {
                            println!("{}", "=".repeat(60).cyan());
                            println!("File: {}", meta.file_name.bold());
                            println!("Path: {}", meta.file_path);
                            println!("Size: {} ({} bytes)", meta.human_size.green(), meta.file_size_bytes);
                            println!("Extension: {}", meta.extension);
                            println!("MIME: {}", meta.mime_type.yellow());
                            if let Some(ref img) = meta.image_info {
                                println!("Image Details: {}", img);
                            }
                            if let Some(ref pdf) = meta.pdf_info {
                                println!("PDF Details: {}", pdf);
                            }
                            if let Some(ref arch) = meta.archive_info {
                                println!("Archive Details: {}", arch);
                            }
                            if let Some(ref dur) = meta.media_duration {
                                println!("Media Duration: {}", dur.cyan());
                            }
                            if !meta.media_streams.is_empty() {
                                println!("Streams:");
                                for (i, stream) in meta.media_streams.iter().enumerate() {
                                    println!(
                                        "  [Stream #{}] {}: {} ({})",
                                        i,
                                        stream.stream_type.cyan(),
                                        stream.codec.bold(),
                                        stream.details
                                    );
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("{} Failed to inspect {}: {}", "[FAIL]".red().bold(), path.display(), e);
                    }
                }
            }

            if json {
                println!("{}", serde_json::to_string_pretty(&metadata_list)?);
            }
        }

        Commands::Checksum { inputs, algo } => {
            let algorithm: ChecksumAlgorithm = algo.into();
            let (count, total_bytes) = calculate_total_bytes(&inputs);
            let reporter = ProgressReporter::new_cli(count, total_bytes, "Hashing files");

            println!("\n{} ({:?}):", "Calculating Checksums".cyan().bold(), algorithm);
            for path in &inputs {
                if path.is_file() {
                    let fname = path.file_name().unwrap_or_default().to_string_lossy();
                    reporter.inc_item(&fname);
                    match compute_checksum(path, algorithm, Some(&reporter)) {
                        Ok(res) => {
                            println!("  {}  {}", res.hash.green().bold(), path.display());
                        }
                        Err(e) => {
                            eprintln!("  {} {}: {}", "[FAIL]".red().bold(), path.display(), e);
                        }
                    }
                }
            }
            reporter.finish("Hashing complete.\n");
        }

        Commands::Install { dir, dry_run } => {
            let report = installer::install(&InstallOptions { dir, dry_run })?;

            let prefix = if dry_run {
                "[DRY RUN]".yellow().bold()
            } else {
                "[OK]".green().bold()
            };

            println!("\n{}", "--- Installation ---".cyan().bold());
            println!("  Source binary: {}", report.source_binary.display());
            println!("  Install dir:   {}", report.install_dir.display());

            if report.binary_copied {
                println!(
                    "  {} Installed executable as -> {}",
                    prefix,
                    report.binary_path.display()
                );
            } else {
                println!(
                    "  {} {} already up to date at {}",
                    prefix,
                    installer::binary_name(),
                    report.binary_path.display()
                );
            }

            if report.path_updated {
                println!(
                    "  {} {} on PATH ({})",
                    prefix,
                    report.install_dir.display(),
                    report.path_persisted_in
                );
            } else if dry_run {
                println!(
                    "  {} Would add {} to PATH ({})",
                    prefix,
                    report.install_dir.display(),
                    report.path_persisted_in
                );
            } else {
                println!(
                    "  {} Added {} to PATH ({})",
                    prefix,
                    report.install_dir.display(),
                    report.path_persisted_in
                );
            }

            if cfg!(windows) && !dry_run {
                match context_menu::install_with(&report.binary_path) {
                    Ok(()) => {}
                    Err(error) => println!(
                        "  {} Context menu was not installed: {}",
                        "[WARN]".yellow().bold(),
                        error
                    ),
                }
            }

            if installer::is_debug_artifact(&report.source_binary) && !dry_run {
                println!(
                    "  {} Installed a debug build - rebuild with 'cargo build --release' and run again for an optimized binary",
                    "[WARN]".yellow().bold()
                );
            }

            println!("\nRun 'ruconvert' from a new terminal session.\n");
        }

        Commands::Uninstall { dir, dry_run } => {
            let report = installer::uninstall(&InstallOptions { dir, dry_run })?;

            let prefix = if dry_run {
                "[DRY RUN]".yellow().bold()
            } else {
                "[OK]".green().bold()
            };

            println!("\n{}", "--- Uninstall ---".cyan().bold());
            println!("  Install dir: {}", report.install_dir.display());
            if report.binary_removed {
                if dry_run {
                    println!("  {} Would remove {}", prefix, report.binary_path.display());
                } else {
                    println!("  {} Removed {}", prefix, report.binary_path.display());
                }
            } else {
                println!("  {} {} not found", prefix, report.binary_path.display());
            }

            if report.path_updated {
                if dry_run {
                    println!("  {} Would remove PATH entry ({})", prefix, report.path_persisted_in);
                } else {
                    println!("  {} Removed PATH entry ({})", prefix, report.path_persisted_in);
                }
            } else {
                println!("  {} PATH entry not present ({})", prefix, report.path_persisted_in);
            }

            if cfg!(windows) && !dry_run {
                match context_menu::uninstall() {
                    Ok(()) => {}
                    Err(error) => println!("  {} Context menu was not removed: {}", "[WARN]".yellow().bold(), error),
                }
            }

            println!();
        }

        #[cfg(windows)]
        Commands::ContextMenu { action } => match action {
            ContextAction::Install => context_menu::install()?,
            ContextAction::Uninstall => context_menu::uninstall()?,
        },
    }

    Ok(())
}
