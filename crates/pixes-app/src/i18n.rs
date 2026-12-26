//! Lightweight localization helper for Russian and English UI strings.
use crate::app::Tool;
use crate::document::BlendMode;
use crate::settings::Language;

pub fn tr<'a>(lang: Language, ru: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Ru => ru,
        Language::En => en,
    }
}

pub fn tool_label(tool: Tool, lang: Language) -> &'static str {
    match (tool, lang) {
        (Tool::Pencil, Language::Ru) => "Карандаш",
        (Tool::Pencil, Language::En) => "Pencil",
        (Tool::Eraser, Language::Ru) => "Ластик",
        (Tool::Eraser, Language::En) => "Eraser",
        (Tool::Fill, Language::Ru) => "Заливка",
        (Tool::Fill, Language::En) => "Fill",
        (Tool::Eyedropper, Language::Ru) => "Пипетка",
        (Tool::Eyedropper, Language::En) => "Eyedropper",
        (Tool::Line, Language::Ru) => "Линия",
        (Tool::Line, Language::En) => "Line",
        (Tool::Square, Language::Ru) => "Прямоугольник",
        (Tool::Square, Language::En) => "Rectangle",
        (Tool::Circle, Language::Ru) => "Эллипс",
        (Tool::Circle, Language::En) => "Ellipse",
        (Tool::Gradient, Language::Ru) => "Градиент",
        (Tool::Gradient, Language::En) => "Gradient",
        (Tool::Select, Language::Ru) => "Выделение",
        (Tool::Select, Language::En) => "Select",
        (Tool::Wand, Language::Ru) => "Волшебная палочка",
        (Tool::Wand, Language::En) => "Magic Wand",
        (Tool::Dither, Language::Ru) => "Дизеринг",
        (Tool::Dither, Language::En) => "Dither",
        (Tool::Text, Language::Ru) => "Текст",
        (Tool::Text, Language::En) => "Text",
        (Tool::Move, Language::Ru) => "Перемещение",
        (Tool::Move, Language::En) => "Move",
        (Tool::Hand, Language::Ru) => "Рука",
        (Tool::Hand, Language::En) => "Hand",
    }
}

pub fn blend_label(mode: BlendMode, lang: Language) -> &'static str {
    match (mode, lang) {
        (BlendMode::Normal, Language::Ru) => "Обычный",
        (BlendMode::Normal, Language::En) => "Normal",
        (BlendMode::Multiply, Language::Ru) => "Умножение",
        (BlendMode::Multiply, Language::En) => "Multiply",
        (BlendMode::Screen, Language::Ru) => "Экран",
        (BlendMode::Screen, Language::En) => "Screen",
        (BlendMode::Overlay, Language::Ru) => "Перекрытие",
        (BlendMode::Overlay, Language::En) => "Overlay",
    }
}
