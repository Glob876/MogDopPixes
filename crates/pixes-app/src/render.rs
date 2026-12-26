//! Pixel compositing, color conversions, and blend modes.
use crate::document::{BlendMode, PixelDocument};

pub fn parse_hex(hex: &str) -> [u8; 4] {
    let trimmed = hex.trim().trim_start_matches('#');
    if trimmed.len() >= 6 {
        let r = u8::from_str_radix(&trimmed[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&trimmed[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&trimmed[4..6], 16).unwrap_or(0);
        let a = if trimmed.len() >= 8 {
            u8::from_str_radix(&trimmed[6..8], 16).unwrap_or(255)
        } else {
            255
        };
        [r, g, b, a]
    } else {
        [0, 0, 0, 255]
    }
}

pub fn format_hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

pub fn blend_channel(base: f32, top: f32, mode: BlendMode) -> f32 {
    match mode {
        BlendMode::Normal => top,
        BlendMode::Multiply => base * top,
        BlendMode::Screen => 1.0 - (1.0 - base) * (1.0 - top),
        BlendMode::Overlay => {
            if base < 0.5 {
                2.0 * base * top
            } else {
                1.0 - 2.0 * (1.0 - base) * (1.0 - top)
            }
        }
    }
}

pub fn blend_pixel(pixels: &mut [u8], pixel_index: usize, color: [u8; 4], erase: bool) {
    let offset = pixel_index * 4;
    if offset + 4 > pixels.len() {
        return;
    }
    let alpha = color[3] as f32 / 255.0;
    let old_alpha = pixels[offset + 3] as f32 / 255.0;
    if erase {
        pixels[offset + 3] = (old_alpha * (1.0 - alpha) * 255.0).round() as u8;
        return;
    }
    let new_alpha = alpha + old_alpha * (1.0 - alpha);
    if new_alpha <= 0.0 {
        return;
    }
    for channel in 0..3 {
        let value = (color[channel] as f32 * alpha
            + pixels[offset + channel] as f32 * old_alpha * (1.0 - alpha))
            / new_alpha;
        pixels[offset + channel] = value.round().clamp(0.0, 255.0) as u8;
    }
    pixels[offset + 3] = (new_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// Composite all visible layers of a frame into an RGBA buffer (width * height * 4).
pub fn composite_frame(document: &PixelDocument, frame_index: usize) -> Vec<u8> {
    let pixel_count = (document.width * document.height) as usize;
    let mut output = vec![0u8; pixel_count * 4];
    let Some(frame) = document.frames.get(frame_index) else {
        return output;
    };

    for layer_index in (0..document.layers.len()).rev() {
        let layer = &document.layers[layer_index];
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let Some(cel) = frame.cels.get(layer_index) else {
            continue;
        };
        let layer_alpha = layer.opacity.clamp(0.0, 1.0);
        for pixel_index in 0..pixel_count {
            let offset = pixel_index * 4;
            let src_a = (cel[offset + 3] as f32 / 255.0) * layer_alpha;
            if src_a <= 0.0 {
                continue;
            }
            let dst_a = output[offset + 3] as f32 / 255.0;
            let out_a = src_a + dst_a * (1.0 - src_a);
            if out_a <= 0.0 {
                continue;
            }
            for channel in 0..3 {
                let src_c = cel[offset + channel] as f32 / 255.0;
                let dst_c = output[offset + channel] as f32 / 255.0;
                let blended = if dst_a > 0.0 {
                    blend_channel(dst_c, src_c, layer.blend)
                } else {
                    src_c
                };
                let final_c = (blended * src_a * dst_a
                    + src_c * src_a * (1.0 - dst_a)
                    + dst_c * dst_a * (1.0 - src_a))
                    / out_a;
                output[offset + channel] = (final_c * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            output[offset + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    output
}

pub fn composite_with_overlay(
    document: &PixelDocument,
    frame_index: usize,
    active_layer: usize,
    overlay_cel: &[u8],
) -> Vec<u8> {
    let pixel_count = (document.width * document.height) as usize;
    let mut output = vec![0u8; pixel_count * 4];
    let Some(frame) = document.frames.get(frame_index) else {
        return output;
    };

    for layer_index in (0..document.layers.len()).rev() {
        let layer = &document.layers[layer_index];
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let cel = if layer_index == active_layer {
            overlay_cel
        } else if let Some(existing) = frame.cels.get(layer_index) {
            existing.as_slice()
        } else {
            continue;
        };
        let layer_alpha = layer.opacity.clamp(0.0, 1.0);
        for pixel_index in 0..pixel_count {
            let offset = pixel_index * 4;
            let src_a = (cel[offset + 3] as f32 / 255.0) * layer_alpha;
            if src_a <= 0.0 {
                continue;
            }
            let dst_a = output[offset + 3] as f32 / 255.0;
            let out_a = src_a + dst_a * (1.0 - src_a);
            if out_a <= 0.0 {
                continue;
            }
            for channel in 0..3 {
                let src_c = cel[offset + channel] as f32 / 255.0;
                let dst_c = output[offset + channel] as f32 / 255.0;
                let blended = if dst_a > 0.0 {
                    blend_channel(dst_c, src_c, layer.blend)
                } else {
                    src_c
                };
                let final_c = (blended * src_a * dst_a
                    + src_c * src_a * (1.0 - dst_a)
                    + dst_c * dst_a * (1.0 - src_a))
                    / out_a;
                output[offset + channel] = (final_c * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            output[offset + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    output
}

pub fn rgba_to_color_image(rgba: &[u8], width: u32, height: u32) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba)
}
