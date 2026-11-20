use anyhow::{Context, Result};
use crossterm::terminal::size as terminal_size;
use image::{DynamicImage, GenericImageView};
use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::types::AsciiOptions;

pub struct AsciiOutput {
    pub text: String,
    pub width: u32,
    pub height: u32,
}

pub fn image_to_ascii(img: &DynamicImage, options: &AsciiOptions) -> AsciiOutput {
    let (orig_width, orig_height) = img.dimensions();
    let target_width = options.width.unwrap_or_else(|| {
        if let Ok((cols, _)) = terminal_size() {
            (cols.saturating_sub(4)).max(20) as u32
        } else {
            80
        }
    });

    let aspect = orig_height as f32 / orig_width as f32;
    let target_height =
        ((target_width as f32) * aspect * options.font_aspect_ratio).max(1.0) as u32;

    let resized = img.resize_exact(
        target_width,
        target_height,
        image::imageops::FilterType::Lanczos3,
    );

    let charset_chars: Vec<char> = options.charset.characters().chars().collect();
    let num_chars = charset_chars.len();

    let mut output = String::with_capacity((target_width * target_height * 20) as usize);

    for y in 0..target_height {
        for x in 0..target_width {
            let pixel = resized.get_pixel(x, y);
            let r = pixel[0] as f32;
            let g = pixel[1] as f32;
            let b = pixel[2] as f32;
            let a = pixel[3] as f32 / 255.0;

            let luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) * a;
            let normalized = if options.invert {
                (255.0 - luminance) / 255.0
            } else {
                luminance / 255.0
            };

            let char_index =
                ((normalized * (num_chars - 1) as f32).round() as usize).min(num_chars - 1);
            let ch = charset_chars[char_index];

            if options.colored {
                output.push_str(&format!(
                    "\x1b[38;2;{};{};{}m{}\x1b[0m",
                    pixel[0], pixel[1], pixel[2], ch
                ));
            } else {
                output.push(ch);
            }
        }
        output.push('\n');
    }

    AsciiOutput {
        text: output,
        width: target_width,
        height: target_height,
    }
}

pub fn render_and_export<P: AsRef<Path>>(
    image_path: P,
    options: &AsciiOptions,
) -> Result<AsciiOutput> {
    let img = image::open(image_path.as_ref())
        .with_context(|| format!("Failed to open image at: {}", image_path.as_ref().display()))?;

    let ascii_res = image_to_ascii(&img, options);

    if let Some(export_path) = &options.export_path {
        let mut clean_text = String::new();
        if options.colored {
            let mut in_escape = false;
            for ch in ascii_res.text.chars() {
                if ch == '\x1b' {
                    in_escape = true;
                } else if in_escape {
                    if ch == 'm' {
                        in_escape = false;
                    }
                } else {
                    clean_text.push(ch);
                }
            }
        } else {
            clean_text = ascii_res.text.clone();
        }

        let mut file = File::create(export_path).with_context(|| {
            format!(
                "Failed to create ASCII export file: {}",
                export_path.display()
            )
        })?;
        file.write_all(clean_text.as_bytes())?;
    }

    Ok(ascii_res)
}
