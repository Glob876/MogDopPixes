//! MogDopTeam color palette and strict square geometry for egui.
use crate::settings::AccentColor;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Style, Visuals};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub paper: Color32,
    pub panel: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub line: Color32,
    pub green: Color32,
    pub wash: Color32,
    pub board: Color32,
    pub board_mark: Color32,
    pub on_green: Color32,
    pub checker: Color32,
    pub warn: Color32,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        paper: Color32::from_rgb(0xf7, 0xf6, 0xf2),
        panel: Color32::from_rgb(0xff, 0xfe, 0xfa),
        ink: Color32::from_rgb(0x29, 0x2f, 0x29),
        muted: Color32::from_rgb(0x7c, 0x82, 0x79),
        line: Color32::from_rgb(0xde, 0xdf, 0xd6),
        green: Color32::from_rgb(0x47, 0x68, 0x4e),
        wash: Color32::from_rgb(0xe9, 0xee, 0xe5),
        board: Color32::from_rgb(0xe8, 0xe9, 0xe2),
        board_mark: Color32::from_rgb(0xd3, 0xd6, 0xca),
        on_green: Color32::from_rgb(0xff, 0xfe, 0xfa),
        checker: Color32::from_rgb(0xe4, 0xe6, 0xde),
        warn: Color32::from_rgb(0x9c, 0x4f, 0x3d),
    };

    pub const DARK: Palette = Palette {
        paper: Color32::from_rgb(0x19, 0x21, 0x1d),
        panel: Color32::from_rgb(0x20, 0x29, 0x23),
        ink: Color32::from_rgb(0xdd, 0xe3, 0xd9),
        muted: Color32::from_rgb(0x90, 0x9b, 0x8f),
        line: Color32::from_rgb(0x35, 0x41, 0x37),
        green: Color32::from_rgb(0xa6, 0xc5, 0xa1),
        wash: Color32::from_rgb(0x30, 0x3f, 0x32),
        board: Color32::from_rgb(0x14, 0x1b, 0x17),
        board_mark: Color32::from_rgb(0x35, 0x40, 0x37),
        on_green: Color32::from_rgb(0x19, 0x24, 0x1b),
        checker: Color32::from_rgb(0x2b, 0x36, 0x2e),
        warn: Color32::from_rgb(0xe0, 0x9a, 0x88),
    };

    pub fn for_mode(mode: ThemeMode) -> Palette {
        Self::for_mode_and_accent(mode, AccentColor::Forest)
    }

    pub fn for_mode_and_accent(mode: ThemeMode, accent: AccentColor) -> Palette {
        let mut palette = match mode {
            ThemeMode::Light => Self::LIGHT,
            ThemeMode::Dark => Self::DARK,
        };
        let (accent_color, wash_color, on_accent_color) = accent.colors(mode);
        palette.green = accent_color;
        palette.wash = wash_color;
        palette.on_green = on_accent_color;
        palette
    }
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "liberation_sans".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/LiberationSans-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "liberation_mono".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/LiberationMono-Regular.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "liberation_sans".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "liberation_mono".to_owned());
    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode, accent: AccentColor) {
    let palette = Palette::for_mode_and_accent(mode, accent);
    let mut style = Style::default();
    let mut visuals = match mode {
        ThemeMode::Light => Visuals::light(),
        ThemeMode::Dark => Visuals::dark(),
    };

    visuals.window_corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;
    visuals.window_fill = palette.panel;
    visuals.panel_fill = palette.panel;
    visuals.faint_bg_color = palette.paper;
    visuals.extreme_bg_color = palette.paper;
    visuals.override_text_color = Some(palette.ink);
    visuals.window_stroke = Stroke::new(1.0_f32, palette.line);
    visuals.selection.bg_fill = palette.wash;
    visuals.selection.stroke = Stroke::new(1.0_f32, palette.green);
    visuals.hyperlink_color = palette.green;
    visuals.popup_shadow = egui::Shadow::NONE;
    visuals.window_shadow = egui::Shadow::NONE;

    visuals.widgets.noninteractive.bg_fill = palette.panel;
    visuals.widgets.noninteractive.weak_bg_fill = palette.panel;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.line);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.ink);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, palette.ink);
    visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

    visuals.widgets.hovered.bg_fill = palette.wash;
    visuals.widgets.hovered.weak_bg_fill = palette.wash;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, palette.line);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, palette.ink);
    visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

    visuals.widgets.active.bg_fill = palette.wash;
    visuals.widgets.active.weak_bg_fill = palette.wash;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, palette.green);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, palette.green);
    visuals.widgets.active.corner_radius = CornerRadius::ZERO;

    visuals.widgets.open.bg_fill = palette.wash;
    visuals.widgets.open.weak_bg_fill = palette.wash;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, palette.line);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, palette.ink);
    visuals.widgets.open.corner_radius = CornerRadius::ZERO;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(6.0, 4.0);
    style.spacing.window_margin = egui::Margin::same(12);
    style.spacing.menu_margin = egui::Margin::same(4);

    let egui_theme = match mode {
        ThemeMode::Light => egui::Theme::Light,
        ThemeMode::Dark => egui::Theme::Dark,
    };
    ctx.set_theme(egui_theme);
    ctx.set_style_of(egui_theme, style);
}
