use std::io::Read;
use std::process::Command;
use std::sync::LazyLock;

use ab_glyph::{Font, FontArc, PxScale, ScaleFont};
use image::imageops::FilterType;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Rgb, RgbImage};
use imageproc::drawing::{draw_text_mut, text_size};
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{self, Transform};
use tokio::fs::File;

use crate::config::BLOB_CONFIG;
use crate::enums::{BlobFileType, BlobKind};
use crate::models::Blob;

const TEXT_THUMBNAIL_BACKGROUND: Rgb<u8> = Rgb([248, 250, 252]);
const TEXT_THUMBNAIL_FOREGROUND: Rgb<u8> = Rgb([30, 41, 59]);
const TEXT_THUMBNAIL_LETTER_HEIGHT: f32 = 11.0;
const TEXT_THUMBNAIL_LETTER_WIDTH: f32 = 8.5;
const TEXT_THUMBNAIL_MAX_BYTES: u64 = 16 * 1024;
const TEXT_THUMBNAIL_MAX_DIMENSION: u16 = 1024;

static BLOB_FONT_MONO: LazyLock<FontArc> = LazyLock::new(|| {
    let font_mono_file = std::fs::read(&BLOB_CONFIG.font_mono_path).expect("Could not read font mono file");

    FontArc::try_from_vec(font_mono_file).expect("Could not get font mono")
});

pub(crate) async fn get_or_create_blob_thumbnail(blob: &Blob<'_>, width: u16, height: u16) -> anyhow::Result<File> {
    let thumbnail_path = blob.thumbnail_path(width, height);

    if thumbnail_path.exists() {
        return Ok(File::open(&thumbnail_path).await?);
    }

    if !(2..=1024).contains(&width)
        || (width & (width - 1) != 0)
        || !(2..=1024).contains(&height)
        || (height & (height - 1) != 0)
    {
        return Err(anyhow::anyhow!(
            "Invalid thumbnail dimensions: width={width} height={height}"
        ));
    }

    std::fs::create_dir_all(blob.thumbnails_directory())?;

    match blob.file_type.kind() {
        BlobKind::Document => create_blob_document_thumbnail(blob, width, height),
        BlobKind::Image => {
            if blob.file_type.is_scalable_image() {
                create_blob_image_svg_thumbnail(blob, width, height).await
            } else {
                create_blob_image_thumbnail(blob, width, height)
            }
        }
        BlobKind::Text => create_blob_text_thumbnail(blob, width, height),
        BlobKind::Video => create_blob_video_thumbnail(blob, width, height),
        _ => Err(anyhow::anyhow!("This file type does not support thumbnails")),
    }?;

    Ok(File::open(&thumbnail_path).await?)
}

fn create_blob_document_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let blob_path = blob.path();
    let source_path = blob_path.to_string_lossy();

    let pdfinfo_output = Command::new("pdfinfo")
        .arg(source_path.to_string())
        .output()
        .unwrap()
        .stdout;

    let pdfinfo_str = String::from_utf8(pdfinfo_output)?;

    let mut page_size = pdfinfo_str
        .lines()
        .find(|line| line.starts_with("Page size:"))
        .ok_or_else(|| anyhow::anyhow!("Could not get page size"))?
        .trim_start_matches("Page size: ")
        .trim()
        .split(" ");
    let page_width = page_size
        .next()
        .ok_or_else(|| anyhow::anyhow!("Could not get page width"))?
        .parse::<f32>()?;
    let page_height = page_size
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Could not parse page height"))?
        .parse::<f32>()?;
    let max_width = page_width.min(width as f32);
    let max_height = page_height.min(height as f32);
    let page_aspect_ratio = page_width / page_height;
    let cur_aspect_ratio = max_width / max_height;
    let (max_width, max_height) = if cur_aspect_ratio > page_aspect_ratio {
        ((max_height / page_height * page_width) as u16, max_height as u16)
    } else if cur_aspect_ratio < page_aspect_ratio {
        (max_width as u16, (max_width / page_width * page_height) as u16)
    } else {
        (max_width as u16, max_height as u16)
    };

    let thumbnail_path = blob.thumbnail_path(width, height);

    let _ = Command::new("pdftoppm")
        .args([
            "-f",
            "1",
            "-l",
            "1",
            "-scale-to-x",
            &max_width.to_string(),
            "-scale-to-y",
            &max_height.to_string(),
            "-jpeg",
            "-singlefile",
            &source_path,
            thumbnail_path.to_string_lossy().trim_end_matches(".jpg"),
        ])
        .output()?;

    Ok(())
}

fn create_blob_image_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    if blob.file_type == BlobFileType::ImageJxl {
        jxl_image_rs_integration::register_image_decoding_hook();
    }

    let mut image_decoder = ImageReader::open(blob.path())?.with_guessed_format()?.into_decoder()?;

    let (img_width, img_height) = image_decoder.dimensions();

    let max_width = std::cmp::min(width as u32, img_width);
    let max_height = std::cmp::min(height as u32, img_height);
    let orientation = image_decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut dynamic_image = DynamicImage::from_decoder(image_decoder)?;

    dynamic_image.apply_orientation(orientation);

    let image_format = match blob.thumbnail_file_type() {
        BlobFileType::ImageIco => ImageFormat::Ico,
        BlobFileType::ImagePng => ImageFormat::Png,
        BlobFileType::ImageWebp => ImageFormat::WebP,
        _ => ImageFormat::Jpeg,
    };

    let thumbnail_path = blob.thumbnail_path(width, height);

    dynamic_image
        .resize(max_width, max_height, FilterType::CatmullRom)
        .save_with_format(&thumbnail_path, image_format)?;

    Ok(())
}

async fn create_blob_image_svg_thumbnail(blob: &Blob<'_>, width: u16, height: u16) -> anyhow::Result<()> {
    let svg_data = blob.read_file().await?;

    let tree = usvg::Tree::from_data(&svg_data, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut pixmap = Pixmap::new(width as u32, height as u32).expect("Could not create pixmap");

    resvg::render(
        &tree,
        Transform::from_scale(width as f32 / tree.size().width(), height as f32 / tree.size().height()),
        &mut pixmap.as_mut(),
    );

    let thumbnail_path = blob.thumbnail_path(width, height);

    pixmap.save_png(&thumbnail_path)?;

    Ok(())
}

fn create_blob_text_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let text = read_text_preview(&blob.path())?;
    let thumbnail = render_text_thumbnail(&text, width, height);
    let thumbnail_path = blob.thumbnail_path(width, height);

    DynamicImage::ImageRgb8(thumbnail).save_with_format(&thumbnail_path, ImageFormat::Jpeg)?;

    Ok(())
}

fn read_text_preview(path: &std::path::Path) -> anyhow::Result<String> {
    let mut content = Vec::new();
    let mut file = std::fs::File::open(path)?.take(TEXT_THUMBNAIL_MAX_BYTES);

    file.read_to_end(&mut content)?;

    Ok(String::from_utf8_lossy(&content).into_owned())
}

fn sanitize_text_thumbnail_line(line: &str) -> String {
    let mut sanitized = String::with_capacity(line.len());

    for character in line.chars() {
        match character {
            '\t' => sanitized.push_str("    "),
            character if character.is_control() => {}
            character => sanitized.push(character),
        }
    }

    sanitized.trim_end().to_owned()
}

fn truncate_text_thumbnail_line(line: &str, scale: PxScale, max_width: u32) -> String {
    let scaled_font = BLOB_FONT_MONO.as_scaled(scale);
    let mut line_width = 0.0;
    let mut end = 0;

    for (index, character) in line.char_indices() {
        let advance = scaled_font.h_advance(scaled_font.glyph_id(character));

        if line_width + advance > max_width as f32 {
            break;
        }

        line_width += advance;
        end = index + character.len_utf8();
    }

    line[..end].to_owned()
}

fn text_thumbnail_lines(text: &str, scale: PxScale, max_width: u32, max_lines: usize) -> Vec<String> {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .take(max_lines)
        .map(sanitize_text_thumbnail_line)
        .map(|line| truncate_text_thumbnail_line(&line, scale, max_width))
        .collect()
}

fn text_thumbnail_dimensions(width: u16, height: u16) -> (u16, u16) {
    let max_width = width.min(TEXT_THUMBNAIL_MAX_DIMENSION) as f32;
    let max_height = height.min(TEXT_THUMBNAIL_MAX_DIMENSION) as f32;
    let scale = (max_width / TEXT_THUMBNAIL_LETTER_WIDTH).min(max_height / TEXT_THUMBNAIL_LETTER_HEIGHT);
    let width = (TEXT_THUMBNAIL_LETTER_WIDTH * scale).round().max(1.0) as u16;
    let height = (TEXT_THUMBNAIL_LETTER_HEIGHT * scale).round().max(1.0) as u16;

    (width, height)
}

fn render_text_thumbnail(text: &str, width: u16, height: u16) -> RgbImage {
    let (width, height) = text_thumbnail_dimensions(width, height);
    let width = width as u32;
    let height = height as u32;
    let mut canvas = RgbImage::from_pixel(width, height, TEXT_THUMBNAIL_BACKGROUND);
    let padding = (width.min(height) / 16).max(1);
    let max_width = width.saturating_sub(padding * 2);
    let max_height = height.saturating_sub(padding * 2);
    let font_size = (height as f32 / 18.0).max(8.0);
    let scale = PxScale::from(font_size);
    let blob_font_mono = BLOB_FONT_MONO.clone();
    let line_height = text_size(scale, &blob_font_mono, "Mg").1.max(1);
    let max_lines = (max_height / line_height).max(1) as usize;
    let lines = text_thumbnail_lines(text, scale, max_width, max_lines);

    for (index, line) in lines.iter().enumerate() {
        let x = padding as i32;
        let y = padding as i32 + index as i32 * line_height as i32;

        draw_text_mut(
            &mut canvas,
            TEXT_THUMBNAIL_FOREGROUND,
            x,
            y,
            scale,
            &blob_font_mono,
            line,
        );
    }

    canvas
}

fn create_blob_video_thumbnail(blob: &Blob, width: u16, height: u16) -> anyhow::Result<()> {
    let blob_path = blob.path();
    let source_path = blob_path.to_string_lossy();

    let duration_out = Command::new("ffprobe")
        .args([
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            &source_path,
        ])
        .output()?
        .stdout;
    let duration_str = String::from_utf8(duration_out)?;
    let duration = duration_str.trim().parse::<f32>()?;
    let specified_time = (duration / 2.0).to_string();
    let thumbnail_path = blob.thumbnail_path(width, height);

    let _ = Command::new("ffmpeg")
        .args([
            "-i",
            &source_path,
            "-vf",
            format!(
                "scale='min({},iw):min({},ih):force_original_aspect_ratio=decrease'",
                width, height
            )
            .as_str(),
            "-vframes",
            "1",
            "-update",
            "true",
            "-ss",
            &specified_time,
            &thumbnail_path.to_string_lossy(),
        ])
        .output()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::test_utils::{fake_uuid, insert_test_blob};

    use super::*;

    #[test]
    fn render_text_thumbnail_returns_letter_sized_image_within_requested_dimensions() {
        let image = render_text_thumbnail("hello\nworld", 64, 64);

        assert_eq!(image.dimensions(), (49, 64));
    }

    #[test]
    fn text_thumbnail_dimensions_fit_letter_aspect_ratio_up_to_1024px() {
        assert_eq!(text_thumbnail_dimensions(64, 64), (49, 64));
        assert_eq!(text_thumbnail_dimensions(1024, 1024), (791, 1024));
        assert_eq!(text_thumbnail_dimensions(2048, 2048), (791, 1024));
    }

    #[test]
    fn render_text_thumbnail_draws_text_pixels() {
        let image = render_text_thumbnail("hello world", 128, 64);

        assert!(image.pixels().any(|pixel| *pixel != TEXT_THUMBNAIL_BACKGROUND));
    }

    #[test]
    fn render_text_thumbnail_handles_tiny_dimensions() {
        let image = render_text_thumbnail("hello", 2, 2);

        assert_eq!(image.dimensions(), (2, 2));
    }

    #[test]
    fn text_thumbnail_lines_sanitize_control_characters_and_truncate_lines() {
        let scale = PxScale::from(16.0);
        let lines = text_thumbnail_lines("a\tb\0c\r\nd\n", scale, 200, 1);

        assert_eq!(lines, vec!["a    bc".to_owned()]);
    }

    #[test]
    fn read_text_preview_reads_bounded_lossy_utf8() {
        let path = std::env::temp_dir().join(format!("bofe-text-thumbnail-{}.txt", fake_uuid()));
        let mut content = b"ok\xFF".to_vec();
        content.resize(TEXT_THUMBNAIL_MAX_BYTES as usize + 1024, b'a');
        std::fs::write(&path, content).unwrap();

        let preview = read_text_preview(&path).unwrap();

        assert!(preview.starts_with("ok\u{FFFD}"));
        assert_eq!(preview.chars().count(), TEXT_THUMBNAIL_MAX_BYTES as usize);
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn get_or_create_blob_thumbnail_for_text_blob_returns_jpeg() {
        let blob = insert_test_blob().await;
        let thumbnail_path = blob.thumbnail_path(64, 64);

        get_or_create_blob_thumbnail(&blob, 64, 64).await.unwrap();

        let thumbnail = image::open(&thumbnail_path).unwrap();

        assert_eq!((thumbnail.width(), thumbnail.height()), (49, 64));
    }
}
