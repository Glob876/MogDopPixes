//! Crisp pixel icons drawn directly on `egui::Painter` without external assets.
use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Pencil,
    Eraser,
    Fill,
    Eyedropper,
    Line,
    Square,
    Circle,
    Gradient,
    Select,
    Wand,
    Dither,
    Text,
    Move,
    Hand,
    Mirror,
    Tile,
    Grid,
    Onion,
    Undo,
    Redo,
    Save,
    Export,
    Plus,
    Trash,
    Duplicate,
    Up,
    Down,
    Play,
    Pause,
    First,
    Last,
    Eye,
    EyeOff,
    Lock,
    Unlock,
    Moon,
    Sun,
    Help,
    Fit,
    Minus,
    Swap,
    Palette,
    Layers,
    Frame,
    Image,
    Close,
    Settings,
    Home,
    Warning,
}

fn px(painter: &Painter, rect: Rect, x: f32, y: f32, w: f32, h: f32, color: Color32) {
    let unit_x = rect.width() / 16.0;
    let unit_y = rect.height() / 16.0;
    let r = Rect::from_min_size(
        Pos2::new(rect.left() + x * unit_x, rect.top() + y * unit_y),
        Vec2::new(w * unit_x, h * unit_y),
    );
    painter.rect_filled(r, 0.0, color);
}

fn px_outline(painter: &Painter, rect: Rect, x: f32, y: f32, w: f32, h: f32, color: Color32) {
    let unit_x = rect.width() / 16.0;
    let unit_y = rect.height() / 16.0;
    let r = Rect::from_min_size(
        Pos2::new(rect.left() + x * unit_x, rect.top() + y * unit_y),
        Vec2::new(w * unit_x, h * unit_y),
    );
    painter.rect_stroke(r, 0.0, Stroke::new(unit_x.max(1.0), color), egui::StrokeKind::Inside);
}

pub fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), Vec2::splat(size));
    match icon {
        Icon::Pencil => {
            px(painter, square, 10.0, 2.0, 3.0, 2.0, color);
            px(painter, square, 9.0, 4.0, 3.0, 2.0, color);
            px(painter, square, 7.0, 6.0, 3.0, 2.0, color);
            px(painter, square, 5.0, 8.0, 3.0, 2.0, color);
            px(painter, square, 3.0, 10.0, 3.0, 2.0, color);
            px(painter, square, 2.0, 12.0, 2.0, 2.0, color);
            px(painter, square, 11.0, 3.0, 2.0, 2.0, color);
        }
        Icon::Eraser => {
            px(painter, square, 6.0, 3.0, 6.0, 4.0, color);
            px(painter, square, 4.0, 7.0, 8.0, 4.0, color);
            px_outline(painter, square, 3.0, 9.0, 10.0, 4.0, color);
            px(painter, square, 2.0, 13.0, 12.0, 1.0, color);
        }
        Icon::Fill => {
            px(painter, square, 4.0, 5.0, 6.0, 6.0, color);
            px(painter, square, 5.0, 3.0, 4.0, 2.0, color);
            px(painter, square, 11.0, 8.0, 2.0, 4.0, color);
            px(painter, square, 3.0, 11.0, 8.0, 2.0, color);
        }
        Icon::Eyedropper => {
            px(painter, square, 10.0, 2.0, 3.0, 3.0, color);
            px(painter, square, 8.0, 4.0, 3.0, 3.0, color);
            px(painter, square, 5.0, 7.0, 4.0, 3.0, color);
            px(painter, square, 3.0, 10.0, 3.0, 2.0, color);
            px(painter, square, 2.0, 12.0, 2.0, 2.0, color);
        }
        Icon::Line => {
            for i in 0..10 {
                let p = 3.0 + i as f32;
                px(painter, square, p, 13.0 - p + 2.0, 1.6, 1.6, color);
            }
        }
        Icon::Square => {
            px_outline(painter, square, 2.5, 2.5, 11.0, 11.0, color);
        }
        Icon::Circle => {
            px(painter, square, 5.0, 2.0, 6.0, 1.5, color);
            px(painter, square, 5.0, 12.5, 6.0, 1.5, color);
            px(painter, square, 2.0, 5.0, 1.5, 6.0, color);
            px(painter, square, 12.5, 5.0, 1.5, 6.0, color);
            px(painter, square, 3.5, 3.5, 1.5, 1.5, color);
            px(painter, square, 11.0, 3.5, 1.5, 1.5, color);
            px(painter, square, 3.5, 11.0, 1.5, 1.5, color);
            px(painter, square, 11.0, 11.0, 1.5, 1.5, color);
        }
        Icon::Gradient => {
            px(painter, square, 2.0, 3.0, 3.0, 10.0, color);
            for y in (3..13).step_by(2) {
                px(painter, square, 6.0, y as f32, 2.0, 1.0, color);
                px(painter, square, 9.0, (y + 1) as f32, 1.0, 1.0, color);
            }
            px_outline(painter, square, 2.0, 3.0, 12.0, 10.0, color);
        }
        Icon::Select => {
            for i in (2..14).step_by(3) {
                px(painter, square, i as f32, 2.0, 1.8, 1.2, color);
                px(painter, square, i as f32, 12.8, 1.8, 1.2, color);
                px(painter, square, 2.0, i as f32, 1.2, 1.8, color);
                px(painter, square, 12.8, i as f32, 1.2, 1.8, color);
            }
        }
        Icon::Wand => {
            for i in 0..8 {
                px(painter, square, 2.0 + i as f32, 12.0 - i as f32, 1.8, 1.8, color);
            }
            px(painter, square, 10.0, 2.0, 1.5, 4.0, color);
            px(painter, square, 8.75, 3.25, 4.0, 1.5, color);
            px(painter, square, 12.5, 7.0, 1.5, 2.0, color);
            px(painter, square, 5.0, 2.0, 1.5, 2.0, color);
        }
        Icon::Dither => {
            for y in 0..4 {
                for x in 0..4 {
                    if (x + y) % 2 == 0 {
                        px(painter, square, 2.0 + x as f32 * 3.0, 2.0 + y as f32 * 3.0, 3.0, 3.0, color);
                    }
                }
            }
        }
        Icon::Text => {
            px(painter, square, 2.5, 2.5, 11.0, 2.0, color);
            px(painter, square, 7.0, 4.0, 2.0, 9.5, color);
            px(painter, square, 5.0, 12.5, 6.0, 1.5, color);
        }
        Icon::Move => {
            px(painter, square, 7.25, 2.0, 1.5, 12.0, color);
            px(painter, square, 2.0, 7.25, 12.0, 1.5, color);
            px(painter, square, 5.5, 3.5, 5.0, 1.2, color);
            px(painter, square, 5.5, 11.3, 5.0, 1.2, color);
            px(painter, square, 3.5, 5.5, 1.2, 5.0, color);
            px(painter, square, 11.3, 5.5, 1.2, 5.0, color);
        }
        Icon::Hand => {
            px(painter, square, 5.0, 3.0, 1.5, 6.0, color);
            px(painter, square, 7.25, 2.0, 1.5, 7.0, color);
            px(painter, square, 9.5, 3.0, 1.5, 6.0, color);
            px(painter, square, 3.0, 7.0, 1.5, 4.0, color);
            px(painter, square, 4.5, 8.5, 7.5, 4.5, color);
        }
        Icon::Mirror => {
            px(painter, square, 7.5, 2.0, 1.0, 12.0, color);
            px(painter, square, 2.5, 5.0, 3.5, 6.0, color);
            px_outline(painter, square, 10.0, 5.0, 3.5, 6.0, color);
        }
        Icon::Tile => {
            px_outline(painter, square, 2.0, 2.0, 5.0, 5.0, color);
            px_outline(painter, square, 9.0, 2.0, 5.0, 5.0, color);
            px_outline(painter, square, 2.0, 9.0, 5.0, 5.0, color);
            px_outline(painter, square, 9.0, 9.0, 5.0, 5.0, color);
        }
        Icon::Grid => {
            for p in [2.0, 6.0, 10.0, 13.0] {
                px(painter, square, p, 2.0, 1.0, 12.0, color);
                px(painter, square, 2.0, p, 12.0, 1.0, color);
            }
        }
        Icon::Onion => {
            px_outline(painter, square, 2.0, 4.0, 7.5, 7.5, color);
            px(painter, square, 6.5, 5.0, 7.5, 7.5, color.gamma_multiply(0.55));
            px_outline(painter, square, 6.5, 5.0, 7.5, 7.5, color);
        }
        Icon::Undo => {
            px(painter, square, 3.0, 6.0, 9.0, 1.5, color);
            px(painter, square, 11.0, 6.0, 1.5, 5.5, color);
            px(painter, square, 5.0, 10.5, 7.5, 1.5, color);
            px(painter, square, 4.0, 4.5, 2.0, 1.5, color);
            px(painter, square, 4.0, 7.5, 2.0, 1.5, color);
        }
        Icon::Redo => {
            px(painter, square, 4.0, 6.0, 9.0, 1.5, color);
            px(painter, square, 3.5, 6.0, 1.5, 5.5, color);
            px(painter, square, 3.5, 10.5, 7.5, 1.5, color);
            px(painter, square, 10.0, 4.5, 2.0, 1.5, color);
            px(painter, square, 10.0, 7.5, 2.0, 1.5, color);
        }
        Icon::Save => {
            px_outline(painter, square, 2.5, 2.5, 11.0, 11.0, color);
            px(painter, square, 5.0, 3.0, 5.0, 4.0, color);
            px_outline(painter, square, 4.5, 9.0, 7.0, 4.0, color);
        }
        Icon::Export => {
            px(painter, square, 7.25, 2.5, 1.5, 7.5, color);
            px(painter, square, 5.0, 4.5, 6.0, 1.5, color);
            px(painter, square, 3.0, 10.0, 1.5, 3.0, color);
            px(painter, square, 11.5, 10.0, 1.5, 3.0, color);
            px(painter, square, 3.0, 12.0, 10.0, 1.5, color);
        }
        Icon::Plus => {
            px(painter, square, 7.25, 3.0, 1.5, 10.0, color);
            px(painter, square, 3.0, 7.25, 10.0, 1.5, color);
        }
        Icon::Minus => {
            px(painter, square, 3.0, 7.25, 10.0, 1.5, color);
        }
        Icon::Trash => {
            px(painter, square, 3.0, 4.0, 10.0, 1.5, color);
            px(painter, square, 6.0, 2.5, 4.0, 1.5, color);
            px_outline(painter, square, 4.0, 5.5, 8.0, 8.0, color);
            px(painter, square, 6.5, 7.5, 1.0, 4.0, color);
            px(painter, square, 8.5, 7.5, 1.0, 4.0, color);
        }
        Icon::Duplicate => {
            px_outline(painter, square, 2.5, 2.5, 8.0, 8.0, color);
            px_outline(painter, square, 5.5, 5.5, 8.0, 8.0, color);
        }
        Icon::Up => {
            px(painter, square, 7.0, 4.0, 2.0, 8.0, color);
            px(painter, square, 5.0, 6.0, 6.0, 1.5, color);
            px(painter, square, 3.5, 7.5, 9.0, 1.5, color);
        }
        Icon::Down => {
            px(painter, square, 7.0, 4.0, 2.0, 8.0, color);
            px(painter, square, 5.0, 8.5, 6.0, 1.5, color);
            px(painter, square, 3.5, 7.0, 9.0, 1.5, color);
        }
        Icon::Play => {
            px(painter, square, 4.5, 3.0, 2.0, 10.0, color);
            px(painter, square, 6.5, 4.5, 2.5, 7.0, color);
            px(painter, square, 9.0, 6.0, 2.5, 4.0, color);
            px(painter, square, 11.5, 7.0, 1.5, 2.0, color);
        }
        Icon::Pause => {
            px(painter, square, 4.0, 3.0, 3.0, 10.0, color);
            px(painter, square, 9.0, 3.0, 3.0, 10.0, color);
        }
        Icon::First => {
            px(painter, square, 3.0, 3.5, 2.0, 9.0, color);
            px(painter, square, 6.5, 6.5, 2.0, 3.0, color);
            px(painter, square, 8.5, 5.0, 2.0, 6.0, color);
            px(painter, square, 10.5, 3.5, 2.0, 9.0, color);
        }
        Icon::Last => {
            px(painter, square, 11.0, 3.5, 2.0, 9.0, color);
            px(painter, square, 7.5, 6.5, 2.0, 3.0, color);
            px(painter, square, 5.5, 5.0, 2.0, 6.0, color);
            px(painter, square, 3.5, 3.5, 2.0, 9.0, color);
        }
        Icon::Eye => {
            px_outline(painter, square, 2.0, 5.0, 12.0, 6.0, color);
            px(painter, square, 6.5, 6.5, 3.0, 3.0, color);
        }
        Icon::EyeOff => {
            px_outline(painter, square, 2.0, 5.0, 12.0, 6.0, color.gamma_multiply(0.5));
            for i in 0..10 {
                px(painter, square, 3.0 + i as f32, 3.0 + i as f32, 1.5, 1.5, color);
            }
        }
        Icon::Lock => {
            px_outline(painter, square, 5.0, 2.5, 6.0, 5.0, color);
            px(painter, square, 3.5, 7.0, 9.0, 6.5, color);
        }
        Icon::Unlock => {
            px_outline(painter, square, 5.0, 2.5, 6.0, 4.0, color.gamma_multiply(0.5));
            px_outline(painter, square, 3.5, 7.0, 9.0, 6.5, color.gamma_multiply(0.5));
        }
        Icon::Moon => {
            px(painter, square, 6.0, 2.5, 5.0, 2.0, color);
            px(painter, square, 4.0, 4.5, 3.5, 7.0, color);
            px(painter, square, 6.0, 11.5, 6.0, 2.0, color);
            px(painter, square, 10.0, 10.0, 2.0, 2.0, color);
        }
        Icon::Sun => {
            px(painter, square, 5.5, 5.5, 5.0, 5.0, color);
            px(painter, square, 7.25, 2.0, 1.5, 2.0, color);
            px(painter, square, 7.25, 12.0, 1.5, 2.0, color);
            px(painter, square, 2.0, 7.25, 2.0, 1.5, color);
            px(painter, square, 12.0, 7.25, 2.0, 1.5, color);
        }
        Icon::Help => {
            px_outline(painter, square, 2.5, 2.5, 11.0, 11.0, color);
            px(painter, square, 6.0, 5.0, 4.0, 1.5, color);
            px(painter, square, 8.5, 6.0, 1.5, 2.5, color);
            px(painter, square, 7.0, 7.5, 2.5, 1.5, color);
            px(painter, square, 7.0, 10.5, 1.8, 1.8, color);
        }
        Icon::Fit => {
            px(painter, square, 2.0, 2.0, 4.0, 1.5, color);
            px(painter, square, 2.0, 2.0, 1.5, 4.0, color);
            px(painter, square, 10.0, 2.0, 4.0, 1.5, color);
            px(painter, square, 12.5, 2.0, 1.5, 4.0, color);
            px(painter, square, 2.0, 12.5, 4.0, 1.5, color);
            px(painter, square, 2.0, 10.0, 1.5, 4.0, color);
            px(painter, square, 10.0, 12.5, 4.0, 1.5, color);
            px(painter, square, 12.5, 10.0, 1.5, 4.0, color);
        }
        Icon::Swap => {
            px(painter, square, 3.0, 5.0, 9.0, 1.5, color);
            px(painter, square, 10.0, 3.5, 1.5, 4.5, color);
            px(painter, square, 4.0, 10.0, 9.0, 1.5, color);
            px(painter, square, 4.5, 8.5, 1.5, 4.5, color);
        }
        Icon::Palette => {
            px_outline(painter, square, 2.0, 3.0, 12.0, 10.0, color);
            px(painter, square, 4.5, 5.5, 2.0, 2.0, color);
            px(painter, square, 8.0, 5.5, 2.0, 2.0, color);
            px(painter, square, 10.5, 8.5, 2.0, 2.0, color);
        }
        Icon::Layers => {
            px_outline(painter, square, 2.5, 3.0, 11.0, 3.0, color);
            px_outline(painter, square, 2.5, 7.0, 11.0, 3.0, color);
            px_outline(painter, square, 2.5, 11.0, 11.0, 2.5, color);
        }
        Icon::Frame => {
            px_outline(painter, square, 2.0, 3.0, 12.0, 10.0, color);
            px(painter, square, 4.0, 5.0, 1.5, 1.5, color);
            px(painter, square, 10.5, 5.0, 1.5, 1.5, color);
            px(painter, square, 4.0, 9.5, 1.5, 1.5, color);
            px(painter, square, 10.5, 9.5, 1.5, 1.5, color);
        }
        Icon::Image => {
            px_outline(painter, square, 2.0, 3.0, 12.0, 10.0, color);
            px(painter, square, 4.0, 9.5, 8.0, 1.5, color);
            px(painter, square, 5.5, 8.0, 3.0, 1.5, color);
            px(painter, square, 10.0, 5.0, 2.0, 2.0, color);
        }
        Icon::Close => {
            for i in 0..9 {
                px(painter, square, 3.5 + i as f32, 3.5 + i as f32, 1.6, 1.6, color);
                px(painter, square, 11.5 - i as f32, 3.5 + i as f32, 1.6, 1.6, color);
            }
        }
        Icon::Settings => {
            px(painter, square, 2.5, 4.0, 11.0, 1.5, color);
            px(painter, square, 2.5, 7.5, 11.0, 1.5, color);
            px(painter, square, 2.5, 11.0, 11.0, 1.5, color);
            px(painter, square, 5.0, 3.0, 2.0, 3.5, color);
            px(painter, square, 9.5, 6.5, 2.0, 3.5, color);
            px(painter, square, 6.5, 10.0, 2.0, 3.5, color);
        }
        Icon::Home => {
            px(painter, square, 7.0, 2.0, 2.0, 1.5, color);
            px(painter, square, 5.0, 3.5, 6.0, 1.5, color);
            px(painter, square, 3.0, 5.0, 10.0, 1.5, color);
            px(painter, square, 2.0, 6.5, 12.0, 1.5, color);
            px_outline(painter, square, 3.5, 7.5, 9.0, 6.5, color);
            px(painter, square, 6.5, 10.0, 3.0, 4.0, color);
        }
        Icon::Warning => {
            px(painter, square, 7.0, 2.0, 2.0, 2.0, color);
            px(painter, square, 5.5, 4.0, 5.0, 2.0, color);
            px(painter, square, 4.0, 6.0, 8.0, 2.5, color);
            px(painter, square, 2.5, 8.5, 11.0, 3.0, color);
            px(painter, square, 2.0, 11.5, 12.0, 2.0, color);
        }
    }
}

pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    active: bool,
    color: Color32,
    active_bg: Color32,
    active_border: Color32,
    hover_bg: Color32,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            painter.rect_filled(rect, 0.0, active_bg);
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0_f32, active_border),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, hover_bg);
        }
        let icon_rect = rect.shrink((size * 0.22).max(4.0));
        draw_icon(painter, icon_rect, icon, color);
    }
    response.on_hover_text(tooltip)
}
