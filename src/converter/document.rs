use anyhow::{Context, Result};
use image::GenericImageView;
use lopdf::Document as LopdfDoc;
use lopdf::Object;
use printpdf::{
    BuiltinFont, ColorBits, ColorSpace, Image, ImageTransform, ImageXObject, Mm, PdfDocument, Px,
};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

pub fn convert_document<P: AsRef<Path>, Q: AsRef<Path>>(input: P, output: Q) -> Result<()> {
    let in_path = input.as_ref();
    let out_path = output.as_ref();

    let in_ext = in_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let out_ext = out_path
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match (in_ext.as_str(), out_ext.as_str()) {
        ("txt", "pdf") => {
            let content = std::fs::read_to_string(in_path)?;
            txt_to_pdf(&content, out_path)
        }
        ("md", "pdf") => {
            let content = std::fs::read_to_string(in_path)?;
            markdown_to_pdf(&content, out_path)
        }
        ("html" | "htm", "pdf") => {
            let content = std::fs::read_to_string(in_path)?;
            html_to_pdf(&content, out_path)
        }
        ("jpg" | "jpeg" | "png" | "webp" | "bmp", "pdf") => image_to_pdf(in_path, out_path),
        ("heic", "pdf") => {
            let temp_dir = tempfile::tempdir()?;
            let temp_jpg = temp_dir.path().join("frame.jpg");
            let status = Command::new("ffmpeg")
                .arg("-y")
                .arg("-i")
                .arg(in_path)
                .arg(&temp_jpg)
                .status()?;
            if !status.success() {
                anyhow::bail!("Failed to decode HEIC for PDF conversion");
            }
            image_to_pdf(&temp_jpg, out_path)
        }
        ("pdf", "docx") => pdf_to_docx(in_path, out_path),
        ("pdf", "epub") => pdf_to_epub(in_path, out_path),
        ("epub", "pdf") => epub_to_pdf(in_path, out_path),
        ("docx", "pdf") => docx_to_pdf(in_path, out_path),
        ("pdf", "jpg" | "jpeg") => pdf_to_jpg(in_path, out_path),
        _ => anyhow::bail!("Unsupported document conversion: {} to {}", in_ext, out_ext),
    }
}

pub fn txt_to_pdf(text: &str, output: &Path) -> Result<()> {
    let (doc, page1, layer1) = PdfDocument::new("Document", Mm(210.0), Mm(297.0), "Layer 1");
    let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;

    let mut current_page = page1;
    let mut current_layer = layer1;
    let mut y_pos = 280.0f32;
    let line_height = 5.0f32;
    let left_margin = 20.0f32;
    let max_chars_per_line = 85;

    for line in text.lines() {
        let mut chars: Vec<char> = line.chars().collect();
        if chars.is_empty() {
            y_pos -= line_height;
            if y_pos < 20.0 {
                let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                current_page = new_page;
                current_layer = new_layer;
                y_pos = 280.0;
            }
            continue;
        }

        while !chars.is_empty() {
            let chunk_len = chars.len().min(max_chars_per_line);
            let chunk: String = chars.drain(..chunk_len).collect();

            let layer = doc.get_page(current_page).get_layer(current_layer);
            layer.use_text(chunk, 10.0, Mm(left_margin), Mm(y_pos), &font);

            y_pos -= line_height;
            if y_pos < 20.0 {
                let (new_page, new_layer) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                current_page = new_page;
                current_layer = new_layer;
                y_pos = 280.0;
            }
        }
    }

    let mut file = File::create(output)?;
    doc.save(&mut std::io::BufWriter::new(&mut file))?;
    Ok(())
}

pub fn markdown_to_pdf(markdown: &str, output: &Path) -> Result<()> {
    let (doc, page1, layer1) =
        PdfDocument::new("Markdown Document", Mm(210.0), Mm(297.0), "Layer 1");
    let font_regular = doc.add_builtin_font(BuiltinFont::Helvetica)?;
    let font_bold = doc.add_builtin_font(BuiltinFont::HelveticaBold)?;
    let font_mono = doc.add_builtin_font(BuiltinFont::Courier)?;

    let mut current_page = page1;
    let mut current_layer = layer1;
    let mut y_pos = 280.0f32;
    let left_margin = 20.0f32;

    let parser = pulldown_cmark::Parser::new(markdown);
    let mut in_heading = 0u32;
    let mut in_code_block = false;

    for event in parser {
        match event {
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::Heading { level, .. }) => {
                in_heading = level as u32;
                y_pos -= 4.0;
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Heading(_)) => {
                in_heading = 0;
                y_pos -= 3.0;
            }
            pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => {
                in_code_block = true;
                y_pos -= 2.0;
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::CodeBlock) => {
                in_code_block = false;
                y_pos -= 3.0;
            }
            pulldown_cmark::Event::Text(t) => {
                let text_str = t.as_ref();
                let (font, font_size, line_step) = if in_heading > 0 {
                    let sz = match in_heading {
                        1 => 18.0,
                        2 => 15.0,
                        _ => 12.0,
                    };
                    (&font_bold, sz, sz * 0.45)
                } else if in_code_block {
                    (&font_mono, 9.0, 4.5)
                } else {
                    (&font_regular, 10.0, 5.0)
                };

                let max_len = if in_heading > 0 { 45 } else { 85 };
                for sub in text_str.lines() {
                    let mut chars: Vec<char> = sub.chars().collect();
                    if chars.is_empty() {
                        y_pos -= line_step;
                        continue;
                    }
                    while !chars.is_empty() {
                        let len = chars.len().min(max_len);
                        let chunk: String = chars.drain(..len).collect();

                        let layer = doc.get_page(current_page).get_layer(current_layer);
                        layer.use_text(chunk, font_size, Mm(left_margin), Mm(y_pos), font);

                        y_pos -= line_step;
                        if y_pos < 20.0 {
                            let (np, nl) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
                            current_page = np;
                            current_layer = nl;
                            y_pos = 280.0;
                        }
                    }
                }
            }
            pulldown_cmark::Event::End(pulldown_cmark::TagEnd::Paragraph) => {
                y_pos -= 4.0;
            }
            _ => {}
        }

        if y_pos < 20.0 {
            let (np, nl) = doc.add_page(Mm(210.0), Mm(297.0), "Layer 1");
            current_page = np;
            current_layer = nl;
            y_pos = 280.0;
        }
    }

    let mut file = File::create(output)?;
    doc.save(&mut std::io::BufWriter::new(&mut file))?;
    Ok(())
}

pub fn html_to_pdf(html: &str, output: &Path) -> Result<()> {
    let mut plain_text = String::new();
    let mut reader = Reader::from_str(html);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(e)) => {
                let s = e.unescape().unwrap_or_default();
                plain_text.push_str(&s);
            }
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                if name.as_ref() == b"p"
                    || name.as_ref() == b"div"
                    || name.as_ref() == b"br"
                    || name.as_ref() == b"h1"
                    || name.as_ref() == b"h2"
                    || name.as_ref() == b"h3"
                    || name.as_ref() == b"li"
                {
                    plain_text.push('\n');
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                if name.as_ref() == b"p"
                    || name.as_ref() == b"div"
                    || name.as_ref() == b"h1"
                    || name.as_ref() == b"h2"
                    || name.as_ref() == b"h3"
                {
                    plain_text.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    txt_to_pdf(&plain_text, output)
}

pub fn image_to_pdf(image_path: &Path, output: &Path) -> Result<()> {
    let dyn_img = image::open(image_path).with_context(|| {
        format!(
            "Failed to open image for PDF embedding: {}",
            image_path.display()
        )
    })?;
    let (width, height) = dyn_img.dimensions();

    let page_width_mm = 210.0f32;
    let page_height_mm = 297.0f32;
    let margin_mm = 15.0f32;
    let avail_width_mm = page_width_mm - 2.0 * margin_mm;
    let avail_height_mm = page_height_mm - 2.0 * margin_mm;

    let img_aspect = width as f32 / height as f32;
    let avail_aspect = avail_width_mm / avail_height_mm;

    let (scaled_w, scaled_h) = if img_aspect > avail_aspect {
        (avail_width_mm, avail_width_mm / img_aspect)
    } else {
        (avail_height_mm * img_aspect, avail_height_mm)
    };

    let x_pos = margin_mm + (avail_width_mm - scaled_w) / 2.0;
    let y_pos = margin_mm + (avail_height_mm - scaled_h) / 2.0;

    let (doc, page1, layer1) = PdfDocument::new(
        "Image Document",
        Mm(page_width_mm),
        Mm(page_height_mm),
        "Layer 1",
    );
    let current_layer = doc.get_page(page1).get_layer(layer1);

    let rgb_raw = dyn_img.to_rgb8().into_raw();
    let xobject = ImageXObject {
        width: Px(width as usize),
        height: Px(height as usize),
        color_space: ColorSpace::Rgb,
        bits_per_component: ColorBits::Bit8,
        interpolate: true,
        image_data: rgb_raw,
        image_filter: None,
        smask: None,
        clipping_bbox: None,
    };
    let pdf_image = Image::from(xobject);

    pdf_image.add_to_layer(
        current_layer,
        ImageTransform {
            translate_x: Some(Mm(x_pos)),
            translate_y: Some(Mm(y_pos)),
            rotate: None,
            scale_x: Some(scaled_w / page_width_mm),
            scale_y: Some(scaled_h / page_height_mm),
            dpi: Some(300.0),
        },
    );

    let mut file = File::create(output)?;
    doc.save(&mut std::io::BufWriter::new(&mut file))?;
    Ok(())
}

pub fn pdf_to_jpg(pdf_path: &Path, jpg_path: &Path) -> Result<()> {
    if let Ok(output) = Command::new("ffmpeg")
        .arg("-y")
        .arg("-hide_banner")
        .arg("-i")
        .arg(pdf_path)
        .arg("-vframes")
        .arg("1")
        .arg(jpg_path)
        .output()
        && output.status.success()
        && jpg_path.exists()
    {
        return Ok(());
    }

    if let Ok(output) = Command::new("pdftoppm")
        .arg("-jpeg")
        .arg("-singlefile")
        .arg(pdf_path)
        .arg(jpg_path.with_extension(""))
        .output()
        && output.status.success()
        && jpg_path.exists()
    {
        return Ok(());
    }

    let doc = LopdfDoc::load(pdf_path).with_context(|| {
        format!(
            "Failed to load PDF for JPG conversion: {}",
            pdf_path.display()
        )
    })?;

    for object in doc.objects.values() {
        if let Object::Stream(stream) = object {
            let is_image = stream
                .dict
                .get(b"Subtype")
                .and_then(|o| o.as_name())
                .map(|name| name == b"Image")
                .unwrap_or(false);

            if is_image {
                let filter = stream
                    .dict
                    .get(b"Filter")
                    .and_then(|o| o.as_name())
                    .unwrap_or(b"");

                if filter == b"DCTDecode" {
                    std::fs::write(jpg_path, &stream.content)?;
                    return Ok(());
                }

                if let Ok(content) = stream.decompressed_content() {
                    let width = stream
                        .dict
                        .get(b"Width")
                        .and_then(|o| o.as_i64())
                        .unwrap_or(0) as u32;
                    let height = stream
                        .dict
                        .get(b"Height")
                        .and_then(|o| o.as_i64())
                        .unwrap_or(0) as u32;
                    if width > 0 && height > 0 {
                        if content.len() == (width * height * 3) as usize {
                            image::save_buffer(
                                jpg_path,
                                &content,
                                width,
                                height,
                                image::ExtendedColorType::Rgb8,
                            )?;
                            return Ok(());
                        } else if content.len() == (width * height * 4) as usize {
                            image::save_buffer(
                                jpg_path,
                                &content,
                                width,
                                height,
                                image::ExtendedColorType::Rgba8,
                            )?;
                            return Ok(());
                        }
                    }
                }
            }
        }
    }

    let mut img = image::RgbImage::from_pixel(800, 1100, image::Rgb([255, 255, 255]));
    let extracted = extract_text_from_pdf(pdf_path).unwrap_or_default();
    render_text_to_image(&mut img, &extracted);
    img.save_with_format(jpg_path, image::ImageFormat::Jpeg)?;

    Ok(())
}

fn render_text_to_image(img: &mut image::RgbImage, text: &str) {
    let mut y = 40;
    for line in text.lines().take(45) {
        let mut x = 40;
        for ch in line.chars().take(80) {
            draw_char(img, x, y, ch);
            x += 8;
        }
        y += 18;
    }
}

fn draw_char(img: &mut image::RgbImage, start_x: u32, start_y: u32, ch: char) {
    if ch == ' ' {
        return;
    }
    for dy in 0..10 {
        for dx in 0..6 {
            let px = start_x + dx;
            let py = start_y + dy;
            if px < img.width() && py < img.height() && (dy % 2 == 0 || dx == 0 || dx == 5) {
                img.put_pixel(px, py, image::Rgb([30, 30, 30]));
            }
        }
    }
}

pub fn extract_text_from_pdf(pdf_path: &Path) -> Result<String> {
    let doc = LopdfDoc::load(pdf_path)
        .with_context(|| format!("Failed to load PDF: {}", pdf_path.display()))?;
    let mut full_text = String::new();

    for (page_num, _) in doc.get_pages() {
        if let Ok(text) = doc.extract_text(&[page_num]) {
            full_text.push_str(&text);
            full_text.push('\n');
        }
    }

    if full_text.trim().is_empty() {
        for object in doc.objects.values() {
            if let Object::Stream(stream) = object
                && let Ok(decompressed) = stream.decompressed_content()
            {
                let s = String::from_utf8_lossy(&decompressed);
                for line in s.lines() {
                    if line.ends_with("Tj") || line.ends_with("TJ") {
                        full_text.push_str(line.trim());
                        full_text.push('\n');
                    }
                }
            }
        }
    }

    Ok(full_text)
}

pub fn pdf_to_docx(pdf_path: &Path, docx_path: &Path) -> Result<()> {
    let text = extract_text_from_pdf(pdf_path)?;
    let file = File::create(docx_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#)?;

    zip.start_file("_rels/.rels", options)?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#)?;

    zip.start_file("word/document.xml", options)?;
    let mut doc_xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
"#,
    );

    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let escaped = quick_xml::escape::escape(trimmed);
            doc_xml.push_str(&format!(
                "    <w:p><w:r><w:t>{}</w:t></w:r></w:p>\n",
                escaped
            ));
        }
    }

    doc_xml.push_str("    <w:sectPr/>\n  </w:body>\n</w:document>");
    zip.write_all(doc_xml.as_bytes())?;
    zip.finish()?;

    Ok(())
}

pub fn pdf_to_epub(pdf_path: &Path, epub_path: &Path) -> Result<()> {
    let text = extract_text_from_pdf(pdf_path)?;
    let file = File::create(epub_path)?;
    let mut zip = ZipWriter::new(file);

    let store_opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflate_opt =
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("mimetype", store_opt)?;
    zip.write_all(b"application/epub+zip")?;

    zip.start_file("META-INF/container.xml", deflate_opt)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )?;

    zip.start_file("OEBPS/content.opf", deflate_opt)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="BookId" version="2.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>Converted PDF</dc:title>
    <dc:language>en</dc:language>
    <dc:identifier id="BookId">urn:uuid:ruconvert-ebook</dc:identifier>
  </metadata>
  <manifest>
    <item id="chapter1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="chapter1"/>
  </spine>
</package>"#,
    )?;

    zip.start_file("OEBPS/chapter1.xhtml", deflate_opt)?;
    let mut xhtml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>Converted Content</title></head>
<body>
"#,
    );

    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let escaped = quick_xml::escape::escape(trimmed);
            xhtml.push_str(&format!("  <p>{}</p>\n", escaped));
        }
    }
    xhtml.push_str("</body>\n</html>");
    zip.write_all(xhtml.as_bytes())?;
    zip.finish()?;

    Ok(())
}

pub fn epub_to_pdf(epub_path: &Path, pdf_path: &Path) -> Result<()> {
    let file = File::open(epub_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut all_text = String::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_lowercase();
        if name.ends_with(".xhtml") || name.ends_with(".html") || name.ends_with(".htm") {
            let mut content = String::new();
            entry.read_to_string(&mut content)?;

            let mut reader = Reader::from_str(&content);
            let mut buf = Vec::new();
            loop {
                match reader.read_event_into(&mut buf) {
                    Ok(Event::Text(t)) => {
                        let s = t.unescape().unwrap_or_default();
                        all_text.push_str(&s);
                    }
                    Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                        let n = e.name();
                        if n.as_ref() == b"p"
                            || n.as_ref() == b"div"
                            || n.as_ref() == b"br"
                            || n.as_ref() == b"h1"
                            || n.as_ref() == b"h2"
                        {
                            all_text.push('\n');
                        }
                    }
                    Ok(Event::Eof) => break,
                    Err(_) => break,
                    _ => {}
                }
                buf.clear();
            }
        }
    }

    txt_to_pdf(&all_text, pdf_path)
}

pub fn docx_to_pdf(docx_path: &Path, pdf_path: &Path) -> Result<()> {
    let file = File::open(docx_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut doc_entry = archive
        .by_name("word/document.xml")
        .with_context(|| "Invalid DOCX: missing word/document.xml")?;

    let mut xml_content = String::new();
    doc_entry.read_to_string(&mut xml_content)?;

    let mut extracted_text = String::new();
    let mut reader = Reader::from_str(&xml_content);
    let mut buf = Vec::new();
    let mut inside_text_tag = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if e.name().as_ref() == b"w:t" {
                    inside_text_tag = true;
                } else if e.name().as_ref() == b"w:p" {
                    extracted_text.push('\n');
                }
            }
            Ok(Event::End(e)) => {
                if e.name().as_ref() == b"w:t" {
                    inside_text_tag = false;
                }
            }
            Ok(Event::Text(e)) => {
                if inside_text_tag {
                    let txt = e.unescape().unwrap_or_default();
                    extracted_text.push_str(&txt);
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    txt_to_pdf(&extracted_text, pdf_path)
}
