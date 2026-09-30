use anyhow::{Context, Result};
use lopdf::{Document, Object, Stream};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::types::CompressionOptions;

pub fn compress_pdf<P: AsRef<Path>, Q: AsRef<Path>>(
    input: P,
    output: Q,
    _options: &CompressionOptions,
) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let mut doc = Document::load(in_path)
        .with_context(|| format!("Failed to load PDF for compression: {}", in_path.display()))?;

    doc.prune_objects();
    doc.delete_zero_length_streams();

    for (_, object) in doc.objects.iter_mut() {
        if let Object::Stream(ref mut stream) = *object {
            compress_stream(stream);
        }
    }

    doc.compress();

    let file = File::create(out_path)?;
    let mut writer = BufWriter::new(file);
    doc.save_to(&mut writer)?;

    Ok(())
}

fn compress_stream(stream: &mut Stream) {
    if let Ok(content) = stream.decompressed_content() {
        use flate2::write::ZlibEncoder;
        use flate2::Compression;
        use std::io::Write;

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
        if encoder.write_all(&content).is_ok() {
            if let Ok(compressed) = encoder.finish() {
                if compressed.len() < stream.content.len() || stream.content.is_empty() {
                    stream.set_content(compressed);
                    stream.dict.set("Filter", Object::Name(b"FlateDecode".to_vec()));
                }
            }
        }
    }
}
