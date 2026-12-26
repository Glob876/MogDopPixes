//! File import/export: `.pixes`, PNG/JPEG/WebP, animated GIF, sprite sheet + JSON, JASC PAL / GPL / HEX.
use crate::document::{check_budget, BlendMode, Frame, Layer, PixelDocument, MAX_FILE_BYTES};
use crate::render::{composite_frame, format_hex, parse_hex};
use flate2::read::ZlibDecoder;
use image::{codecs::jpeg::JpegEncoder, codecs::png::PngEncoder, ColorType, ImageEncoder, ImageFormat};
use std::collections::HashMap;
use std::io::Read;

pub fn extract_palette(pixels: &[u8]) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for chunk in pixels.chunks_exact(4) {
        if chunk[3] == 0 {
            continue;
        }
        let hex = format_hex([chunk[0], chunk[1], chunk[2]]);
        *counts.entry(hex).or_insert(0) += 1;
    }
    let mut entries: Vec<(String, usize)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    entries.into_iter().take(256).map(|(c, _)| c).collect()
}

pub fn parse_palette(text: &str) -> Result<Vec<String>, String> {
    let trimmed = text.trim();
    let mut result = Vec::new();
    if trimmed.starts_with("JASC-PAL") {
        for line in trimmed.lines().skip(3) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() == 3 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    parts[0].parse::<u8>(),
                    parts[1].parse::<u8>(),
                    parts[2].parse::<u8>(),
                ) {
                    result.push(format_hex([r, g, b]));
                }
            }
        }
    } else if trimmed.starts_with("GIMP Palette") {
        for line in trimmed.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    parts[0].parse::<u8>(),
                    parts[1].parse::<u8>(),
                    parts[2].parse::<u8>(),
                ) {
                    result.push(format_hex([r, g, b]));
                }
            }
        }
    } else {
        for token in trimmed.split(|c: char| !(c.is_ascii_hexdigit() || c == '#')) {
            if token.starts_with('#') && token.len() == 7 {
                result.push(token.to_lowercase());
            }
        }
    }

    let mut unique = Vec::new();
    for color in result {
        if !unique.contains(&color) {
            unique.push(color);
            if unique.len() >= 256 {
                break;
            }
        }
    }
    if unique.is_empty() {
        return Err("Нет цветов. Поддерживаются JASC PAL, GIMP GPL и HEX.".to_string());
    }
    Ok(unique)
}

pub fn export_jasc_pal(document: &PixelDocument) -> String {
    let mut lines = Vec::with_capacity(document.palette.len() + 3);
    lines.push("JASC-PAL".to_string());
    lines.push("0100".to_string());
    lines.push(document.palette.len().to_string());
    for color in &document.palette {
        let [r, g, b, _] = parse_hex(color);
        lines.push(format!("{r} {g} {b}"));
    }
    lines.join("\r\n") + "\r\n"
}

pub fn export_png(document: &PixelDocument, frame_index: usize, scale: u32) -> Result<Vec<u8>, String> {
    let scaled = render_scaled_frame(document, frame_index, scale)?;
    let width = document.width * scale;
    let height = document.height * scale;
    let mut out = Vec::new();
    let encoder = PngEncoder::new(&mut out);
    encoder
        .write_image(&scaled, width, height, ColorType::Rgba8.into())
        .map_err(|error| error.to_string())?;
    Ok(out)
}

pub fn export_jpeg(document: &PixelDocument, frame_index: usize, scale: u32) -> Result<Vec<u8>, String> {
    let scaled = render_scaled_frame(document, frame_index, scale)?;
    let width = document.width * scale;
    let height = document.height * scale;
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for chunk in scaled.chunks_exact(4) {
        let a = chunk[3] as f32 / 255.0;
        let r = (chunk[0] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        let g = (chunk[1] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        let b = (chunk[2] as f32 * a + 255.0 * (1.0 - a)).round() as u8;
        rgb.extend_from_slice(&[r, g, b]);
    }
    let mut out = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, 95);
    encoder
        .encode(&rgb, width, height, ColorType::Rgb8.into())
        .map_err(|error| error.to_string())?;
    Ok(out)
}

pub fn export_spritesheet(
    document: &PixelDocument,
    scale: u32,
    columns: u32,
) -> Result<(Vec<u8>, String), String> {
    let count = document.frames.len() as u32;
    let cols = columns.max(1).min(count);
    let rows = (count + cols - 1) / cols;
    let fw = document.width * scale;
    let fh = document.height * scale;
    let width = fw * cols;
    let height = fh * rows;
    if width > 16384 || height > 16384 || (width as u64) * (height as u64) > 32 * 1024 * 1024 {
        return Err("Экспорт слишком большой. Уменьшите масштаб или число столбцов.".to_string());
    }
    let mut sheet = vec![0u8; (width * height * 4) as usize];
    let mut frames_meta = Vec::new();
    for (index, frame) in document.frames.iter().enumerate() {
        let col = index as u32 % cols;
        let row = index as u32 / cols;
        let dest_x = col * fw;
        let dest_y = row * fh;
        let rendered = render_scaled_frame(document, index, scale)?;
        for y in 0..fh {
            let src_start = (y * fw * 4) as usize;
            let dst_start = (((dest_y + y) * width + dest_x) * 4) as usize;
            let row_bytes = (fw * 4) as usize;
            sheet[dst_start..dst_start + row_bytes]
                .copy_from_slice(&rendered[src_start..src_start + row_bytes]);
        }
        frames_meta.push(serde_json::json!({
            "x": dest_x,
            "y": dest_y,
            "width": fw,
            "height": fh,
            "duration": frame.duration_ms,
        }));
    }
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(&sheet, width, height, ColorType::Rgba8.into())
        .map_err(|error| error.to_string())?;
    let json = serde_json::to_string_pretty(&serde_json::json!({
        "image": format!("{}-sheet.png", document.name),
        "width": width,
        "height": height,
        "frames": frames_meta,
    }))
    .map_err(|error| error.to_string())?;
    Ok((png, json))
}

pub fn export_gif(document: &PixelDocument, scale: u32) -> Result<Vec<u8>, String> {
    let width = document.width * scale;
    let height = document.height * scale;
    if (width as u64) * (height as u64) > 4 * 1024 * 1024 || width > u16::MAX as u32 || height > u16::MAX as u32 {
        return Err("Для GIF уменьшите масштаб: не более 4 млн пикселей на кадр.".to_string());
    }
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, width as u16, height as u16, &[])
            .map_err(|error| error.to_string())?;
        encoder
            .set_repeat(gif::Repeat::Infinite)
            .map_err(|error| error.to_string())?;
        for (index, frame_meta) in document.frames.iter().enumerate() {
            let mut rgba = render_scaled_frame(document, index, scale)?;
            let mut gif_frame =
                gif::Frame::from_rgba_speed(width as u16, height as u16, &mut rgba, 10);
            gif_frame.delay = ((frame_meta.duration_ms + 5) / 10).max(1) as u16;
            gif_frame.dispose = gif::DisposalMethod::Background;
            encoder
                .write_frame(&gif_frame)
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(out)
}

fn render_scaled_frame(document: &PixelDocument, frame_index: usize, scale: u32) -> Result<Vec<u8>, String> {
    let scale = scale.max(1);
    let base = composite_frame(document, frame_index);
    if scale == 1 {
        return Ok(base);
    }
    let width = document.width * scale;
    let height = document.height * scale;
    if (width as u64) * (height as u64) > 32 * 1024 * 1024 {
        return Err("Экспорт слишком большой. Уменьшите масштаб.".to_string());
    }
    Ok(mogdoppixes_core::resize_nearest(
        &base,
        document.width,
        document.height,
        width,
        height,
    ))
}

pub fn import_bytes(filename: &str, bytes: &[u8]) -> Result<PixelDocument, String> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err("Файл больше 64 МиБ.".to_string());
    }
    let name = filename
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(filename)
        .chars()
        .take(200)
        .collect::<String>();
    let lower = filename.to_lowercase();
    if lower.ends_with(".pixes") {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "Файл .pixes должен быть в кодировке UTF-8.".to_string())?;
        return PixelDocument::from_json(text);
    }
    if lower.ends_with(".ase") || lower.ends_with(".aseprite") {
        return import_aseprite(bytes, &name);
    }
    let img = image::load_from_memory(bytes)
        .map_err(|error| format!("Не удалось открыть изображение: {error}"))?;
    let rgba = img.to_rgba8();
    let width = rgba.width();
    let height = rgba.height();
    check_budget(width, height, 1, 1)?;
    let pixels = rgba.into_raw();
    let palette = extract_palette(&pixels);
    let mut doc = PixelDocument::new(width, height, name, palette)?;
    doc.frames[0].cels[0] = pixels;
    Ok(doc)
}

pub fn guess_format_from_name(name: &str) -> Option<ImageFormat> {
    let lower = name.to_lowercase();
    if lower.ends_with(".png") {
        Some(ImageFormat::Png)
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some(ImageFormat::Jpeg)
    } else if lower.ends_with(".webp") {
        Some(ImageFormat::WebP)
    } else if lower.ends_with(".gif") {
        Some(ImageFormat::Gif)
    } else {
        None
    }
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_i16_le(bytes: &[u8], offset: usize) -> Option<i16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(i16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Basic Aseprite RGBA normal-layer importer.
fn import_aseprite(bytes: &[u8], name: &str) -> Result<PixelDocument, String> {
    if bytes.len() < 128
        || read_u16_le(bytes, 4) != Some(0xa5e0)
        || read_u32_le(bytes, 0) != Some(bytes.len() as u32)
    {
        return Err("Повреждённый Aseprite-файл.".to_string());
    }
    let frame_count = read_u16_le(bytes, 6).unwrap_or(0) as usize;
    let width = read_u16_le(bytes, 8).unwrap_or(0) as u32;
    let height = read_u16_le(bytes, 10).unwrap_or(0) as u32;
    if read_u16_le(bytes, 12) != Some(32) {
        return Err("Импорт Aseprite пока поддерживает только RGBA (32 бита).".to_string());
    }
    check_budget(width, height, 1, frame_count)?;

    let mut layers: Vec<Layer> = Vec::new();
    let mut frames_duration: Vec<u32> = Vec::new();
    struct CelRec {
        frame: usize,
        layer: usize,
        x: i32,
        y: i32,
        opacity: u8,
        w: u32,
        h: u32,
        pixels: Option<Vec<u8>>,
        link: Option<usize>,
    }
    let mut records: Vec<CelRec> = Vec::new();

    let mut offset = 128usize;
    for fi in 0..frame_count {
        if offset + 16 > bytes.len() || read_u16_le(bytes, offset + 4) != Some(0xf1fa) {
            return Err("Повреждённый кадр Aseprite.".to_string());
        }
        let frame_len = read_u32_le(bytes, offset).unwrap_or(0) as usize;
        let end = offset + frame_len;
        if end > bytes.len() || end <= offset + 15 {
            return Err("Неверная длина кадра Aseprite.".to_string());
        }
        let chunks = read_u32_le(bytes, offset + 12)
            .filter(|&c| c != 0)
            .unwrap_or_else(|| read_u16_le(bytes, offset + 6).unwrap_or(0) as u32)
            as usize;
        let duration = read_u16_le(bytes, offset + 8).unwrap_or(100).max(10) as u32;
        frames_duration.push(duration);

        let mut chunk = offset + 16;
        for _ in 0..chunks {
            if chunk + 6 > end {
                return Err("Повреждённый блок Aseprite.".to_string());
            }
            let size = read_u32_le(bytes, chunk).unwrap_or(0) as usize;
            let chunk_type = read_u16_le(bytes, chunk + 4).unwrap_or(0);
            let data = chunk + 6;
            if size < 6 || chunk + size > end {
                return Err("Неверная длина блока Aseprite.".to_string());
            }
            if chunk_type == 0x2004 {
                if size < 24 || read_u16_le(bytes, data + 2) != Some(0) || read_u16_le(bytes, data + 10) != Some(0) {
                    return Err("Aseprite: группы, тайлы и режимы наложения пока не поддерживаются.".to_string());
                }
                let flags = read_u16_le(bytes, data).unwrap_or(0);
                let name_len = read_u16_le(bytes, data + 16).unwrap_or(0) as usize;
                let name_bytes = bytes.get(data + 18..data + 18 + name_len).unwrap_or(&[]);
                let layer_name = String::from_utf8_lossy(name_bytes).chars().take(200).collect();
                layers.push(Layer {
                    name: layer_name,
                    visible: (flags & 1) != 0,
                    locked: (flags & 2) == 0,
                    opacity: bytes.get(data + 12).copied().unwrap_or(255) as f32 / 255.0,
                    blend: BlendMode::Normal,
                });
                check_budget(width, height, layers.len(), frame_count)?;
            } else if chunk_type == 0x2005 {
                if size < 22 {
                    return Err("Повреждённая ячейка Aseprite.".to_string());
                }
                let layer = read_u16_le(bytes, data).unwrap_or(0) as usize;
                let x = read_i16_le(bytes, data + 2).unwrap_or(0) as i32;
                let y = read_i16_le(bytes, data + 4).unwrap_or(0) as i32;
                let opacity = bytes.get(data + 6).copied().unwrap_or(255);
                let kind = read_u16_le(bytes, data + 7).unwrap_or(0);
                if kind == 1 {
                    let link = read_u16_le(bytes, data + 16).unwrap_or(0) as usize;
                    records.push(CelRec {
                        frame: fi,
                        layer,
                        x,
                        y,
                        opacity,
                        w: 0,
                        h: 0,
                        pixels: None,
                        link: Some(link),
                    });
                } else if kind == 0 || kind == 2 {
                    let w = read_u16_le(bytes, data + 16).unwrap_or(0) as u32;
                    let h = read_u16_le(bytes, data + 18).unwrap_or(0) as u32;
                    check_budget(w, h, 1, 1)?;
                    let raw = &bytes[data + 20..chunk + size];
                    let pixels = if kind == 2 {
                        let mut decoder = ZlibDecoder::new(raw);
                        let mut out = Vec::new();
                        decoder
                            .read_to_end(&mut out)
                            .map_err(|_| "Повреждённая сжатая ячейка Aseprite.".to_string())?;
                        out
                    } else {
                        raw.to_vec()
                    };
                    if pixels.len() != (w * h * 4) as usize {
                        return Err("Неверный размер ячейки Aseprite.".to_string());
                    }
                    records.push(CelRec {
                        frame: fi,
                        layer,
                        x,
                        y,
                        opacity,
                        w,
                        h,
                        pixels: Some(pixels),
                        link: None,
                    });
                }
            }
            chunk += size;
        }
        offset = end;
    }

    if layers.is_empty() {
        return Err("В Aseprite-файле нет слоёв.".to_string());
    }
    check_budget(width, height, layers.len(), frame_count)?;

    let cel_size = (width * height * 4) as usize;
    let mut frames: Vec<Frame> = frames_duration
        .into_iter()
        .map(|duration_ms| Frame {
            duration_ms,
            cels: vec![vec![0u8; cel_size]; layers.len()],
        })
        .collect();

    for rec in &records {
        if rec.layer >= layers.len() {
            continue;
        }
        let mut src = rec;
        let mut hops = 0;
        while let Some(link_frame) = src.link {
            hops += 1;
            if hops > frame_count {
                break;
            }
            if let Some(found) = records.iter().find(|r| r.frame == link_frame && r.layer == src.layer) {
                src = found;
            } else {
                break;
            }
        }
        let Some(ref pixels) = src.pixels else {
            continue;
        };
        let dst = &mut frames[rec.frame].cels[rec.layer];
        for y in 0..src.h as i32 {
            for x in 0..src.w as i32 {
                let dx = x + rec.x;
                let dy = y + rec.y;
                if dx < 0 || dy < 0 || dx >= width as i32 || dy >= height as i32 {
                    continue;
                }
                let si = ((y as u32 * src.w + x as u32) * 4) as usize;
                let di = ((dy as u32 * width + dx as u32) * 4) as usize;
                dst[di..di + 3].copy_from_slice(&pixels[si..si + 3]);
                dst[di + 3] = ((pixels[si + 3] as u32 * rec.opacity as u32) / 255) as u8;
            }
        }
    }

    layers.reverse();
    for frame in &mut frames {
        frame.cels.reverse();
    }
    let mut doc = PixelDocument {
        name: name.to_string(),
        width,
        height,
        palette: Vec::new(),
        layers,
        frames,
    };
    let preview = composite_frame(&doc, 0);
    doc.palette = extract_palette(&preview);
    Ok(doc)
}
