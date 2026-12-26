//! Built-in palettes and the original «Лесной домик» 64x64 demo artwork.
use crate::document::{BlendMode, Frame, Layer, PixelDocument};
use crate::render::parse_hex;

pub const FOREST_PALETTE: &[&str] = &[
    "#202c30", "#394b43", "#47684e", "#6e865b", "#a6b879", "#d3d9a0", "#f5e9c7", "#edc477",
    "#c48c50", "#986044", "#754c3e", "#cb7654", "#e49c71", "#98bac2", "#6f939d", "#466b7a",
    "#314c62", "#d6e2de", "#f7f6f2", "#b9bbb0", "#858a80", "#5f6b61", "#958273", "#bc9f87",
];

pub const PICO_PALETTE: &[&str] = &[
    "#000000", "#1d2b53", "#7e2553", "#008751", "#ab5236", "#5f574f", "#c2c3c7", "#fff1e8",
    "#ff004d", "#ffa300", "#ffec27", "#00e436", "#29adff", "#83769c", "#ff77a8", "#ffccaa",
];

pub const MONO_PALETTE: &[&str] = &[
    "#141b17", "#202923", "#2b362e", "#354137", "#5f6b61", "#7c8279", "#909b8f", "#b9bbb0",
    "#d3d6ca", "#dedfd6", "#e8e9e2", "#f7f6f2", "#fffefa",
];

pub const BUILTIN_PALETTES: &[(&str, &[&str])] = &[
    ("Лесная тропа", FOREST_PALETTE),
    ("PICO-8", PICO_PALETTE),
    ("Монохром", MONO_PALETTE),
];

fn fill_rect(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32, hex: &str) {
    let color = parse_hex(hex);
    for py in y..(y + h) {
        for px in x..(x + w) {
            if px >= 0 && px < 64 && py >= 0 && py < 64 {
                let offset = ((py * 64 + px) * 4) as usize;
                buf[offset..offset + 4].copy_from_slice(&color);
            }
        }
    }
}

fn fill_polygon(buf: &mut [u8], points: &[(f32, f32)], hex: &str) {
    let color = parse_hex(hex);
    for y in 0..64 {
        for x in 0..64 {
            let mut inside = false;
            let mut prev = points.len() - 1;
            let xf = x as f32;
            let yf = y as f32;
            for curr in 0..points.len() {
                let a = points[curr];
                let b = points[prev];
                if (a.1 > yf) != (b.1 > yf) && xf < (b.0 - a.0) * (yf - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
                prev = curr;
            }
            if inside {
                let offset = ((y * 64 + x) * 4) as usize;
                buf[offset..offset + 4].copy_from_slice(&color);
            }
        }
    }
}

fn draw_pine(buf: &mut [u8], x: i32, y: i32, height: i32, hex: &str) {
    fill_rect(buf, x, y - 2, 2, 7, "#394b43");
    let h = height as f32;
    let xf = x as f32;
    let yf = y as f32;
    fill_polygon(
        buf,
        &[
            (xf + 1.0, yf - h),
            (xf - h / 3.0, yf - 3.0),
            (xf + h / 3.0 + 2.0, yf - 3.0),
        ],
        hex,
    );
    fill_polygon(
        buf,
        &[
            (xf + 1.0, yf - h - 4.0),
            (xf - h / 4.0, yf - 9.0),
            (xf + h / 4.0 + 2.0, yf - 9.0),
        ],
        hex,
    );
}

fn render_layer(frame: i32, variant: &str) -> Vec<u8> {
    let mut buf = vec![0u8; 64 * 64 * 4];
    match variant {
        "sky" => {
            fill_rect(&mut buf, 0, 0, 64, 64, "#d6e2de");
            fill_rect(&mut buf, 0, 22, 64, 19, "#c4d3c8");
            fill_rect(&mut buf, 41, 7, 9, 9, "#edc477");
            fill_rect(&mut buf, 39, 9, 13, 5, "#edc477");
            fill_rect(&mut buf, 7, 9, 14, 2, "#f5eee0");
            fill_rect(&mut buf, 10, 7, 7, 2, "#f5eee0");
            fill_rect(&mut buf, 26, 17, 11, 1, "#f5eee0");
            fill_polygon(
                &mut buf,
                &[
                    (0.0, 32.0),
                    (9.0, 18.0),
                    (18.0, 31.0),
                    (30.0, 13.0),
                    (47.0, 36.0),
                    (56.0, 22.0),
                    (64.0, 32.0),
                    (64.0, 45.0),
                    (0.0, 45.0),
                ],
                "#98bac2",
            );
            fill_polygon(
                &mut buf,
                &[
                    (21.0, 24.0),
                    (30.0, 13.0),
                    (37.0, 23.0),
                    (31.0, 20.0),
                    (28.0, 22.0),
                    (27.0, 20.0),
                ],
                "#e4e8d9",
            );
            fill_polygon(
                &mut buf,
                &[
                    (0.0, 38.0),
                    (13.0, 27.0),
                    (23.0, 37.0),
                    (43.0, 24.0),
                    (64.0, 38.0),
                    (64.0, 47.0),
                    (0.0, 47.0),
                ],
                "#6f939d",
            );
        }
        "ground" => {
            fill_rect(&mut buf, 0, 40, 64, 24, "#47684e");
            fill_polygon(
                &mut buf,
                &[
                    (0.0, 41.0),
                    (10.0, 35.0),
                    (20.0, 38.0),
                    (37.0, 36.0),
                    (48.0, 39.0),
                    (64.0, 36.0),
                    (64.0, 51.0),
                    (0.0, 53.0),
                ],
                "#6e865b",
            );
            fill_polygon(
                &mut buf,
                &[
                    (0.0, 56.0),
                    (13.0, 49.0),
                    (29.0, 47.0),
                    (43.0, 49.0),
                    (64.0, 45.0),
                    (64.0, 64.0),
                    (0.0, 64.0),
                ],
                "#394b43",
            );
            fill_polygon(
                &mut buf,
                &[
                    (26.0, 48.0),
                    (34.0, 47.0),
                    (41.0, 52.0),
                    (39.0, 56.0),
                    (54.0, 61.0),
                    (58.0, 64.0),
                    (43.0, 64.0),
                    (31.0, 58.0),
                    (33.0, 53.0),
                ],
                "#98bac2",
            );
            fill_rect(&mut buf, 34 + (frame % 3), 53, 5, 1, "#d6e2de");
            fill_rect(&mut buf, 40 - (frame % 3), 60, 8, 1, "#6f939d");
            fill_rect(&mut buf, 35, 56, 3, 1, "#6f939d");
            draw_pine(&mut buf, 4, 45, 18, "#47684e");
            draw_pine(&mut buf, 13, 42, 15, "#47684e");
            draw_pine(&mut buf, 56, 46, 24, "#394b43");
            draw_pine(&mut buf, 62, 43, 15, "#47684e");
            draw_pine(&mut buf, 49, 45, 16, "#47684e");
            draw_pine(&mut buf, 3, 62, 22, "#202c30");
            draw_pine(&mut buf, 61, 61, 21, "#202c30");
            for (gx, gy) in [(11, 49), (17, 54), (45, 49), (53, 56), (23, 59), (16, 61)] {
                fill_rect(&mut buf, gx, gy, 2, 1, "#a6b879");
                fill_rect(&mut buf, gx + 1, gy - 1, 1, 1, "#6e865b");
            }
            fill_rect(&mut buf, 21, 49, 4, 2, "#858a80");
            fill_rect(&mut buf, 44, 55, 4, 2, "#858a80");
            fill_rect(&mut buf, 22, 49, 2, 1, "#b9bbb0");
        }
        "house" => {
            fill_rect(&mut buf, 21, 35, 22, 13, "#986044");
            fill_rect(&mut buf, 23, 35, 19, 11, "#c48c50");
            fill_rect(&mut buf, 23, 38, 19, 1, "#986044");
            fill_rect(&mut buf, 23, 42, 19, 1, "#986044");
            fill_rect(&mut buf, 23, 46, 19, 1, "#754c3e");
            fill_rect(&mut buf, 37, 24, 4, 8, "#754c3e");
            fill_rect(&mut buf, 36, 23, 6, 2, "#986044");
            fill_polygon(
                &mut buf,
                &[(18.0, 36.0), (30.0, 24.0), (34.0, 24.0), (47.0, 36.0)],
                "#754c3e",
            );
            fill_polygon(
                &mut buf,
                &[(20.0, 34.0), (30.0, 24.0), (34.0, 24.0), (44.0, 34.0)],
                "#cb7654",
            );
            fill_rect(&mut buf, 22, 33, 21, 1, "#e49c71");
            fill_rect(&mut buf, 25, 30, 15, 1, "#e49c71");
            fill_rect(&mut buf, 28, 27, 9, 1, "#e49c71");
            fill_rect(&mut buf, 32, 38, 6, 10, "#754c3e");
            fill_rect(&mut buf, 33, 39, 4, 9, "#394b43");
            fill_rect(&mut buf, 36, 43, 1, 1, "#edc477");
            fill_rect(&mut buf, 25, 38, 5, 5, "#754c3e");
            fill_rect(&mut buf, 26, 39, 3, 3, "#edc477");
            fill_rect(&mut buf, 27, 39, 1, 3, "#c48c50");
            fill_rect(&mut buf, 25, 43, 5, 1, "#f5e9c7");
            fill_rect(&mut buf, 31, 48, 9, 2, "#b9bbb0");
            fill_rect(&mut buf, 32, 50, 9, 1, "#858a80");
            let shift = frame % 3;
            fill_rect(&mut buf, 38 + shift, 18 - shift, 3, 2, "#f5eee0");
            fill_rect(&mut buf, 40 + shift, 14 - shift, 4, 2, "#f5eee0");
        }
        _ => {}
    }
    buf
}

pub fn sample_document() -> PixelDocument {
    let layers = vec![
        Layer {
            name: "Домик".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            blend: BlendMode::Normal,
        },
        Layer {
            name: "Лес и земля".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            blend: BlendMode::Normal,
        },
        Layer {
            name: "Небо и горы".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            blend: BlendMode::Normal,
        },
    ];
    let frames = (0..6)
        .map(|index| Frame {
            duration_ms: 167,
            cels: vec![
                render_layer(index, "house"),
                render_layer(index, "ground"),
                render_layer(index, "sky"),
            ],
        })
        .collect();
    PixelDocument {
        name: "Лесной домик".to_string(),
        width: 64,
        height: 64,
        palette: FOREST_PALETTE.iter().map(|s| s.to_string()).collect(),
        layers,
        frames,
    }
}
