//! Persistent user settings, accent presets, language selection, and custom hotkeys.
use crate::platform::{read_storage, write_storage};
use crate::theme::ThemeMode;
use egui::{Color32, Key};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SETTINGS_STORAGE_KEY: &str = "pixes-settings";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    Ru,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Ru, Language::En];

    pub fn label(self) -> &'static str {
        match self {
            Language::Ru => "Русский",
            Language::En => "English",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentColor {
    #[default]
    Forest,
    Slate,
    Terracotta,
    Ochre,
    Plum,
    Graphite,
}

impl AccentColor {
    pub const ALL: [AccentColor; 6] = [
        AccentColor::Forest,
        AccentColor::Slate,
        AccentColor::Terracotta,
        AccentColor::Ochre,
        AccentColor::Plum,
        AccentColor::Graphite,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (AccentColor::Forest, Language::Ru) => "Лесной зелёный",
            (AccentColor::Forest, Language::En) => "Forest green",
            (AccentColor::Slate, Language::Ru) => "Синий сланец",
            (AccentColor::Slate, Language::En) => "Slate blue",
            (AccentColor::Terracotta, Language::Ru) => "Терракота",
            (AccentColor::Terracotta, Language::En) => "Terracotta",
            (AccentColor::Ochre, Language::Ru) => "Охра",
            (AccentColor::Ochre, Language::En) => "Ochre",
            (AccentColor::Plum, Language::Ru) => "Слива",
            (AccentColor::Plum, Language::En) => "Plum",
            (AccentColor::Graphite, Language::Ru) => "Графит",
            (AccentColor::Graphite, Language::En) => "Graphite",
        }
    }

    /// Returns `(accent, wash, on_accent)` tuned for MogDopTeam's calm palette.
    pub fn colors(self, mode: ThemeMode) -> (Color32, Color32, Color32) {
        match (self, mode) {
            (AccentColor::Forest, ThemeMode::Light) => (
                Color32::from_rgb(0x47, 0x68, 0x4e),
                Color32::from_rgb(0xe9, 0xee, 0xe5),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Forest, ThemeMode::Dark) => (
                Color32::from_rgb(0xa6, 0xc5, 0xa1),
                Color32::from_rgb(0x30, 0x3f, 0x32),
                Color32::from_rgb(0x19, 0x24, 0x1b),
            ),
            (AccentColor::Slate, ThemeMode::Light) => (
                Color32::from_rgb(0x3d, 0x5f, 0x78),
                Color32::from_rgb(0xe5, 0xec, 0xf1),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Slate, ThemeMode::Dark) => (
                Color32::from_rgb(0x95, 0xbd, 0xd9),
                Color32::from_rgb(0x27, 0x38, 0x44),
                Color32::from_rgb(0x15, 0x20, 0x28),
            ),
            (AccentColor::Terracotta, ThemeMode::Light) => (
                Color32::from_rgb(0x9c, 0x4f, 0x3d),
                Color32::from_rgb(0xf2, 0xe7, 0xe4),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Terracotta, ThemeMode::Dark) => (
                Color32::from_rgb(0xe0, 0x9a, 0x88),
                Color32::from_rgb(0x44, 0x2e, 0x29),
                Color32::from_rgb(0x26, 0x18, 0x15),
            ),
            (AccentColor::Ochre, ThemeMode::Light) => (
                Color32::from_rgb(0x8c, 0x6d, 0x2c),
                Color32::from_rgb(0xf2, 0xec, 0xde),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Ochre, ThemeMode::Dark) => (
                Color32::from_rgb(0xde, 0xc1, 0x7a),
                Color32::from_rgb(0x3f, 0x37, 0x25),
                Color32::from_rgb(0x24, 0x1f, 0x14),
            ),
            (AccentColor::Plum, ThemeMode::Light) => (
                Color32::from_rgb(0x6c, 0x4a, 0x6b),
                Color32::from_rgb(0xee, 0xe6, 0xee),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Plum, ThemeMode::Dark) => (
                Color32::from_rgb(0xc9, 0xa6, 0xc8),
                Color32::from_rgb(0x3a, 0x2c, 0x3a),
                Color32::from_rgb(0x21, 0x18, 0x21),
            ),
            (AccentColor::Graphite, ThemeMode::Light) => (
                Color32::from_rgb(0x43, 0x49, 0x46),
                Color32::from_rgb(0xe7, 0xe8, 0xe5),
                Color32::from_rgb(0xff, 0xfe, 0xfa),
            ),
            (AccentColor::Graphite, ThemeMode::Dark) => (
                Color32::from_rgb(0xb8, 0xbf, 0xb9),
                Color32::from_rgb(0x31, 0x38, 0x34),
                Color32::from_rgb(0x18, 0x1d, 0x1a),
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HotkeyAction {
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
    FitCanvas,
    ToggleGrid,
    ToggleOnion,
    PlayPause,
}

impl HotkeyAction {
    pub const ALL: [HotkeyAction; 18] = [
        HotkeyAction::Pencil,
        HotkeyAction::Eraser,
        HotkeyAction::Fill,
        HotkeyAction::Eyedropper,
        HotkeyAction::Line,
        HotkeyAction::Square,
        HotkeyAction::Circle,
        HotkeyAction::Gradient,
        HotkeyAction::Select,
        HotkeyAction::Wand,
        HotkeyAction::Dither,
        HotkeyAction::Text,
        HotkeyAction::Move,
        HotkeyAction::Hand,
        HotkeyAction::FitCanvas,
        HotkeyAction::ToggleGrid,
        HotkeyAction::ToggleOnion,
        HotkeyAction::PlayPause,
    ];

    pub fn default_key(self) -> &'static str {
        match self {
            HotkeyAction::Pencil => "B",
            HotkeyAction::Eraser => "E",
            HotkeyAction::Fill => "G",
            HotkeyAction::Eyedropper => "I",
            HotkeyAction::Line => "L",
            HotkeyAction::Square => "U",
            HotkeyAction::Circle => "O",
            HotkeyAction::Gradient => "",
            HotkeyAction::Select => "M",
            HotkeyAction::Wand => "W",
            HotkeyAction::Dither => "D",
            HotkeyAction::Text => "T",
            HotkeyAction::Move => "V",
            HotkeyAction::Hand => "H",
            HotkeyAction::FitCanvas => "F",
            HotkeyAction::ToggleGrid => "Q",
            HotkeyAction::ToggleOnion => "K",
            HotkeyAction::PlayPause => "Space",
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (HotkeyAction::Pencil, Language::Ru) => "Карандаш",
            (HotkeyAction::Pencil, Language::En) => "Pencil",
            (HotkeyAction::Eraser, Language::Ru) => "Ластик",
            (HotkeyAction::Eraser, Language::En) => "Eraser",
            (HotkeyAction::Fill, Language::Ru) => "Заливка",
            (HotkeyAction::Fill, Language::En) => "Fill",
            (HotkeyAction::Eyedropper, Language::Ru) => "Пипетка",
            (HotkeyAction::Eyedropper, Language::En) => "Eyedropper",
            (HotkeyAction::Line, Language::Ru) => "Линия",
            (HotkeyAction::Line, Language::En) => "Line",
            (HotkeyAction::Square, Language::Ru) => "Прямоугольник",
            (HotkeyAction::Square, Language::En) => "Rectangle",
            (HotkeyAction::Circle, Language::Ru) => "Эллипс",
            (HotkeyAction::Circle, Language::En) => "Ellipse",
            (HotkeyAction::Gradient, Language::Ru) => "Градиент",
            (HotkeyAction::Gradient, Language::En) => "Gradient",
            (HotkeyAction::Select, Language::Ru) => "Выделение",
            (HotkeyAction::Select, Language::En) => "Select",
            (HotkeyAction::Wand, Language::Ru) => "Волшебная палочка",
            (HotkeyAction::Wand, Language::En) => "Magic Wand",
            (HotkeyAction::Dither, Language::Ru) => "Дизеринг",
            (HotkeyAction::Dither, Language::En) => "Dither",
            (HotkeyAction::Text, Language::Ru) => "Текст",
            (HotkeyAction::Text, Language::En) => "Text",
            (HotkeyAction::Move, Language::Ru) => "Перемещение",
            (HotkeyAction::Move, Language::En) => "Move",
            (HotkeyAction::Hand, Language::Ru) => "Рука",
            (HotkeyAction::Hand, Language::En) => "Hand",
            (HotkeyAction::FitCanvas, Language::Ru) => "Вписать холст",
            (HotkeyAction::FitCanvas, Language::En) => "Fit canvas",
            (HotkeyAction::ToggleGrid, Language::Ru) => "Пиксельная сетка",
            (HotkeyAction::ToggleGrid, Language::En) => "Pixel grid",
            (HotkeyAction::ToggleOnion, Language::Ru) => "Калька кадров",
            (HotkeyAction::ToggleOnion, Language::En) => "Onion skin",
            (HotkeyAction::PlayPause, Language::Ru) => "Воспроизвести / пауза",
            (HotkeyAction::PlayPause, Language::En) => "Play / pause",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotkeys {
    bindings: BTreeMap<HotkeyAction, String>,
}

impl Default for Hotkeys {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        for action in HotkeyAction::ALL {
            let key = action.default_key();
            if !key.is_empty() {
                bindings.insert(action, key.to_string());
            }
        }
        Self { bindings }
    }
}

impl Hotkeys {
    pub fn get(&self, action: HotkeyAction) -> &str {
        self.bindings
            .get(&action)
            .map(String::as_str)
            .unwrap_or("")
    }

    pub fn set(&mut self, action: HotkeyAction, key_name: String) {
        if key_name.is_empty() {
            self.bindings.remove(&action);
        } else {
            self.bindings.insert(action, key_name);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn action_for_key(&self, key: Key) -> Option<HotkeyAction> {
        let name = key_to_name(key)?;
        for action in HotkeyAction::ALL {
            if self.get(action).eq_ignore_ascii_case(name) {
                return Some(action);
            }
        }
        None
    }

    pub fn has_conflict(&self, action: HotkeyAction) -> bool {
        let target = self.get(action);
        if target.is_empty() {
            return false;
        }
        let mut count = 0;
        for candidate in HotkeyAction::ALL {
            if self.get(candidate).eq_ignore_ascii_case(target) {
                count += 1;
            }
        }
        count > 1
    }
}

pub fn key_to_name(key: Key) -> Option<&'static str> {
    let name = match key {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Semicolon => ";",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Minus => "-",
        Key::Equals => "=",
        _ => return None,
    };
    Some(name)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemeMode,
    pub accent: AccentColor,
    pub language: Language,
    pub show_start_menu: bool,
    pub confirm_unsaved: bool,
    pub autosave_recents: bool,
    pub default_width: u32,
    pub default_height: u32,
    pub default_fps: u32,
    pub default_grid: bool,
    pub hotkeys: Hotkeys,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            accent: AccentColor::Forest,
            language: Language::Ru,
            show_start_menu: true,
            confirm_unsaved: true,
            autosave_recents: true,
            default_width: 64,
            default_height: 64,
            default_fps: 6,
            default_grid: false,
            hotkeys: Hotkeys::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut settings = read_storage(SETTINGS_STORAGE_KEY)
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .unwrap_or_default();

        // Keep backwards compatibility with the legacy `pixes-theme` key.
        if read_storage(SETTINGS_STORAGE_KEY).is_none() {
            match read_storage("pixes-theme").as_deref() {
                Some("dark") => settings.theme = ThemeMode::Dark,
                Some("light") => settings.theme = ThemeMode::Light,
                _ => {}
            }
        }

        settings.default_width = settings.default_width.clamp(1, 2048);
        settings.default_height = settings.default_height.clamp(1, 2048);
        settings.default_fps = settings.default_fps.clamp(1, 30);
        settings
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            write_storage(SETTINGS_STORAGE_KEY, &json);
        }
        let legacy_theme = match self.theme {
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        };
        write_storage("pixes-theme", legacy_theme);
    }
}
