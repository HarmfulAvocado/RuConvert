//! Raster to SVG vectorization.

use anyhow::{Context, Result};
use image::GenericImageView;
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn png_to_svg<P: AsRef<Path>, Q: AsRef<Path>>(input: P, output: Q) -> Result<()> {
    let img = image::open(input.as_ref()).with_context(|| {
        format!(
            "Failed to open image for SVG vectorization: {}",
            input.as_ref().display()
        )
    })?;
    let (width, height) = img.dimensions();

    let step = if width * height > 500_000 { 2 } else { 1 };

    let mut svg_content = String::new();
    svg_content.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">\n",
        width, height, width, height
    ));

    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            let pixel = img.get_pixel(x, y);
            let alpha = pixel[3];
            if alpha > 16 {
                let r = pixel[0];
                let g = pixel[1];
                let b = pixel[2];

                let mut run_len = step;
                while x + run_len < width {
                    let next_pixel = img.get_pixel(x + run_len, y);
                    if next_pixel[3] > 16
                        && (next_pixel[0] as i16 - r as i16).abs() < 8
                        && (next_pixel[1] as i16 - g as i16).abs() < 8
                        && (next_pixel[2] as i16 - b as i16).abs() < 8
                    {
                        run_len += step;
                    } else {
                        break;
                    }
                }

                let opacity = alpha as f32 / 255.0;
                if (opacity - 1.0).abs() < 0.01 {
                    svg_content.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"rgb({},{},{})\"/>\n",
                        x, y, run_len, step, r, g, b
                    ));
                } else {
                    svg_content.push_str(&format!(
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"rgb({},{},{})\" fill-opacity=\"{:.2}\"/>\n",
                        x, y, run_len, step, r, g, b, opacity
                    ));
                }
                x += run_len;
            } else {
                x += step;
            }
        }
        y += step;
    }

    svg_content.push_str("</svg>\n");

    let mut out_file = File::create(output.as_ref())
        .with_context(|| format!("Failed to create output SVG: {}", output.as_ref().display()))?;
    out_file.write_all(svg_content.as_bytes())?;

    Ok(())
}
