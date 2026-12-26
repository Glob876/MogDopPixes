//! Raster drawing operations reusing `mogdoppixes-core` algorithms.
use crate::render::blend_pixel;
use mogdoppixes_core::{flood_mask, line_points};

#[derive(Clone, Debug)]
pub struct BrushOptions {
    pub size: u32,
    pub color: [u8; 4],
    pub secondary: [u8; 4],
    pub opacity: f32,
    pub erase: bool,
    pub dither: bool,
    pub round: bool,
    pub filled: bool,
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub wrap: bool,
}

pub struct Raster<'a> {
    pub pixels: &'a mut [u8],
    pub width: u32,
    pub height: u32,
    pub options: &'a BrushOptions,
    pub selection: Option<&'a [u8]>,
    pub covered: Vec<bool>,
}

impl<'a> Raster<'a> {
    pub fn new(
        pixels: &'a mut [u8],
        width: u32,
        height: u32,
        options: &'a BrushOptions,
        selection: Option<&'a [u8]>,
    ) -> Self {
        let count = (width * height) as usize;
        Self {
            pixels,
            width,
            height,
            options,
            selection,
            covered: vec![false; count],
        }
    }

    pub fn dot(&mut self, x: i32, y: i32, color: [u8; 4]) {
        let width_i = self.width as i32;
        let height_i = self.height as i32;
        let mut variants = Vec::with_capacity(4);
        variants.push((x, y));
        if self.options.mirror_x {
            variants.push((width_i - 1 - x, y));
        }
        if self.options.mirror_y {
            variants.push((x, height_i - 1 - y));
        }
        if self.options.mirror_x && self.options.mirror_y {
            variants.push((width_i - 1 - x, height_i - 1 - y));
        }

        for (mut px, mut py) in variants {
            if self.options.wrap {
                px = px.rem_euclid(width_i);
                py = py.rem_euclid(height_i);
            }
            if px < 0 || py < 0 || px >= width_i || py >= height_i {
                continue;
            }
            let index = (py as u32 * self.width + px as u32) as usize;
            if self.covered[index] {
                continue;
            }
            if let Some(mask) = self.selection {
                if mask.get(index).copied().unwrap_or(0) == 0 {
                    continue;
                }
            }
            self.covered[index] = true;
            let selected = if self.options.dither && ((px + py) & 1) != 0 {
                self.options.secondary
            } else {
                color
            };
            let adjusted = [
                selected[0],
                selected[1],
                selected[2],
                (selected[3] as f32 * self.options.opacity.clamp(0.0, 1.0)).round() as u8,
            ];
            blend_pixel(self.pixels, index, adjusted, self.options.erase);
        }
    }

    pub fn dab(&mut self, cx: i32, cy: i32) {
        let size = self.options.size.max(1) as i32;
        let minimum = -(size / 2);
        let maximum = minimum + size;
        let radius_sq = (size as f32 / 2.0).powi(2);
        for dy in minimum..maximum {
            for dx in minimum..maximum {
                if self.options.round && size > 2 {
                    let dist_sq = (dx as f32 + 0.5).powi(2) + (dy as f32 + 0.5).powi(2);
                    if dist_sq > radius_sq {
                        continue;
                    }
                }
                self.dot(cx + dx, cy + dy, self.options.color);
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let points = line_points(x0, y0, x1, y1);
        for pair in points.chunks_exact(2) {
            self.dab(pair[0], pair[1]);
        }
    }

    pub fn rectangle(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let left = x0.min(x1);
        let right = x0.max(x1);
        let top = y0.min(y1);
        let bottom = y0.max(y1);
        if self.options.filled {
            for y in top.max(0)..=bottom.min(self.height as i32 - 1) {
                for x in left.max(0)..=right.min(self.width as i32 - 1) {
                    self.dot(x, y, self.options.color);
                }
            }
        } else {
            self.line(left, top, right, top);
            self.line(right, top, right, bottom);
            self.line(right, bottom, left, bottom);
            self.line(left, bottom, left, top);
        }
    }

    pub fn ellipse(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let left = x0.min(x1);
        let right = x0.max(x1);
        let top = y0.min(y1);
        let bottom = y0.max(y1);
        let rx = (right - left + 1) as f32 / 2.0;
        let ry = (bottom - top + 1) as f32 / 2.0;
        let cx = left as f32 + rx - 0.5;
        let cy = top as f32 + ry - 0.5;
        let inner_rx = (rx - self.options.size.max(1) as f32).max(0.1);
        let inner_ry = (ry - self.options.size.max(1) as f32).max(0.1);
        for y in top.max(0)..=bottom.min(self.height as i32 - 1) {
            for x in left.max(0)..=right.min(self.width as i32 - 1) {
                let norm = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                let inner = ((x as f32 - cx) / inner_rx).powi(2)
                    + ((y as f32 - cy) / inner_ry).powi(2);
                if norm <= 1.0 && (self.options.filled || inner >= 1.0) {
                    self.dot(x, y, self.options.color);
                }
            }
        }
    }

    pub fn gradient(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0) as f32;
        let dy = (y1 - y0) as f32;
        let denominator = (dx * dx + dy * dy).max(1.0);
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let mut amount =
                    (((x - x0) as f32 * dx + (y - y0) as f32 * dy) / denominator).clamp(0.0, 1.0);
                if self.options.dither {
                    let threshold = ((x.rem_euclid(2)) + 2 * (y.rem_euclid(2))) as f32 + 0.5;
                    amount = if amount > threshold / 4.0 { 1.0 } else { 0.0 };
                }
                let mut color = [0u8; 4];
                for channel in 0..4 {
                    let start = self.options.color[channel] as f32;
                    let end = self.options.secondary[channel] as f32;
                    color[channel] = (start + (end - start) * amount).round().clamp(0.0, 255.0) as u8;
                }
                self.dot(x, y, color);
            }
        }
    }

    pub fn fill(&mut self, x: i32, y: i32, tolerance: u8) {
        let mask = flood_mask(self.pixels, self.width, self.height, x, y, tolerance);
        let width = self.width;
        for (index, &hit) in mask.iter().enumerate() {
            if hit != 0 {
                let px = (index as u32 % width) as i32;
                let py = (index as u32 / width) as i32;
                self.dot(px, py, self.options.color);
            }
        }
    }
}

pub fn rectangle_mask(width: u32, height: u32, x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<u8> {
    let mut mask = vec![0u8; (width * height) as usize];
    let left = x0.min(x1).max(0);
    let right = x0.max(x1).min(width as i32 - 1);
    let top = y0.min(y1).max(0);
    let bottom = y0.max(y1).min(height as i32 - 1);
    for y in top..=bottom {
        for x in left..=right {
            mask[(y as u32 * width + x as u32) as usize] = 1;
        }
    }
    mask
}

pub fn translate_cel(
    pixels: &[u8],
    width: u32,
    height: u32,
    dx: i32,
    dy: i32,
    selection: Option<&[u8]>,
) -> (Vec<u8>, Option<Vec<u8>>) {
    let count = (width * height) as usize;
    let mut output = if selection.is_some() {
        pixels.to_vec()
    } else {
        vec![0u8; pixels.len()]
    };
    let mut new_mask = selection.map(|_| vec![0u8; count]);
    if let Some(mask) = selection {
        for index in 0..count {
            if mask[index] != 0 {
                let offset = index * 4;
                output[offset..offset + 4].fill(0);
            }
        }
    }
    let width_i = width as i32;
    let height_i = height as i32;
    for y in 0..height_i {
        for x in 0..width_i {
            let source = (y as u32 * width + x as u32) as usize;
            if let Some(mask) = selection {
                if mask[source] == 0 {
                    continue;
                }
            }
            let nx = x + dx;
            let ny = y + dy;
            if nx < 0 || ny < 0 || nx >= width_i || ny >= height_i {
                continue;
            }
            let target = (ny as u32 * width + nx as u32) as usize;
            let src_offset = source * 4;
            let color = [
                pixels[src_offset],
                pixels[src_offset + 1],
                pixels[src_offset + 2],
                pixels[src_offset + 3],
            ];
            blend_pixel(&mut output, target, color, false);
            if let Some(ref mut mask_out) = new_mask {
                mask_out[target] = 1;
            }
        }
    }
    (output, new_mask)
}

pub fn apply_color_adjust(pixels: &mut [u8], brightness: i32, contrast: i32) {
    let factor = (259.0 * (contrast as f32 + 255.0)) / (255.0 * (259.0 - contrast as f32));
    for chunk in pixels.chunks_exact_mut(4) {
        if chunk[3] == 0 {
            continue;
        }
        for channel in 0..3 {
            let value = chunk[channel] as f32 + brightness as f32;
            let adjusted = factor * (value - 128.0) + 128.0;
            chunk[channel] = adjusted.round().clamp(0.0, 255.0) as u8;
        }
    }
}
