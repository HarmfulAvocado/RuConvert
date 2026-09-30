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
    let path_ref = path.as_ref();
    let file = File::open(path_ref)
        .with_context(|| format!("Failed to open file for checksum: {}", path_ref.display()))?;
    let mut reader = BufReader::with_capacity(128 * 1024, file);
    let mut buffer = [0u8; 64 * 1024];
    let mut total_bytes = 0u64;

    match algorithm {
        ChecksumAlgorithm::Md5 => {
            let mut hasher = Md5::new();
            loop {
                let n = reader.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
                total_bytes += n as u64;
                if let Some(r) = reporter {
                    r.inc_bytes(n as u64);
                }
            }
            let hash_bytes = hasher.finalize();
            Ok(ChecksumResult {
                algorithm,
                hash: hash_bytes.encode_hex::<String>(),
                bytes_read: total_bytes,
            })
        }
        ChecksumAlgorithm::Sha256 => {
            let mut hasher = Sha256::new();
            loop {
                let n = reader.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
                total_bytes += n as u64;
                if let Some(r) = reporter {
                    r.inc_bytes(n as u64);
                }
            }
            let hash_bytes = hasher.finalize();
            Ok(ChecksumResult {
                algorithm,
                hash: hash_bytes.encode_hex::<String>(),
                bytes_read: total_bytes,
            })
        }
        ChecksumAlgorithm::Sha1 => {
            let mut hasher = Sha1::new();
            loop {
                let n = reader.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
                total_bytes += n as u64;
                if let Some(r) = reporter {
                    r.inc_bytes(n as u64);
                }
            }
            let hash_bytes = hasher.finalize();
            Ok(ChecksumResult {
                algorithm,
                hash: hash_bytes.encode_hex::<String>(),
                bytes_read: total_bytes,
            })
        }
        ChecksumAlgorithm::Sha512 => {
            let mut hasher = Sha512::new();
            loop {
                let n = reader.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buffer[..n]);
                total_bytes += n as u64;
                if let Some(r) = reporter {
                    r.inc_bytes(n as u64);
                }
            }
            let hash_bytes = hasher.finalize();
            Ok(ChecksumResult {
                algorithm,
                hash: hash_bytes.encode_hex::<String>(),
                bytes_read: total_bytes,
            })
        }
    }
}
