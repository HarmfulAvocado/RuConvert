use anyhow::Result;
use flate2::Compression;
use flate2::write::GzEncoder;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tar::Builder;
use walkdir::WalkDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

pub fn create_archive<P: AsRef<Path>>(inputs: &[PathBuf], output: P, level: u8) -> Result<()> {
    let out_path = output.as_ref();
    let ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if out_path.to_string_lossy().ends_with(".tar.gz") || ext == "tgz" {
        create_tar_gz(inputs, out_path, level)
    } else if ext == "tar" {
        create_tar(inputs, out_path)
    } else {
        create_zip(inputs, out_path, level)
    }
}

fn create_zip(inputs: &[PathBuf], output: &Path, level: u8) -> Result<()> {
    let file = File::create(output)?;
    let mut zip = ZipWriter::new(file);

    let options = if level == 0 {
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)
    } else {
        SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(i64::from(level)))
    };

    for input in inputs {
        if input.is_file() {
            let name = input.file_name().unwrap_or_default().to_string_lossy();
            zip.start_file(name, options)?;
            let mut f = File::open(input)?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf)?;
            zip.write_all(&buf)?;
        } else if input.is_dir() {
            let prefix = input.parent().unwrap_or(input);
            for entry in WalkDir::new(input).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                let rel = path.strip_prefix(prefix).unwrap_or(path);
                let rel_str = rel.to_string_lossy().replace('\\', "/");

                if entry.file_type().is_file() {
                    zip.start_file(&rel_str, options)?;
                    let mut f = File::open(path)?;
                    let mut buf = Vec::new();
                    f.read_to_end(&mut buf)?;
                    zip.write_all(&buf)?;
                } else if entry.file_type().is_dir() && !rel_str.is_empty() {
                    zip.add_directory(&rel_str, options)?;
                }
            }
        }
    }

    zip.finish()?;
    Ok(())
}

fn create_tar_gz(inputs: &[PathBuf], output: &Path, level: u8) -> Result<()> {
    let file = File::create(output)?;
    let comp = Compression::new(level.clamp(0, 9) as u32);
    let enc = GzEncoder::new(file, comp);
    let mut tar = Builder::new(enc);

    for input in inputs {
        let name = input.file_name().unwrap_or_default().to_string_lossy();
        if input.is_file() {
            let mut f = File::open(input)?;
            tar.append_file(&*name, &mut f)?;
        } else if input.is_dir() {
            tar.append_dir_all(&*name, input)?;
        }
    }

    tar.finish()?;
    Ok(())
}

fn create_tar(inputs: &[PathBuf], output: &Path) -> Result<()> {
    let file = File::create(output)?;
    let mut tar = Builder::new(file);

    for input in inputs {
        let name = input.file_name().unwrap_or_default().to_string_lossy();
        if input.is_file() {
            let mut f = File::open(input)?;
            tar.append_file(&*name, &mut f)?;
        } else if input.is_dir() {
            tar.append_dir_all(&*name, input)?;
        }
    }

    tar.finish()?;
    Ok(())
}

pub fn extract_archive<P: AsRef<Path>, Q: AsRef<Path>>(
    archive_path: P,
    target_dir: Q,
) -> Result<()> {
    let arch = archive_path.as_ref();
    let dest = target_dir.as_ref();

    if !dest.exists() {
        std::fs::create_dir_all(dest)?;
    }

    let ext = arch
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if arch.to_string_lossy().ends_with(".tar.gz") || ext == "tgz" {
        let file = File::open(arch)?;
        let tar = flate2::read::GzDecoder::new(file);
        let mut archive = tar::Archive::new(tar);
        archive.unpack(dest)?;
    } else if ext == "tar" {
        let file = File::open(arch)?;
        let mut archive = tar::Archive::new(file);
        archive.unpack(dest)?;
    } else {
        let file = File::open(arch)?;
        let mut zip = zip::ZipArchive::new(file)?;
        zip.extract(dest)?;
    }

    Ok(())
}
