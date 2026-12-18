//! Computes file hashes.

use anyhow::{Context, Result};
use hex::ToHex;
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use crate::progress::ProgressReporter;
use crate::types::ChecksumAlgorithm;

pub struct ChecksumResult {
    pub algorithm: ChecksumAlgorithm,
    pub hash: String,
    pub bytes_read: u64,
}

pub fn compute_checksum<P: AsRef<Path>>(
    path: P,
    algorithm: ChecksumAlgorithm,
    reporter: Option<&ProgressReporter>,
) -> Result<ChecksumResult> {
    let path = path.as_ref();
    let file = File::open(path).with_context(|| format!("Failed to open file for checksum: {}", path.display()))?;
    let mut reader = BufReader::with_capacity(128 * 1024, file);

    let (hash, bytes_read) = match algorithm {
        ChecksumAlgorithm::Md5 => hash_reader::<Md5>(&mut reader, reporter)?,
        ChecksumAlgorithm::Sha256 => hash_reader::<Sha256>(&mut reader, reporter)?,
        ChecksumAlgorithm::Sha1 => hash_reader::<Sha1>(&mut reader, reporter)?,
        ChecksumAlgorithm::Sha512 => hash_reader::<Sha512>(&mut reader, reporter)?,
    };

    Ok(ChecksumResult {
        algorithm,
        hash,
        bytes_read,
    })
}

fn hash_reader<D: Digest + Default>(
    reader: &mut impl Read,
    reporter: Option<&ProgressReporter>,
) -> Result<(String, u64)> {
    let mut hasher = D::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut total_bytes = 0u64;

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        total_bytes += read as u64;
        if let Some(reporter) = reporter {
            reporter.inc_bytes(read as u64);
        }
    }

    Ok((hasher.finalize().encode_hex::<String>(), total_bytes))
}
