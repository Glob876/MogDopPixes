//! Main egui editor state, layout (wide desktop & narrow mobile/portrait), and drawing loop.
use crate::art::{sample_document, BUILTIN_PALETTES, FOREST_PALETTE};
use crate::document::{check_budget, BlendMode, History, PixelDocument};
use crate::files::{
    export_gif, export_jasc_pal, export_jpeg, export_png, export_spritesheet, extract_palette,
    import_bytes, parse_palette,
};
use crate::i18n::{blend_label, tool_label, tr};
use crate::icons::{draw_icon, icon_button, Icon};
use crate::pixelfont::glyph_5x7;
use crate::platform::{
    current_timestamp_secs, open_file_async, save_file, set_before_unload, Inbox,
};
use crate::raster::{apply_color_adjust, rectangle_mask, translate_cel, BrushOptions, Raster};
use crate::recents::{format_relative_time, RecentProjects};
use crate::render::{
    composite_frame, composite_with_overlay, format_hex, parse_hex, rgba_to_color_image,
};
use crate::settings::{key_to_name, AccentColor, HotkeyAction, Language, Settings};
use crate::theme::{apply_theme, install_fonts, Palette, ThemeMode};
use egui::{
    Color32, Context, CornerRadius, Frame as EguiFrame, Key, Pos2, Rect, RichText,
    Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use mogdoppixes_core::{apply_palette as core_apply_palette, flood_mask, resize_nearest, transform};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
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
}

impl Tool {
    pub const ALL: [Tool; 14] = [
        Tool::Pencil,
        Tool::Eraser,
        Tool::Fill,
        Tool::Eyedropper,
        Tool::Line,
        Tool::Square,
        Tool::Circle,
        Tool::Gradient,
        Tool::Select,
        Tool::Wand,
        Tool::Dither,
        Tool::Text,
        Tool::Move,
        Tool::Hand,
    ];

    pub fn label_ru(self) -> &'static str {
        tool_label(self, Language::Ru)
    }

    pub fn label(self, lang: Language) -> &'static str {
        tool_label(self, lang)
    }

    pub fn hotkey_action(self) -> HotkeyAction {
        match self {
            Tool::Pencil => HotkeyAction::Pencil,
            Tool::Eraser => HotkeyAction::Eraser,
            Tool::Fill => HotkeyAction::Fill,
            Tool::Eyedropper => HotkeyAction::Eyedropper,
            Tool::Line => HotkeyAction::Line,
            Tool::Square => HotkeyAction::Square,
            Tool::Circle => HotkeyAction::Circle,
            Tool::Gradient => HotkeyAction::Gradient,
            Tool::Select => HotkeyAction::Select,
            Tool::Wand => HotkeyAction::Wand,
            Tool::Dither => HotkeyAction::Dither,
            Tool::Text => HotkeyAction::Text,
            Tool::Move => HotkeyAction::Move,
            Tool::Hand => HotkeyAction::Hand,
        }
    }

    pub fn shortcut(self) -> &'static str {
        self.hotkey_action().default_key()
    }

    pub fn icon(self) -> Icon {
        match self {
            Tool::Pencil => Icon::Pencil,
            Tool::Eraser => Icon::Eraser,
            Tool::Fill => Icon::Fill,
            Tool::Eyedropper => Icon::Eyedropper,
            Tool::Line => Icon::Line,
            Tool::Square => Icon::Square,
            Tool::Circle => Icon::Circle,
            Tool::Gradient => Icon::Gradient,
            Tool::Select => Icon::Select,
            Tool::Wand => Icon::Wand,
            Tool::Dither => Icon::Dither,
            Tool::Text => Icon::Text,
            Tool::Move => Icon::Move,
            Tool::Hand => Icon::Hand,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MobileDrawer {
    None,
    Palette,
    Layers,
    Timeline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportFormat {
    Png,
    Jpeg,
    Gif,
    Sheet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InboxPurpose {
    Project,
    Palette,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    General,
    Appearance,
    Hotkeys,
    Help,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PendingAction {
    NewProject,
    OpenFile,
    OpenRecent(String),
    OpenSample,
    CloseApp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ModalDialog {
    None,
    NewProject,
    Rename,
    Export,
    Resize,
    Adjust,
    FrameSettings,
    TextPrompt { x: i32, y: i32 },
    Settings,
    UnsavedChanges,
}

struct StrokeSession {
    before_doc: PixelDocument,
    working_cel: Vec<u8>,
    start_x: i32,
    start_y: i32,
    last_x: i32,
    last_y: i32,
}

struct Clipboard {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

pub struct MogDopPixesApp {
    document: PixelDocument,
    doc_id: String,
    history: History,
    theme: ThemeMode,
    settings: Settings,
    recents: RecentProjects,
    show_start_menu: bool,
    settings_tab: SettingsTab,
    capturing_hotkey: Option<HotkeyAction>,
    pending_action: Option<PendingAction>,
    allow_close: bool,
    last_before_unload: bool,
    dirty: bool,
    selected_layer: usize,
    selected_frame: usize,
    tool: Tool,
    foreground: [u8; 4],
    background: [u8; 4],
    brush_size: u32,
    brush_opacity: u8,
    brush_round: bool,
    filled_shape: bool,
    fill_tolerance: u8,
    mirror_x: bool,
    mirror_y: bool,
    wrap: bool,
    show_grid: bool,
    onion_skin: bool,
    custom_board_bg: Option<Color32>,
    zoom: f32,
    pan: Vec2,
    fit_requested: bool,
    playing: bool,
    fps: u32,
    last_frame_time: f64,
    selection: Option<Vec<u8>>,
    clipboard: Option<Clipboard>,
    stroke: Option<StrokeSession>,
    hover_pixel: Option<(i32, i32)>,
    mobile_drawer: MobileDrawer,
    modal: ModalDialog,
    palette_preset_idx: usize,
    toast: Option<(String, f64)>,

    // Dialog inputs
    new_name: String,
    new_width: String,
    new_height: String,
    rename_buf: String,
    export_format: ExportFormat,
    export_scale: u32,
    export_columns: u32,
    resize_w: String,
    resize_h: String,
    adjust_brightness: i32,
    adjust_contrast: i32,
    frame_duration_buf: String,
    text_input_buf: String,

    // Textures
    canvas_tex: Option<TextureHandle>,
    canvas_dirty: bool,
    frame_thumbs: Vec<Option<TextureHandle>>,
    thumbs_dirty: bool,

    // File inbox
    inbox: Inbox,
    inbox_purpose: InboxPurpose,
}

impl MogDopPixesApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_theme: Option<ThemeMode>) -> Self {
        install_fonts(&cc.egui_ctx);
        let mut settings = Settings::load();
        if let Some(theme) = initial_theme {
            settings.theme = theme;
        }
        let theme = settings.theme;
        apply_theme(&cc.egui_ctx, theme, settings.accent);

        let recents = RecentProjects::load();
        let document = sample_document();
        let doc_id = "sample".to_string();
        let fg = parse_hex(FOREST_PALETTE[2]);
        let bg = parse_hex("#f7f6f2");
        let show_start_menu = settings.show_start_menu;
        let default_width = settings.default_width.to_string();
        let default_height = settings.default_height.to_string();
        let default_fps = settings.default_fps;
        let default_grid = settings.default_grid;

        set_before_unload(false);

        Self {
            document,
            doc_id,
            history: History::default(),
            theme,
            settings,
            recents,
            show_start_menu,
            settings_tab: SettingsTab::General,
            capturing_hotkey: None,
            pending_action: None,
            allow_close: false,
            last_before_unload: false,
            dirty: false,
            selected_layer: 0,
            selected_frame: 0,
            tool: Tool::Pencil,
            foreground: fg,
            background: bg,
            brush_size: 1,
            brush_opacity: 100,
            brush_round: false,
            filled_shape: false,
            fill_tolerance: 0,
            mirror_x: false,
            mirror_y: false,
            wrap: false,
            show_grid: default_grid,
            onion_skin: false,
            custom_board_bg: None,
            zoom: 6.0,
            pan: Vec2::ZERO,
            fit_requested: true,
            playing: false,
            fps: default_fps,
            last_frame_time: 0.0,
            selection: None,
            clipboard: None,
            stroke: None,
            hover_pixel: None,
            mobile_drawer: MobileDrawer::None,
            modal: ModalDialog::None,
            palette_preset_idx: 0,
            toast: None,
            new_name: "Новый спрайт".to_string(),
            new_width: default_width,
            new_height: default_height,
            rename_buf: String::new(),
            export_format: ExportFormat::Png,
            export_scale: 4,
            export_columns: 4,
            resize_w: "64".to_string(),
            resize_h: "64".to_string(),
            adjust_brightness: 0,
            adjust_contrast: 0,
            frame_duration_buf: "167".to_string(),
            text_input_buf: "Привет".to_string(),
            canvas_tex: None,
            canvas_dirty: true,
            frame_thumbs: Vec::new(),
            thumbs_dirty: true,
            inbox: Arc::new(Mutex::new(Vec::new())),
            inbox_purpose: InboxPurpose::Project,
        }
    }

    fn show_toast(&mut self, ctx: &Context, msg: impl Into<String>) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time) + 3.0));
    }

    fn apply_current_theme(&self, ctx: &Context) {
        apply_theme(ctx, self.theme, self.settings.accent);
    }

    fn toggle_theme(&mut self, ctx: &Context) {
        self.theme = match self.theme {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        self.settings.theme = self.theme;
        self.apply_current_theme(ctx);
        self.settings.save();
    }

    fn sync_before_unload(&mut self) {
        let should_warn = self.dirty && self.settings.confirm_unsaved;
        if should_warn != self.last_before_unload {
            set_before_unload(should_warn);
            self.last_before_unload = should_warn;
        }
    }

    fn record_current_recent(&mut self, source_label: &str) {
        if !self.settings.autosave_recents {
            return;
        }
        let id = self.doc_id.clone();
        self.recents.record(&id, &self.document, source_label);
    }

    fn make_doc_id(name: &str) -> String {
        let stamp = current_timestamp_secs();
        let slug: String = name
            .chars()
            .filter(|ch| ch.is_alphanumeric() || *ch == '-' || *ch == '_')
            .take(32)
            .collect();
        if slug.is_empty() {
            format!("doc-{stamp}")
        } else {
            format!("{slug}-{stamp}")
        }
    }

    fn request_action(&mut self, action: PendingAction) {
        if self.dirty && self.settings.confirm_unsaved {
            self.pending_action = Some(action);
            self.modal = ModalDialog::UnsavedChanges;
        } else {
            self.execute_pending_action(action);
        }
    }

    fn execute_pending_action(&mut self, action: PendingAction) {
        match action {
            PendingAction::NewProject => {
                self.new_width = self.settings.default_width.to_string();
                self.new_height = self.settings.default_height.to_string();
                self.new_name = tr(self.settings.language, "Новый спрайт", "New sprite").to_string();
                self.modal = ModalDialog::NewProject;
            }
            PendingAction::OpenFile => {
                self.inbox_purpose = InboxPurpose::Project;
                open_file_async(
                    self.inbox.clone(),
                    ".pixes,.png,.jpg,.jpeg,.webp,.gif,.ase,.aseprite",
                );
            }
            PendingAction::OpenRecent(id) => {
                if let Ok(doc) = self.recents.open(&id) {
                    self.history.clear();
                    self.doc_id = id.clone();
                    self.document = doc;
                    self.selected_layer = 0;
                    self.selected_frame = 0;
                    self.selection = None;
                    self.dirty = false;
                    self.fit_requested = true;
                    self.canvas_dirty = true;
                    self.thumbs_dirty = true;
                    self.show_start_menu = false;
                    self.sync_before_unload();
                    self.record_current_recent("recent");
                }
            }
            PendingAction::OpenSample => {
                self.history.clear();
                self.doc_id = "sample".to_string();
                self.document = sample_document();
                self.selected_layer = 0;
                self.selected_frame = 0;
                self.selection = None;
                self.dirty = false;
                self.fit_requested = true;
                self.canvas_dirty = true;
                self.thumbs_dirty = true;
                self.show_start_menu = false;
                self.sync_before_unload();
            }
            PendingAction::CloseApp => {
                self.allow_close = true;
            }
        }
    }

    fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_tab = tab;
        self.capturing_hotkey = None;
        self.modal = ModalDialog::Settings;
    }

    fn mark_changed(&mut self) {
        self.dirty = true;
        self.canvas_dirty = true;
        self.thumbs_dirty = true;
        self.sync_before_unload();
    }

    fn clamp_indices(&mut self) {
        if self.selected_layer >= self.document.layers.len() {
            self.selected_layer = self.document.layers.len().saturating_sub(1);
        }
        if self.selected_frame >= self.document.frames.len() {
            self.selected_frame = self.document.frames.len().saturating_sub(1);
        }
    }

    fn undo(&mut self) {
        if let Some(prev) = self.history.undo(self.document.clone()) {
            self.document = prev;
            self.clamp_indices();
            self.selection = None;
            self.mark_changed();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.history.redo(self.document.clone()) {
            self.document = next;
            self.clamp_indices();
            self.selection = None;
            self.mark_changed();
        }
    }

    fn brush_options(&self) -> BrushOptions {
        BrushOptions {
            size: self.brush_size.max(1),
            color: self.foreground,
            secondary: self.background,
            opacity: (self.brush_opacity as f32 / 100.0).clamp(0.01, 1.0),
            erase: self.tool == Tool::Eraser,
            dither: self.tool == Tool::Dither,
            round: self.brush_round,
            filled: self.filled_shape,
            mirror_x: self.mirror_x,
            mirror_y: self.mirror_y,
            wrap: self.wrap,
        }
    }

    fn can_edit_active_layer(&self, ctx: &Context) -> bool {
        if let Some(layer) = self.document.layers.get(self.selected_layer) {
            if layer.locked {
                return false;
            }
            if !layer.visible {
                return false;
            }
            let _ = ctx;
            true
        } else {
            false
        }
    }

    fn save_project_file(&mut self, ctx: &Context) -> bool {
        match self.document.to_json() {
            Ok(json) => {
                let filename = format!("{}.pixes", self.document.name);
                match save_file(&filename, json.as_bytes()) {
                    Ok(true) => {
                        self.dirty = false;
                        self.sync_before_unload();
                        self.record_current_recent(&filename);
                        let msg = match self.settings.language {
                            Language::Ru => format!("Сохранено: {filename}"),
                            Language::En => format!("Saved: {filename}"),
                        };
                        self.show_toast(ctx, msg);
                        true
                    }
                    Ok(false) => false,
                    Err(err) => {
                        self.show_toast(ctx, err);
                        false
                    }
                }
            }
            Err(err) => {
                self.show_toast(ctx, err);
                false
            }
        }
    }

    fn copy_selection(&mut self, ctx: &Context, cut: bool) {
        let w = self.document.width;
        let h = self.document.height;
        let Some(cel) = self
            .document
            .frames
            .get(self.selected_frame)
            .and_then(|f| f.cels.get(self.selected_layer))
        else {
            return;
        };
        let mut pixels = vec![0u8; cel.len()];
        for i in 0..(w * h) as usize {
            let take = self.selection.as_ref().map_or(true, |m| m[i] != 0);
            if take {
                let o = i * 4;
                pixels[o..o + 4].copy_from_slice(&cel[o..o + 4]);
            }
        }
        self.clipboard = Some(Clipboard {
            width: w,
            height: h,
            pixels,
        });
        if cut && self.can_edit_active_layer(ctx) {
            self.clear_selection(ctx);
        } else {
            self.show_toast(ctx, "Скопировано в буфер");
        }
    }

    fn clear_selection(&mut self, ctx: &Context) {
        if !self.can_edit_active_layer(ctx) {
            self.show_toast(ctx, "Слой заблокирован или скрыт");
            return;
        }
        self.history.push(self.document.clone());
        let sel = self.selection.clone();
        if let Some(cel) = self
            .document
            .frames
            .get_mut(self.selected_frame)
            .and_then(|f| f.cels.get_mut(self.selected_layer))
        {
            if let Some(mask) = sel {
                for (i, &hit) in mask.iter().enumerate() {
                    if hit != 0 {
                        let o = i * 4;
                        cel[o..o + 4].fill(0);
                    }
                }
            } else {
                cel.fill(0);
            }
            self.mark_changed();
        }
    }

    fn paste_clipboard(&mut self, ctx: &Context) {
        let Some(clip) = &self.clipboard else {
            return;
        };
        if !self.can_edit_active_layer(ctx) {
            self.show_toast(ctx, "Слой заблокирован или скрыт");
            return;
        }
        self.history.push(self.document.clone());
        let w = self.document.width.min(clip.width);
        let h = self.document.height.min(clip.height);
        let doc_w = self.document.width;
        if let Some(cel) = self
            .document
            .frames
            .get_mut(self.selected_frame)
            .and_then(|f| f.cels.get_mut(self.selected_layer))
        {
            for y in 0..h {
                for x in 0..w {
                    let si = ((y * clip.width + x) * 4) as usize;
                    let di = ((y * doc_w + x) * 4) as usize;
                    if clip.pixels[si + 3] > 0 {
                        cel[di..di + 4].copy_from_slice(&clip.pixels[si..si + 4]);
                    }
                }
            }
            self.mark_changed();
            self.show_toast(ctx, "Вставлено");
        }
    }

    fn apply_canvas_transform(&mut self, mode: u8) {
        self.history.push(self.document.clone());
        let w = self.document.width;
        let h = self.document.height;
        for frame in &mut self.document.frames {
            for cel in &mut frame.cels {
                *cel = transform(cel, w, h, mode);
            }
        }
        if mode == 2 {
            self.document.width = h;
            self.document.height = w;
            self.fit_requested = true;
        }
        self.selection = None;
        self.mark_changed();
    }

    fn apply_palette_to_layer(&mut self, ctx: &Context) {
        if !self.can_edit_active_layer(ctx) {
            self.show_toast(ctx, "Слой заблокирован или скрыт");
            return;
        }
        let mut pal_bytes = Vec::with_capacity(self.document.palette.len() * 3);
        for hex in &self.document.palette {
            let [r, g, b, _] = parse_hex(hex);
            pal_bytes.extend_from_slice(&[r, g, b]);
        }
        if pal_bytes.is_empty() {
            return;
        }
        self.history.push(self.document.clone());
        if let Some(cel) = self
            .document
            .frames
            .get_mut(self.selected_frame)
            .and_then(|f| f.cels.get_mut(self.selected_layer))
        {
            *cel = core_apply_palette(cel, &pal_bytes);
            self.mark_changed();
            self.show_toast(ctx, "Палитра применена к слою");
        }
    }

    fn draw_pixel_text(&mut self, x0: i32, y0: i32, text: &str) {
        if text.is_empty() {
            return;
        }
        self.history.push(self.document.clone());
        let opts = self.brush_options();
        let w = self.document.width;
        let h = self.document.height;
        let sel = self.selection.as_deref();
        if let Some(cel) = self
            .document
            .frames
            .get_mut(self.selected_frame)
            .and_then(|f| f.cels.get_mut(self.selected_layer))
        {
            let mut raster = Raster::new(cel, w, h, &opts, sel);
            let mut cursor_x = x0;
            for ch in text.chars() {
                if ch == '\n' {
                    continue;
                }
                let rows = glyph_5x7(ch);
                for (row_idx, &bits) in rows.iter().enumerate() {
                    for col in 0..5 {
                        if (bits & (1 << (4 - col))) != 0 {
                            raster.dot(cursor_x + col, y0 + row_idx as i32, opts.color);
                        }
                    }
                }
                cursor_x += 6;
            }
        }
        self.mark_changed();
    }

    fn process_inbox(&mut self, ctx: &Context) {
        let items: Vec<_> = {
            let Ok(mut guard) = self.inbox.lock() else {
                return;
            };
            if guard.is_empty() {
                return;
            }
            guard.drain(..).collect()
        };
        for item in items {
            match self.inbox_purpose {
                InboxPurpose::Project => match import_bytes(&item.name, &item.bytes) {
                    Ok(doc) => {
                        self.history.clear();
                        self.doc_id = Self::make_doc_id(&item.name);
                        self.document = doc;
                        self.selected_layer = 0;
                        self.selected_frame = 0;
                        self.selection = None;
                        self.dirty = false;
                        self.fit_requested = true;
                        self.canvas_dirty = true;
                        self.thumbs_dirty = true;
                        self.show_start_menu = false;
                        self.sync_before_unload();
                        self.record_current_recent(&item.name);
                        let msg = match self.settings.language {
                            Language::Ru => format!("Открыт файл: {}", item.name),
                            Language::En => format!("Opened file: {}", item.name),
                        };
                        self.show_toast(ctx, msg);
                    }
                    Err(err) => self.show_toast(ctx, err),
                },
                InboxPurpose::Palette => {
                    let text = String::from_utf8_lossy(&item.bytes);
                    match parse_palette(&text) {
                        Ok(colors) => {
                            self.history.push(self.document.clone());
                            self.document.palette = colors;
                            self.show_toast(
                                ctx,
                                tr(self.settings.language, "Палитра загружена", "Palette loaded"),
                            );
                        }
                        Err(err) => self.show_toast(ctx, err),
                    }
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &Context) {
        if let Some(target_action) = self.capturing_hotkey {
            let events = ctx.input(|i| i.events.clone());
            for event in events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    ..
                } = event
                {
                    if key == Key::Escape {
                        self.capturing_hotkey = None;
                    } else if let Some(name) = key_to_name(key) {
                        self.settings.hotkeys.set(target_action, name.to_string());
                        self.settings.save();
                        self.capturing_hotkey = None;
                    }
                    break;
                }
            }
            return;
        }

        if ctx.wants_keyboard_input() || self.modal != ModalDialog::None || self.show_start_menu {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        let mods = ctx.input(|i| i.modifiers);
        for event in events {
            if let egui::Event::Key {
                key,
                pressed: true,
                ..
            } = event
            {
                if mods.command {
                    match key {
                        Key::Z if mods.shift => self.redo(),
                        Key::Z => self.undo(),
                        Key::Y => self.redo(),
                        Key::S => {
                            self.save_project_file(ctx);
                        }
                        Key::E => self.modal = ModalDialog::Export,
                        Key::O => self.request_action(PendingAction::OpenFile),
                        Key::N => self.request_action(PendingAction::NewProject),
                        Key::Comma => self.open_settings(SettingsTab::General),
                        Key::C => self.copy_selection(ctx, false),
                        Key::X => self.copy_selection(ctx, true),
                        Key::V => self.paste_clipboard(ctx),
                        Key::A => {
                            let len = (self.document.width * self.document.height) as usize;
                            self.selection = Some(vec![1; len]);
                        }
                        _ => {}
                    }
                } else {
                    match key {
                        Key::Escape => self.selection = None,
                        Key::Delete | Key::Backspace => self.clear_selection(ctx),
                        _ => {
                            if let Some(action) = self.settings.hotkeys.action_for_key(key) {
                                match action {
                                    HotkeyAction::Pencil => self.tool = Tool::Pencil,
                                    HotkeyAction::Eraser => self.tool = Tool::Eraser,
                                    HotkeyAction::Fill => self.tool = Tool::Fill,
                                    HotkeyAction::Eyedropper => self.tool = Tool::Eyedropper,
                                    HotkeyAction::Line => self.tool = Tool::Line,
                                    HotkeyAction::Square => self.tool = Tool::Square,
                                    HotkeyAction::Circle => self.tool = Tool::Circle,
                                    HotkeyAction::Gradient => self.tool = Tool::Gradient,
                                    HotkeyAction::Select => self.tool = Tool::Select,
                                    HotkeyAction::Wand => self.tool = Tool::Wand,
                                    HotkeyAction::Dither => self.tool = Tool::Dither,
                                    HotkeyAction::Text => self.tool = Tool::Text,
                                    HotkeyAction::Move => self.tool = Tool::Move,
                                    HotkeyAction::Hand => self.tool = Tool::Hand,
                                    HotkeyAction::FitCanvas => self.fit_requested = true,
                                    HotkeyAction::ToggleGrid => self.show_grid = !self.show_grid,
                                    HotkeyAction::ToggleOnion => self.onion_skin = !self.onion_skin,
                                    HotkeyAction::PlayPause => self.playing = !self.playing,
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn update_animation(&mut self, ctx: &Context) {
        if !self.playing || self.document.frames.len() <= 1 {
            return;
        }
        let now = ctx.input(|i| i.time);
        let delay = (1.0 / self.fps.max(1) as f64).max(0.03);
        if now - self.last_frame_time >= delay {
            self.last_frame_time = now;
            self.selected_frame = (self.selected_frame + 1) % self.document.frames.len();
            self.canvas_dirty = true;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(delay));
    }

    fn ensure_canvas_texture(&mut self, ctx: &Context) {
        if !self.canvas_dirty && self.canvas_tex.is_some() {
            return;
        }
        let rgba = if let Some(ref stroke) = self.stroke {
            composite_with_overlay(
                &self.document,
                self.selected_frame,
                self.selected_layer,
                &stroke.working_cel,
            )
        } else {
            composite_frame(&self.document, self.selected_frame)
        };
        let image = rgba_to_color_image(&rgba, self.document.width, self.document.height);
        if let Some(ref mut tex) = self.canvas_tex {
            tex.set(image, TextureOptions::NEAREST);
        } else {
            self.canvas_tex = Some(ctx.load_texture("artwork", image, TextureOptions::NEAREST));
        }
        self.canvas_dirty = false;
    }

    fn ensure_thumbs(&mut self, ctx: &Context) {
        if !self.thumbs_dirty && self.frame_thumbs.len() == self.document.frames.len() {
            return;
        }
        self.frame_thumbs.clear();
        for idx in 0..self.document.frames.len() {
            let rgba = composite_frame(&self.document, idx);
            let image = rgba_to_color_image(&rgba, self.document.width, self.document.height);
            let tex = ctx.load_texture(format!("frame_thumb_{idx}"), image, TextureOptions::NEAREST);
            self.frame_thumbs.push(Some(tex));
        }
        self.thumbs_dirty = false;
    }
}

impl eframe::App for MogDopPixesApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.dirty && self.settings.confirm_unsaved && !self.allow_close {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending_action = Some(PendingAction::CloseApp);
                self.modal = ModalDialog::UnsavedChanges;
            }
        }
        if self.allow_close {
            self.allow_close = false;
            self.dirty = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        self.process_inbox(ctx);
        self.handle_shortcuts(ctx);
        self.update_animation(ctx);
        self.ensure_canvas_texture(ctx);
        self.ensure_thumbs(ctx);

        let palette = Palette::for_mode_and_accent(self.theme, self.settings.accent);
        let screen_w = ctx.screen_rect().width();
        let is_mobile = screen_w < 760.0;

        if self.show_start_menu {
            egui::TopBottomPanel::top("start_header")
                .frame(EguiFrame::NONE.fill(palette.paper))
                .show(ctx, |ui| {
                    self.render_header(ui, palette, is_mobile);
                });
            egui::CentralPanel::default()
                .frame(EguiFrame::NONE.fill(palette.paper))
                .show(ctx, |ui| {
                    self.render_start_menu(ui, palette, is_mobile);
                });
            self.render_modals(ctx, palette);
            self.render_toast(ctx, palette);
            return;
        }

        // Top Header + Menu bar + Document bar
        egui::TopBottomPanel::top("top_chrome")
            .frame(EguiFrame::NONE.fill(palette.paper))
            .show(ctx, |ui| {
                self.render_header(ui, palette, is_mobile);
                self.render_menu_bar(ui, palette, is_mobile);
                self.render_document_bar(ui, palette);
            });

        // Bottom Status bar + Mobile Dock
        egui::TopBottomPanel::bottom("bottom_chrome")
            .frame(EguiFrame::NONE.fill(palette.panel))
            .show(ctx, |ui| {
                if is_mobile {
                    self.render_mobile_tools_strip(ui, palette);
                    self.render_mobile_dock(ui, palette);
                } else {
                    self.render_status_bar(ui, palette);
                }
            });

        if !is_mobile {
            // Left Tool Rail
            egui::SidePanel::left("tool_rail")
                .exact_width(90.0)
                .resizable(false)
                .frame(
                    EguiFrame::NONE
                        .fill(palette.panel)
                        .stroke(Stroke::new(1.0_f32, palette.line)),
                )
                .show(ctx, |ui| {
                    self.render_tool_rail(ui, palette);
                });

            // Right Sidebar (Palette, Navigator, Layers)
            egui::SidePanel::right("right_sidebar")
                .exact_width(266.0)
                .resizable(false)
                .frame(
                    EguiFrame::NONE
                        .fill(palette.panel)
                        .stroke(Stroke::new(1.0_f32, palette.line)),
                )
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        self.render_palette_panel(ui, palette);
                        self.render_navigator_panel(ui, palette);
                        self.render_layers_panel(ui, palette);
                    });
                });

            // Bottom Timeline
            egui::TopBottomPanel::bottom("timeline_panel")
                .exact_height(126.0)
                .resizable(false)
                .frame(
                    EguiFrame::NONE
                        .fill(palette.panel)
                        .stroke(Stroke::new(1.0_f32, palette.line)),
                )
                .show(ctx, |ui| {
                    self.render_timeline_panel(ui, palette);
                });
        }

        // Center Workspace
        egui::CentralPanel::default()
            .frame(EguiFrame::NONE.fill(palette.board))
            .show(ctx, |ui| {
                if is_mobile && self.mobile_drawer != MobileDrawer::None {
                    self.render_mobile_drawer(ui, palette);
                } else {
                    self.render_tool_options(ui, palette, is_mobile);
                    self.render_viewport(ui, palette);
                }
            });

        self.render_modals(ctx, palette);
        self.render_toast(ctx, palette);
    }
}

impl MogDopPixesApp {
    fn render_header(&mut self, ui: &mut egui::Ui, p: Palette, is_mobile: bool) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 44.0)).1;
        ui.painter().rect_filled(rect, 0.0, p.paper);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, p.line),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(14.0, 0.0))));
        let lang = self.settings.language;
        child.horizontal_centered(|ui| {
            // Pixel brand mark
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
            draw_icon(ui.painter(), icon_rect, Icon::Image, p.green);
            ui.label(RichText::new("MogDop").size(16.0).strong().color(p.ink));
            ui.add_space(-6.0);
            ui.label(RichText::new("Pixes").size(16.0).strong().color(p.green));
            EguiFrame::NONE
                .stroke(Stroke::new(1.0_f32, p.line))
                .inner_margin(egui::Margin::symmetric(5, 2))
                .show(ui, |ui| {
                    ui.label(RichText::new(env!("CARGO_PKG_VERSION")).monospace().size(9.0).color(p.muted));
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let theme_icon = if self.theme == ThemeMode::Light {
                    Icon::Moon
                } else {
                    Icon::Sun
                };
                if icon_button(
                    ui,
                    theme_icon,
                    30.0,
                    false,
                    p.muted,
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Переключить тему", "Toggle theme"),
                )
                .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.toggle_theme(&ctx);
                }
                if icon_button(
                    ui,
                    Icon::Settings,
                    30.0,
                    self.modal == ModalDialog::Settings && self.settings_tab != SettingsTab::Help,
                    p.muted,
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Настройки (Ctrl+,)", "Settings (Ctrl+,)"),
                )
                .clicked()
                {
                    self.open_settings(SettingsTab::General);
                }
                if icon_button(
                    ui,
                    Icon::Help,
                    30.0,
                    self.modal == ModalDialog::Settings && self.settings_tab == SettingsTab::Help,
                    p.muted,
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Справка и горячие клавиши", "Help & hotkeys"),
                )
                .clicked()
                {
                    self.open_settings(SettingsTab::Help);
                }
                if icon_button(
                    ui,
                    Icon::Home,
                    30.0,
                    self.show_start_menu,
                    p.muted,
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Главное меню", "Start menu"),
                )
                .clicked()
                {
                    self.show_start_menu = !self.show_start_menu;
                }
                if !is_mobile {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Локальная обработка файлов",
                            "Local file processing",
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                }
            });
        });
    }

    fn render_menu_bar(&mut self, ui: &mut egui::Ui, p: Palette, is_mobile: bool) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 36.0)).1;
        ui.painter().rect_filled(rect, 0.0, p.panel);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, p.line),
        );
        let lang = self.settings.language;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 0.0))));
        child.horizontal_centered(|ui| {
            ui.menu_button(RichText::new(tr(lang, "Файл", "File")).size(12.0), |ui| {
                if ui.button(tr(lang, "Главное меню…", "Start menu…")).clicked() {
                    self.show_start_menu = true;
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Новый проект…  Ctrl+N", "New project…  Ctrl+N")).clicked() {
                    self.request_action(PendingAction::NewProject);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Открыть…  Ctrl+O", "Open…  Ctrl+O")).clicked() {
                    self.request_action(PendingAction::OpenFile);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Сохранить .pixes  Ctrl+S", "Save .pixes  Ctrl+S")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.save_project_file(&ctx);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Экспорт…  Ctrl+E", "Export…  Ctrl+E")).clicked() {
                    self.modal = ModalDialog::Export;
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Настройки…  Ctrl+,", "Settings…  Ctrl+,")).clicked() {
                    self.open_settings(SettingsTab::General);
                    ui.close_menu();
                }
            });

            ui.menu_button(RichText::new(tr(lang, "Правка", "Edit")).size(12.0), |ui| {
                if ui
                    .add_enabled(
                        self.history.can_undo(),
                        egui::Button::new(tr(lang, "Отменить  Ctrl+Z", "Undo  Ctrl+Z")),
                    )
                    .clicked()
                {
                    self.undo();
                    ui.close_menu();
                }
                if ui
                    .add_enabled(
                        self.history.can_redo(),
                        egui::Button::new(tr(
                            lang,
                            "Повторить  Ctrl+Shift+Z",
                            "Redo  Ctrl+Shift+Z",
                        )),
                    )
                    .clicked()
                {
                    self.redo();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Копировать  Ctrl+C", "Copy  Ctrl+C")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.copy_selection(&ctx, false);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Вырезать  Ctrl+X", "Cut  Ctrl+X")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.copy_selection(&ctx, true);
                    ui.close_menu();
                }
                if ui
                    .add_enabled(
                        self.clipboard.is_some(),
                        egui::Button::new(tr(lang, "Вставить  Ctrl+V", "Paste  Ctrl+V")),
                    )
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.paste_clipboard(&ctx);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Выделить всё  Ctrl+A", "Select all  Ctrl+A")).clicked() {
                    let len = (self.document.width * self.document.height) as usize;
                    self.selection = Some(vec![1; len]);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Снять выделение  Esc", "Deselect  Esc")).clicked() {
                    self.selection = None;
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Очистить  Del", "Clear  Del")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.clear_selection(&ctx);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Цветокоррекция…", "Color adjust…")).clicked() {
                    self.adjust_brightness = 0;
                    self.adjust_contrast = 0;
                    self.modal = ModalDialog::Adjust;
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Применить палитру к слою", "Apply palette to layer")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.apply_palette_to_layer(&ctx);
                    ui.close_menu();
                }
            });

            ui.menu_button(RichText::new(tr(lang, "Холст", "Canvas")).size(12.0), |ui| {
                if ui.button(tr(lang, "Размер холста…", "Canvas size…")).clicked() {
                    self.resize_w = self.document.width.to_string();
                    self.resize_h = self.document.height.to_string();
                    self.modal = ModalDialog::Resize;
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Повернуть на 90°", "Rotate 90°")).clicked() {
                    self.apply_canvas_transform(2);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Отразить по горизонтали", "Flip horizontal")).clicked() {
                    self.apply_canvas_transform(0);
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Отразить по вертикали", "Flip vertical")).clicked() {
                    self.apply_canvas_transform(1);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Сбросить фон просмотра", "Reset viewport background")).clicked() {
                    self.custom_board_bg = None;
                    ui.close_menu();
                }
            });

            ui.menu_button(RichText::new(tr(lang, "Вид", "View")).size(12.0), |ui| {
                if ui.checkbox(&mut self.show_grid, tr(lang, "Пиксельная сетка", "Pixel grid")).clicked() {
                    ui.close_menu();
                }
                if ui.checkbox(&mut self.onion_skin, tr(lang, "Калька кадров", "Onion skin")).clicked() {
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Вписать холст  F", "Fit canvas  F")).clicked() {
                    self.fit_requested = true;
                    ui.close_menu();
                }
                if ui.button(tr(lang, "Сменить тему", "Toggle theme")).clicked() {
                    let ctx = ui.ctx().clone();
                    self.toggle_theme(&ctx);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(tr(lang, "Настройки…", "Settings…")).clicked() {
                    self.open_settings(SettingsTab::Appearance);
                    ui.close_menu();
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let export_btn = egui::Button::new(
                    RichText::new(tr(lang, "Экспорт", "Export")).size(11.0).color(p.on_green),
                )
                .fill(p.green)
                .corner_radius(CornerRadius::ZERO);
                if ui.add(export_btn).clicked() {
                    self.modal = ModalDialog::Export;
                }
                if !is_mobile {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(tr(lang, "Сохранить", "Save")).size(11.0))
                                .corner_radius(CornerRadius::ZERO),
                        )
                        .clicked()
                    {
                        let ctx = ui.ctx().clone();
                        self.save_project_file(&ctx);
                    }
                }
                if icon_button(
                    ui,
                    Icon::Redo,
                    28.0,
                    false,
                    if self.history.can_redo() { p.ink } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Повторить · Ctrl+Shift+Z", "Redo · Ctrl+Shift+Z"),
                )
                .clicked()
                {
                    self.redo();
                }
                if icon_button(
                    ui,
                    Icon::Undo,
                    28.0,
                    false,
                    if self.history.can_undo() { p.ink } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    tr(lang, "Отменить · Ctrl+Z", "Undo · Ctrl+Z"),
                )
                .clicked()
                {
                    self.undo();
                }
            });
        });
    }

    fn render_document_bar(&mut self, ui: &mut egui::Ui, p: Palette) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 34.0)).1;
        ui.painter().rect_filled(rect, 0.0, p.paper);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, p.line),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        child.horizontal_centered(|ui| {
            let tab_res = EguiFrame::NONE
                .fill(p.panel)
                .stroke(Stroke::new(1.0_f32, p.line))
                .inner_margin(egui::Margin::symmetric(14, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                        draw_icon(ui.painter(), r, Icon::Image, p.green);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(&self.document.name).size(12.0).color(p.ink),
                                )
                                .frame(false),
                            )
                            .on_hover_text("Переименовать проект")
                            .clicked()
                        {
                            self.rename_buf = self.document.name.clone();
                            self.modal = ModalDialog::Rename;
                        }
                        ui.label(RichText::new(".pixes").size(12.0).color(p.muted));
                        if self.dirty {
                            EguiFrame::NONE
                                .fill(p.wash)
                                .stroke(Stroke::new(1.0_f32, p.warn))
                                .inner_margin(egui::Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(tr(
                                            self.settings.language,
                                            "не сохранён",
                                            "unsaved",
                                        ))
                                        .size(9.0)
                                        .color(p.warn),
                                    );
                                });
                        }
                    });
                });
            let tab_rect = tab_res.response.rect;
            ui.painter().line_segment(
                [tab_rect.left_bottom(), tab_rect.right_bottom()],
                Stroke::new(2.0_f32, p.green),
            );

            ui.label(
                RichText::new(format!("{} × {} px", self.document.width, self.document.height))
                    .monospace()
                    .size(10.0)
                    .color(p.muted),
            );
            if icon_button(
                ui,
                Icon::Plus,
                28.0,
                false,
                p.muted,
                p.wash,
                p.green,
                p.wash,
                tr(self.settings.language, "Новый проект", "New project"),
            )
            .clicked()
            {
                self.request_action(PendingAction::NewProject);
            }
        });
    }

    fn render_tool_rail(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("ИНСТР.").monospace().size(8.0).color(p.muted));
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            ui.add_space(7.0);
            for (idx, &tool) in Tool::ALL.iter().enumerate() {
                if idx % 2 == 0 && idx > 0 {
                    ui.end_row();
                    ui.add_space(7.0);
                }
                let active = self.tool == tool;
                let key_hint = self.settings.hotkeys.get(tool.hotkey_action());
                let label = tool.label(self.settings.language);
                let tip = if key_hint.is_empty() {
                    label.to_string()
                } else {
                    format!("{label} ({key_hint})")
                };
                let color = if active { p.green } else { p.muted };
                if icon_button(ui, tool.icon(), 34.0, active, color, p.wash, p.green, p.wash, &tip)
                    .clicked()
                {
                    self.tool = tool;
                }
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            ui.add_space(10.0);
            if icon_button(
                ui,
                Icon::Mirror,
                30.0,
                self.mirror_x,
                if self.mirror_x { p.green } else { p.muted },
                p.wash,
                p.green,
                p.wash,
                "Симметрия по X",
            )
            .clicked()
            {
                self.mirror_x = !self.mirror_x;
            }
            if icon_button(
                ui,
                Icon::Tile,
                30.0,
                self.wrap,
                if self.wrap { p.green } else { p.muted },
                p.wash,
                p.green,
                p.wash,
                "Повтор текстуры (тайлинг)",
            )
            .clicked()
            {
                self.wrap = !self.wrap;
            }
        });

        ui.add_space(12.0);
        // Foreground / Background color pair
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(58.0, 56.0), Sense::hover());
            let bg_rect = Rect::from_min_size(rect.min + Vec2::new(22.0, 14.0), Vec2::splat(26.0));
            let fg_rect = Rect::from_min_size(rect.min + Vec2::new(8.0, 2.0), Vec2::splat(26.0));

            let bg_c = Color32::from_rgba_unmultiplied(
                self.background[0],
                self.background[1],
                self.background[2],
                255,
            );
            let fg_c = Color32::from_rgba_unmultiplied(
                self.foreground[0],
                self.foreground[1],
                self.foreground[2],
                255,
            );

            ui.painter().rect_filled(bg_rect, 0.0, bg_c);
            ui.painter()
                .rect_stroke(bg_rect, 0.0, Stroke::new(1.0_f32, p.line), egui::StrokeKind::Outside);
            ui.painter().rect_filled(fg_rect, 0.0, fg_c);
            ui.painter()
                .rect_stroke(fg_rect, 0.0, Stroke::new(2.0_f32, p.panel), egui::StrokeKind::Outside);
            ui.painter()
                .rect_stroke(fg_rect, 0.0, Stroke::new(1.0_f32, p.line), egui::StrokeKind::Outside);

            let swap_rect = Rect::from_min_size(rect.max - Vec2::splat(20.0), Vec2::splat(18.0));
            let swap_resp = ui.interact(swap_rect, ui.id().with("swap_fg_bg"), Sense::click());
            draw_icon(ui.painter(), swap_rect.shrink(2.0), Icon::Swap, p.muted);
            if swap_resp.on_hover_text("Поменять цвета местами").clicked() {
                std::mem::swap(&mut self.foreground, &mut self.background);
            }
        });
    }

    fn render_tool_options(&mut self, ui: &mut egui::Ui, p: Palette, is_mobile: bool) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 40.0)).1;
        ui.painter().rect_filled(rect, 0.0, p.panel);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, p.line),
        );
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(10.0, 0.0))));
        child.horizontal_centered(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
            draw_icon(ui.painter(), ir, self.tool.icon(), p.green);
            ui.label(
                RichText::new(self.tool.label(self.settings.language))
                    .size(11.0)
                    .color(p.ink),
            );
            ui.separator();

            if !is_mobile {
                ui.label(RichText::new("Размер").size(10.0).color(p.muted));
                ui.add(
                    egui::DragValue::new(&mut self.brush_size)
                        .range(1..=64)
                        .suffix(" px"),
                );
                ui.label(RichText::new("Непрозр.").size(10.0).color(p.muted));
                ui.add(
                    egui::DragValue::new(&mut self.brush_opacity)
                        .range(1..=100)
                        .suffix("%"),
                );
                if matches!(self.tool, Tool::Square | Tool::Circle) {
                    ui.checkbox(&mut self.filled_shape, "Заливка");
                } else if matches!(self.tool, Tool::Fill | Tool::Wand) {
                    ui.label(RichText::new("Допуск").size(10.0).color(p.muted));
                    ui.add(egui::DragValue::new(&mut self.fill_tolerance).range(0..=128));
                } else {
                    ui.checkbox(&mut self.brush_round, "Круглая");
                }
            } else {
                ui.add(egui::DragValue::new(&mut self.brush_size).range(1..=64).suffix("px"));
                ui.add(egui::DragValue::new(&mut self.brush_opacity).range(1..=100).suffix("%"));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(
                    ui,
                    Icon::Onion,
                    26.0,
                    self.onion_skin,
                    if self.onion_skin { p.green } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    "Калька соседних кадров",
                )
                .clicked()
                {
                    self.onion_skin = !self.onion_skin;
                }
                if icon_button(
                    ui,
                    Icon::Grid,
                    26.0,
                    self.show_grid,
                    if self.show_grid { p.green } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    "Пиксельная сетка",
                )
                .clicked()
                {
                    self.show_grid = !self.show_grid;
                }
            });
        });
    }

    fn render_viewport(&mut self, ui: &mut egui::Ui, p: Palette) {
        let avail = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(avail, Sense::click_and_drag());
        let rect = response.rect;
        let board_bg = self.custom_board_bg.unwrap_or(p.board);
        ui.painter().rect_filled(rect, 0.0, board_bg);

        // Fit canvas on request
        if self.fit_requested {
            let max_w = (rect.width() - 64.0).max(64.0);
            let max_h = (rect.height() - 64.0).max(64.0);
            let zx = max_w / self.document.width.max(1) as f32;
            let zy = max_h / self.document.height.max(1) as f32;
            self.zoom = zx.min(zy).clamp(0.5, 48.0);
            self.pan = Vec2::ZERO;
            self.fit_requested = false;
        }

        // Scroll wheel zoom
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                let factor = if scroll > 0.0 { 1.12 } else { 1.0 / 1.12 };
                self.zoom = (self.zoom * factor).clamp(0.5, 64.0);
            }
        }

        let art_w = self.document.width as f32 * self.zoom;
        let art_h = self.document.height as f32 * self.zoom;
        let art_center = rect.center() + self.pan;
        let art_rect = Rect::from_center_size(art_center, Vec2::new(art_w, art_h));

        // Checkerboard background inside art_rect (clipped)
        let clipped = ui.painter().with_clip_rect(rect);
        clipped.rect_filled(art_rect, 0.0, p.panel);
        let cell = 8.0_f32.max((self.zoom * 2.0).min(16.0));
        let cols = (art_w / cell).ceil() as i32;
        let rows = (art_h / cell).ceil() as i32;
        if cols * rows <= 4096 {
            for r in 0..rows {
                for c in 0..cols {
                    if (r + c) % 2 == 0 {
                        let cell_rect = Rect::from_min_max(
                            Pos2::new(art_rect.left() + c as f32 * cell, art_rect.top() + r as f32 * cell),
                            Pos2::new(
                                (art_rect.left() + (c + 1) as f32 * cell).min(art_rect.right()),
                                (art_rect.top() + (r + 1) as f32 * cell).min(art_rect.bottom()),
                            ),
                        );
                        clipped.rect_filled(cell_rect, 0.0, p.checker);
                    }
                }
            }
        }

        // Onion skin (previous frame)
        if self.onion_skin && self.selected_frame > 0 {
            if let Some(Some(prev_tex)) = self.frame_thumbs.get(self.selected_frame - 1) {
                clipped.image(
                    prev_tex.id(),
                    art_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha(90),
                );
            }
        }

        // Main artwork texture
        if let Some(ref tex) = self.canvas_tex {
            clipped.image(
                tex.id(),
                art_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Pixel grid when zoomed in enough
        if self.show_grid && self.zoom >= 4.0 {
            let grid_color = Color32::from_rgba_unmultiplied(0x20, 0x2c, 0x30, 50);
            for x in 1..self.document.width {
                let px = art_rect.left() + x as f32 * self.zoom;
                clipped.line_segment(
                    [Pos2::new(px, art_rect.top()), Pos2::new(px, art_rect.bottom())],
                    Stroke::new(1.0_f32, grid_color),
                );
            }
            for y in 1..self.document.height {
                let py = art_rect.top() + y as f32 * self.zoom;
                clipped.line_segment(
                    [Pos2::new(art_rect.left(), py), Pos2::new(art_rect.right(), py)],
                    Stroke::new(1.0_f32, grid_color),
                );
            }
        }

        // Selection overlay
        if let Some(ref mask) = self.selection {
            let w = self.document.width as usize;
            let sel_fill = Color32::from_rgba_unmultiplied(
                p.green.r(),
                p.green.g(),
                p.green.b(),
                50,
            );
            for (idx, &hit) in mask.iter().enumerate() {
                if hit != 0 {
                    let px = (idx % w) as f32;
                    let py = (idx / w) as f32;
                    let pr = Rect::from_min_size(
                        Pos2::new(art_rect.left() + px * self.zoom, art_rect.top() + py * self.zoom),
                        Vec2::splat(self.zoom),
                    );
                    clipped.rect_filled(pr, 0.0, sel_fill);
                }
            }
        }

        // Artboard border + corner marks
        clipped.rect_stroke(
            art_rect,
            0.0,
            Stroke::new(1.0_f32, p.board_mark),
            egui::StrokeKind::Outside,
        );

        // Workspace label
        clipped.text(
            rect.left_top() + Vec2::new(16.0, 12.0),
            egui::Align2::LEFT_TOP,
            format!(
                "{} / {} × {}",
                self.document.name.to_uppercase(),
                self.document.width,
                self.document.height
            ),
            egui::FontId::monospace(9.0),
            p.muted,
        );

        // Pointer interaction on canvas
        self.handle_canvas_pointer(ui, &response, art_rect);

        // Hover pixel highlight
        if let Some((hx, hy)) = self.hover_pixel {
            let pr = Rect::from_min_size(
                Pos2::new(
                    art_rect.left() + hx as f32 * self.zoom,
                    art_rect.top() + hy as f32 * self.zoom,
                ),
                Vec2::splat(self.zoom),
            );
            clipped.rect_stroke(pr, 0.0, Stroke::new(1.0_f32, p.green), egui::StrokeKind::Inside);
        }

        // Zoom controls bottom-right
        let zoom_rect = Rect::from_min_size(
            rect.right_bottom() - Vec2::new(162.0, 42.0),
            Vec2::new(148.0, 30.0),
        );
        ui.painter().rect_filled(zoom_rect, 0.0, p.panel);
        ui.painter()
            .rect_stroke(zoom_rect, 0.0, Stroke::new(1.0_f32, p.line), egui::StrokeKind::Inside);
        let mut zui = ui.new_child(egui::UiBuilder::new().max_rect(zoom_rect.shrink(2.0)));
        zui.horizontal_centered(|ui| {
            if icon_button(ui, Icon::Minus, 24.0, false, p.muted, p.wash, p.green, p.wash, "Уменьшить").clicked() {
                self.zoom = (self.zoom / 1.25).clamp(0.5, 64.0);
            }
            let pct = format!("{}%", (self.zoom * 100.0).round() as i32);
            if ui
                .add(egui::Button::new(RichText::new(pct).monospace().size(10.0)).frame(false))
                .on_hover_text("Вписать холст (F)")
                .clicked()
            {
                self.fit_requested = true;
            }
            if icon_button(ui, Icon::Plus, 24.0, false, p.muted, p.wash, p.green, p.wash, "Увеличить").clicked() {
                self.zoom = (self.zoom * 1.25).clamp(0.5, 64.0);
            }
            if icon_button(ui, Icon::Fit, 24.0, false, p.muted, p.wash, p.green, p.wash, "Вписать · F").clicked() {
                self.fit_requested = true;
            }
        });
    }

    fn handle_canvas_pointer(&mut self, ui: &egui::Ui, response: &egui::Response, art_rect: Rect) {
        let pointer_pos = response.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.hover_pos()));
        self.hover_pixel = pointer_pos.and_then(|pos| {
            if !art_rect.contains(pos) {
                return None;
            }
            let px = ((pos.x - art_rect.left()) / self.zoom).floor() as i32;
            let py = ((pos.y - art_rect.top()) / self.zoom).floor() as i32;
            if px >= 0 && py >= 0 && px < self.document.width as i32 && py < self.document.height as i32 {
                Some((px, py))
            } else {
                None
            }
        });

        let middle_drag = ui.input(|i| i.pointer.middle_down());
        if (self.tool == Tool::Hand || middle_drag) && response.dragged() {
            self.pan += response.drag_delta();
            return;
        }

        let Some(pos) = response.interact_pointer_pos() else {
            if self.stroke.is_some() && !ui.input(|i| i.pointer.primary_down()) {
                self.commit_stroke();
            }
            return;
        };

        let px = ((pos.x - art_rect.left()) / self.zoom).floor() as i32;
        let py = ((pos.y - art_rect.top()) / self.zoom).floor() as i32;

        if response.drag_started() || response.clicked() {
            match self.tool {
                Tool::Eyedropper => {
                    if px >= 0 && py >= 0 && px < self.document.width as i32 && py < self.document.height as i32 {
                        let comp = composite_frame(&self.document, self.selected_frame);
                        let idx = ((py as u32 * self.document.width + px as u32) * 4) as usize;
                        if idx + 4 <= comp.len() && comp[idx + 3] > 0 {
                            self.foreground = [comp[idx], comp[idx + 1], comp[idx + 2], 255];
                        }
                    }
                    return;
                }
                Tool::Text => {
                    if px >= 0 && py >= 0 && px < self.document.width as i32 && py < self.document.height as i32 {
                        self.modal = ModalDialog::TextPrompt { x: px, y: py };
                    }
                    return;
                }
                Tool::Wand => {
                    if px >= 0 && py >= 0 && px < self.document.width as i32 && py < self.document.height as i32 {
                        if let Some(cel) = self
                            .document
                            .frames
                            .get(self.selected_frame)
                            .and_then(|f| f.cels.get(self.selected_layer))
                        {
                            let mask = flood_mask(
                                cel,
                                self.document.width,
                                self.document.height,
                                px,
                                py,
                                self.fill_tolerance,
                            );
                            self.selection = Some(mask);
                        }
                    }
                    return;
                }
                _ => {}
            }
        }

        if !self.can_edit_active_layer(ui.ctx()) && self.tool != Tool::Select {
            return;
        }

        if response.drag_started() || (response.clicked() && self.stroke.is_none()) {
            let Some(cel) = self
                .document
                .frames
                .get(self.selected_frame)
                .and_then(|f| f.cels.get(self.selected_layer))
                .cloned()
            else {
                return;
            };
            let mut session = StrokeSession {
                before_doc: self.document.clone(),
                working_cel: cel,
                start_x: px,
                start_y: py,
                last_x: px,
                last_y: py,
            };
            let opts = self.brush_options();
            let w = self.document.width;
            let h = self.document.height;
            let sel = self.selection.as_deref();
            match self.tool {
                Tool::Pencil | Tool::Eraser | Tool::Dither => {
                    let mut raster = Raster::new(&mut session.working_cel, w, h, &opts, sel);
                    raster.dab(px, py);
                }
                Tool::Fill => {
                    let mut raster = Raster::new(&mut session.working_cel, w, h, &opts, sel);
                    raster.fill(px, py, self.fill_tolerance);
                }
                Tool::Select => {
                    self.selection = Some(rectangle_mask(w, h, px, py, px, py));
                }
                _ => {}
            }
            self.stroke = Some(session);
            self.canvas_dirty = true;
            if response.clicked() {
                self.commit_stroke();
            }
        } else if response.dragged() {
            let opts = self.brush_options();
            let w = self.document.width;
            let h = self.document.height;
            let sel = self.selection.clone();
            if let Some(ref mut session) = self.stroke {
                match self.tool {
                    Tool::Pencil | Tool::Eraser | Tool::Dither => {
                        let mut raster = Raster::new(&mut session.working_cel, w, h, &opts, sel.as_deref());
                        raster.line(session.last_x, session.last_y, px, py);
                        session.last_x = px;
                        session.last_y = py;
                    }
                    Tool::Line | Tool::Square | Tool::Circle | Tool::Gradient => {
                        session.working_cel = session.before_doc.frames[self.selected_frame].cels
                            [self.selected_layer]
                            .clone();
                        let mut raster = Raster::new(&mut session.working_cel, w, h, &opts, sel.as_deref());
                        match self.tool {
                            Tool::Line => raster.line(session.start_x, session.start_y, px, py),
                            Tool::Square => raster.rectangle(session.start_x, session.start_y, px, py),
                            Tool::Circle => raster.ellipse(session.start_x, session.start_y, px, py),
                            Tool::Gradient => raster.gradient(session.start_x, session.start_y, px, py),
                            _ => {}
                        }
                    }
                    Tool::Select => {
                        self.selection = Some(rectangle_mask(
                            w,
                            h,
                            session.start_x,
                            session.start_y,
                            px,
                            py,
                        ));
                    }
                    Tool::Move => {
                        let dx = px - session.start_x;
                        let dy = py - session.start_y;
                        let orig = &session.before_doc.frames[self.selected_frame].cels
                            [self.selected_layer];
                        let (moved, _) = translate_cel(orig, w, h, dx, dy, sel.as_deref());
                        session.working_cel = moved;
                    }
                    _ => {}
                }
                self.canvas_dirty = true;
            }
        } else if response.drag_stopped() {
            self.commit_stroke();
        }
    }

    fn commit_stroke(&mut self) {
        let Some(session) = self.stroke.take() else {
            return;
        };
        if self.tool == Tool::Select {
            return;
        }
        if let Some(cel) = self
            .document
            .frames
            .get_mut(self.selected_frame)
            .and_then(|f| f.cels.get_mut(self.selected_layer))
        {
            if *cel != session.working_cel {
                self.history.push(session.before_doc);
                *cel = session.working_cel;
                self.mark_changed();
            }
        }
    }

    fn render_palette_panel(&mut self, ui: &mut egui::Ui, p: Palette) {
        EguiFrame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    draw_icon(ui.painter(), r, Icon::Palette, p.muted);
                    ui.label(RichText::new("Палитра").size(11.0).strong());
                    ui.label(
                        RichText::new(format!("{}", self.document.palette.len()))
                            .monospace()
                            .size(9.0)
                            .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            Icon::Plus,
                            24.0,
                            false,
                            p.muted,
                            p.wash,
                            p.green,
                            p.wash,
                            "Добавить текущий цвет в палитру",
                        )
                        .clicked()
                        {
                            let hex = format_hex([
                                self.foreground[0],
                                self.foreground[1],
                                self.foreground[2],
                            ]);
                            if !self.document.palette.contains(&hex)
                                && self.document.palette.len() < 256
                            {
                                self.history.push(self.document.clone());
                                self.document.palette.push(hex);
                            }
                        }
                    });
                });

                ui.add_space(4.0);
                // Preset selector + import/export
                ui.horizontal(|ui| {
                    let preset_name = BUILTIN_PALETTES[self.palette_preset_idx].0;
                    egui::ComboBox::from_id_salt("palette_preset")
                        .selected_text(RichText::new(preset_name).size(11.0))
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for (idx, (name, colors)) in BUILTIN_PALETTES.iter().enumerate() {
                                if ui.selectable_label(self.palette_preset_idx == idx, *name).clicked() {
                                    self.palette_preset_idx = idx;
                                    self.history.push(self.document.clone());
                                    self.document.palette =
                                        colors.iter().map(|s| s.to_string()).collect();
                                }
                            }
                            ui.separator();
                            if ui.button("Извлечь из кадра").clicked() {
                                let comp = composite_frame(&self.document, self.selected_frame);
                                let extracted = extract_palette(&comp);
                                if !extracted.is_empty() {
                                    self.history.push(self.document.clone());
                                    self.document.palette = extracted;
                                }
                            }
                            if ui.button("Импорт PAL/GPL…").clicked() {
                                self.inbox_purpose = InboxPurpose::Palette;
                                open_file_async(self.inbox.clone(), ".pal,.gpl,.txt,.hex");
                            }
                            if ui.button("Экспорт JASC PAL").clicked() {
                                let text = export_jasc_pal(&self.document);
                                let _ = save_file(&format!("{}.pal", self.document.name), text.as_bytes());
                            }
                        });
                });

                ui.add_space(6.0);
                // Swatches 8 per row
                let swatches = self.document.palette.clone();
                let fg_hex = format_hex([self.foreground[0], self.foreground[1], self.foreground[2]]);
                for row in swatches.chunks(8) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
                        for hex in row {
                            let rgba = parse_hex(hex);
                            let c = Color32::from_rgb(rgba[0], rgba[1], rgba[2]);
                            let selected = *hex == fg_hex;
                            let (sr, resp) = ui.allocate_exact_size(Vec2::new(26.0, 22.0), Sense::click());
                            ui.painter().rect_filled(sr, 0.0, c);
                            if selected {
                                ui.painter().rect_stroke(
                                    sr,
                                    0.0,
                                    Stroke::new(1.5_f32, p.ink),
                                    egui::StrokeKind::Outside,
                                );
                                let dot = Rect::from_center_size(sr.center(), Vec2::splat(5.0));
                                ui.painter().rect_filled(dot, 0.0, Color32::WHITE);
                            } else if resp.hovered() {
                                ui.painter().rect_stroke(
                                    sr,
                                    0.0,
                                    Stroke::new(1.0_f32, p.ink),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if resp.on_hover_text(hex).clicked() {
                                self.foreground = rgba;
                            }
                        }
                    });
                    ui.add_space(2.0);
                }

                ui.add_space(6.0);
                // Color picker + HEX
                ui.horizontal(|ui| {
                    let mut c = Color32::from_rgba_unmultiplied(
                        self.foreground[0],
                        self.foreground[1],
                        self.foreground[2],
                        self.foreground[3],
                    );
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        self.foreground = [c.r(), c.g(), c.b(), c.a()];
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new("ОСНОВНОЙ ЦВЕТ").monospace().size(8.0).color(p.muted));
                        ui.label(
                            RichText::new(
                                format_hex([self.foreground[0], self.foreground[1], self.foreground[2]])
                                    .to_uppercase(),
                            )
                            .monospace()
                            .size(11.0),
                        );
                    });
                });
            });
        ui.separator();
    }

    fn render_navigator_panel(&mut self, ui: &mut egui::Ui, p: Palette) {
        EguiFrame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    draw_icon(ui.painter(), r, Icon::Image, p.muted);
                    ui.label(RichText::new("Навигатор").size(11.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("1:1").monospace().size(9.0).color(p.muted));
                    });
                });
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if let Some(ref tex) = self.canvas_tex {
                        let aspect = self.document.width as f32 / self.document.height.max(1) as f32;
                        let size = if aspect >= 1.0 {
                            Vec2::new(96.0, (96.0 / aspect).max(16.0))
                        } else {
                            Vec2::new((96.0 * aspect).max(16.0), 96.0)
                        };
                        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                        ui.painter().rect_filled(rect, 0.0, p.checker);
                        ui.painter().image(
                            tex.id(),
                            rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.painter().rect_stroke(
                            rect,
                            0.0,
                            Stroke::new(1.0_f32, p.line),
                            egui::StrokeKind::Outside,
                        );
                    }
                    ui.label(
                        RichText::new(format!("{} × {} px", self.document.width, self.document.height))
                            .monospace()
                            .size(9.0)
                            .color(p.muted),
                    );
                });
            });
        ui.separator();
    }

    fn render_layers_panel(&mut self, ui: &mut egui::Ui, p: Palette) {
        EguiFrame::NONE
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    draw_icon(ui.painter(), r, Icon::Layers, p.muted);
                    ui.label(RichText::new("Слои").size(11.0).strong());
                    ui.label(
                        RichText::new(format!("{}", self.document.layers.len()))
                            .monospace()
                            .size(9.0)
                            .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Plus, 24.0, false, p.muted, p.wash, p.green, p.wash, "Добавить слой").clicked() {
                            if let Err(err) = self.document.add_layer(self.selected_layer, false) {
                                let ctx = ui.ctx().clone();
                                self.show_toast(&ctx, err);
                            } else {
                                self.mark_changed();
                            }
                        }
                    });
                });

                ui.add_space(4.0);
                // Active layer blend + opacity
                if let Some(layer) = self.document.layers.get(self.selected_layer).cloned() {
                    ui.horizontal(|ui| {
                        let mut blend = layer.blend;
                        egui::ComboBox::from_id_salt("layer_blend")
                            .selected_text(RichText::new(blend_label(blend, self.settings.language)).size(10.0))
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                for mode in BlendMode::ALL {
                                    if ui
                                        .selectable_value(
                                            &mut blend,
                                            mode,
                                            blend_label(mode, self.settings.language),
                                        )
                                        .clicked()
                                    {
                                        self.document.layers[self.selected_layer].blend = mode;
                                        self.mark_changed();
                                    }
                                }
                            });
                        let mut op = (layer.opacity * 100.0).round() as u32;
                        if ui
                            .add(egui::DragValue::new(&mut op).range(0..=100).suffix("%"))
                            .changed()
                        {
                            self.document.layers[self.selected_layer].opacity = op as f32 / 100.0;
                            self.mark_changed();
                        }
                    });
                }

                ui.add_space(6.0);
                let layer_count = self.document.layers.len();
                for idx in 0..layer_count {
                    let active = idx == self.selected_layer;
                    let (layer_visible, layer_locked, layer_name) = {
                        let l = &self.document.layers[idx];
                        (l.visible, l.locked, l.name.clone())
                    };
                    let row_bg = if active { p.wash } else { Color32::TRANSPARENT };
                    let row_stroke = if active {
                        Stroke::new(1.0_f32, p.green)
                    } else {
                        Stroke::new(1.0_f32, p.line)
                    };
                    EguiFrame::NONE
                        .fill(row_bg)
                        .stroke(row_stroke)
                        .inner_margin(egui::Margin::symmetric(6, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let vis_icon = if layer_visible { Icon::Eye } else { Icon::EyeOff };
                                if icon_button(ui, vis_icon, 22.0, false, p.muted, p.wash, p.green, p.wash, "Видимость").clicked() {
                                    self.document.layers[idx].visible = !self.document.layers[idx].visible;
                                    self.mark_changed();
                                }
                                let lock_icon = if layer_locked { Icon::Lock } else { Icon::Unlock };
                                if icon_button(ui, lock_icon, 22.0, false, p.muted, p.wash, p.green, p.wash, "Блокировка").clicked() {
                                    self.document.layers[idx].locked = !self.document.layers[idx].locked;
                                }
                                let label = RichText::new(&layer_name)
                                    .size(11.0)
                                    .color(if active { p.green } else { p.ink });
                                if ui.add(egui::Button::new(label).frame(false)).clicked() {
                                    self.selected_layer = idx;
                                }
                            });
                        });
                    ui.add_space(2.0);
                }

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if icon_button(ui, Icon::Duplicate, 26.0, false, p.muted, p.wash, p.green, p.wash, "Дублировать слой").clicked() {
                        self.history.push(self.document.clone());
                        if let Err(err) = self.document.add_layer(self.selected_layer, true) {
                            let ctx = ui.ctx().clone();
                            self.show_toast(&ctx, err);
                        } else {
                            self.mark_changed();
                        }
                    }
                    if icon_button(ui, Icon::Trash, 26.0, false, p.muted, p.wash, p.green, p.wash, "Удалить слой").clicked() {
                        self.history.push(self.document.clone());
                        if let Err(err) = self.document.delete_layer(self.selected_layer) {
                            let ctx = ui.ctx().clone();
                            self.show_toast(&ctx, err);
                        } else {
                            self.clamp_indices();
                            self.mark_changed();
                        }
                    }
                    if icon_button(ui, Icon::Up, 26.0, false, p.muted, p.wash, p.green, p.wash, "Слой выше").clicked()
                        && self.selected_layer > 0
                    {
                        self.history.push(self.document.clone());
                        self.document.move_layer(self.selected_layer, self.selected_layer - 1);
                        self.selected_layer -= 1;
                        self.mark_changed();
                    }
                    if icon_button(ui, Icon::Down, 26.0, false, p.muted, p.wash, p.green, p.wash, "Слой ниже").clicked()
                        && self.selected_layer + 1 < self.document.layers.len()
                    {
                        self.history.push(self.document.clone());
                        self.document.move_layer(self.selected_layer, self.selected_layer + 1);
                        self.selected_layer += 1;
                        self.mark_changed();
                    }
                });
            });
    }

    fn render_timeline_panel(&mut self, ui: &mut egui::Ui, p: Palette) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            draw_icon(ui.painter(), r, Icon::Frame, p.muted);
            ui.label(RichText::new("Анимация").size(11.0).strong());
            ui.label(
                RichText::new(format!("{} кадр.", self.document.frames.len()))
                    .monospace()
                    .size(9.0)
                    .color(p.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                if icon_button(ui, Icon::Plus, 24.0, false, p.muted, p.wash, p.green, p.wash, "Добавить кадр").clicked() {
                    self.history.push(self.document.clone());
                    if let Err(err) = self.document.add_frame(self.selected_frame, false) {
                        let ctx = ui.ctx().clone();
                        self.show_toast(&ctx, err);
                    } else {
                        self.selected_frame += 1;
                        self.mark_changed();
                    }
                }
                if icon_button(ui, Icon::Duplicate, 24.0, false, p.muted, p.wash, p.green, p.wash, "Дублировать кадр").clicked() {
                    self.history.push(self.document.clone());
                    if let Err(err) = self.document.add_frame(self.selected_frame, true) {
                        let ctx = ui.ctx().clone();
                        self.show_toast(&ctx, err);
                    } else {
                        self.selected_frame += 1;
                        self.mark_changed();
                    }
                }
                if icon_button(ui, Icon::Trash, 24.0, false, p.muted, p.wash, p.green, p.wash, "Удалить кадр").clicked() {
                    self.history.push(self.document.clone());
                    if let Err(err) = self.document.delete_frame(self.selected_frame) {
                        let ctx = ui.ctx().clone();
                        self.show_toast(&ctx, err);
                    } else {
                        self.clamp_indices();
                        self.mark_changed();
                    }
                }
                if icon_button(ui, Icon::Settings, 24.0, false, p.muted, p.wash, p.green, p.wash, "Длительность кадра").clicked() {
                    self.frame_duration_buf = self.document.frames[self.selected_frame].duration_ms.to_string();
                    self.modal = ModalDialog::FrameSettings;
                }
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if icon_button(ui, Icon::First, 26.0, false, p.muted, p.wash, p.green, p.wash, "Первый кадр").clicked() {
                        self.selected_frame = 0;
                        self.canvas_dirty = true;
                    }
                    let play_icon = if self.playing { Icon::Pause } else { Icon::Play };
                    if icon_button(
                        ui,
                        play_icon,
                        28.0,
                        self.playing,
                        if self.playing { p.green } else { p.ink },
                        p.wash,
                        p.green,
                        p.wash,
                        "Воспроизвести (Пробел)",
                    )
                    .clicked()
                    {
                        self.playing = !self.playing;
                    }
                    if icon_button(ui, Icon::Last, 26.0, false, p.muted, p.wash, p.green, p.wash, "Последний кадр").clicked() {
                        self.selected_frame = self.document.frames.len().saturating_sub(1);
                        self.canvas_dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut self.fps).range(1..=30).suffix(" FPS"));
                });
            });

            ui.separator();
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for idx in 0..self.document.frames.len() {
                        let active = idx == self.selected_frame;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(60.0), Sense::click());
                        ui.painter().rect_filled(rect, 0.0, p.checker);
                        if let Some(Some(tex)) = self.frame_thumbs.get(idx) {
                            ui.painter().image(
                                tex.id(),
                                rect.shrink(2.0),
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        ui.painter().rect_stroke(
                            rect,
                            0.0,
                            Stroke::new(if active { 2.0 } else { 1.0_f32 }, if active { p.green } else { p.line }),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            rect.left_top() + Vec2::new(4.0, 2.0),
                            egui::Align2::LEFT_TOP,
                            format!("{}", idx + 1),
                            egui::FontId::monospace(9.0),
                            if active { p.green } else { p.muted },
                        );
                        if resp.clicked() {
                            self.selected_frame = idx;
                            self.canvas_dirty = true;
                        }
                    }
                });
            });
        });
    }

    fn render_status_bar(&self, ui: &mut egui::Ui, p: Palette) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 24.0)).1;
        ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, p.line));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(12.0, 0.0))));
        child.horizontal_centered(|ui| {
            let coords = self
                .hover_pixel
                .map(|(x, y)| format!("{x}, {y}"))
                .unwrap_or_else(|| "—".to_string());
            let lang = self.settings.language;
            let state_label = if self.dirty {
                tr(lang, "Не сохранён", "Unsaved")
            } else {
                tr(lang, "Готово", "Ready")
            };
            let state_color = if self.dirty { p.warn } else { p.muted };
            ui.label(
                RichText::new(format!(
                    "{state_label}  /  {}  /  {coords}",
                    self.tool.label(lang)
                ))
                .size(10.0)
                .color(state_color),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} × {} px  RGBA",
                        self.document.width, self.document.height
                    ))
                    .monospace()
                    .size(10.0)
                    .color(p.muted),
                );
            });
        });
    }

    fn render_mobile_tools_strip(&mut self, ui: &mut egui::Ui, p: Palette) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 42.0)).1;
        ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, p.line));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(6.0, 2.0))));
        egui::ScrollArea::horizontal().show(&mut child, |ui| {
            ui.horizontal(|ui| {
                for &tool in &Tool::ALL {
                    let active = self.tool == tool;
                    if icon_button(
                        ui,
                        tool.icon(),
                        34.0,
                        active,
                        if active { p.green } else { p.muted },
                        p.wash,
                        p.green,
                        p.wash,
                        tool.label_ru(),
                    )
                    .clicked()
                    {
                        self.tool = tool;
                        self.mobile_drawer = MobileDrawer::None;
                    }
                }
                if icon_button(
                    ui,
                    Icon::Mirror,
                    34.0,
                    self.mirror_x,
                    if self.mirror_x { p.green } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    "Симметрия X",
                )
                .clicked()
                {
                    self.mirror_x = !self.mirror_x;
                }
                if icon_button(
                    ui,
                    Icon::Tile,
                    34.0,
                    self.wrap,
                    if self.wrap { p.green } else { p.muted },
                    p.wash,
                    p.green,
                    p.wash,
                    "Повтор текстуры",
                )
                .clicked()
                {
                    self.wrap = !self.wrap;
                }
            });
        });
    }

    fn render_mobile_dock(&mut self, ui: &mut egui::Ui, p: Palette) {
        let rect = ui.allocate_space(Vec2::new(ui.available_width(), 44.0)).1;
        ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(1.0_f32, p.line));
        let col_w = rect.width() / 4.0;
        let lang = self.settings.language;
        let tabs = [
            (MobileDrawer::None, Icon::Pencil, tr(lang, "Холст", "Canvas")),
            (MobileDrawer::Palette, Icon::Palette, tr(lang, "Палитра", "Palette")),
            (MobileDrawer::Layers, Icon::Layers, tr(lang, "Слои", "Layers")),
            (MobileDrawer::Timeline, Icon::Frame, tr(lang, "Кадры", "Frames")),
        ];
        for (idx, (drawer, icon, label)) in tabs.into_iter().enumerate() {
            let tab_rect = Rect::from_min_size(
                Pos2::new(rect.left() + idx as f32 * col_w, rect.top()),
                Vec2::new(col_w, rect.height()),
            );
            let active = self.mobile_drawer == drawer;
            let resp = ui.interact(tab_rect, ui.id().with(("dock", idx)), Sense::click());
            if active {
                ui.painter().rect_filled(tab_rect, 0.0, p.wash);
            }
            let color = if active { p.green } else { p.muted };
            let ir = Rect::from_center_size(tab_rect.center() - Vec2::new(0.0, 6.0), Vec2::splat(16.0));
            draw_icon(ui.painter(), ir, icon, color);
            ui.painter().text(
                tab_rect.center() + Vec2::new(0.0, 11.0),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(10.0),
                color,
            );
            if resp.clicked() {
                self.mobile_drawer = drawer;
            }
        }
    }

    fn render_mobile_drawer(&mut self, ui: &mut egui::Ui, p: Palette) {
        EguiFrame::NONE
            .fill(p.panel)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, 28.0, false, p.muted, p.wash, p.green, p.wash, "Закрыть").clicked() {
                            self.mobile_drawer = MobileDrawer::None;
                        }
                    });
                });
                egui::ScrollArea::vertical().show(ui, |ui| match self.mobile_drawer {
                    MobileDrawer::Palette => self.render_palette_panel(ui, p),
                    MobileDrawer::Layers => self.render_layers_panel(ui, p),
                    MobileDrawer::Timeline => self.render_timeline_panel(ui, p),
                    MobileDrawer::None => {}
                });
            });
    }

    fn render_modals(&mut self, ctx: &Context, p: Palette) {
        if self.modal == ModalDialog::None {
            return;
        }
        let lang = self.settings.language;
        let mut close = false;
        let title = match &self.modal {
            ModalDialog::NewProject => tr(lang, "Новый проект", "New project"),
            ModalDialog::Rename => tr(lang, "Переименовать проект", "Rename project"),
            ModalDialog::Export => tr(lang, "Экспорт", "Export"),
            ModalDialog::Resize => tr(lang, "Размер холста", "Canvas size"),
            ModalDialog::Adjust => tr(lang, "Цветокоррекция", "Color adjust"),
            ModalDialog::FrameSettings => tr(lang, "Длительность кадра", "Frame duration"),
            ModalDialog::TextPrompt { .. } => tr(lang, "Пиксельный текст", "Pixel text"),
            ModalDialog::Settings => tr(lang, "Настройки", "Settings"),
            ModalDialog::UnsavedChanges => tr(lang, "Несохранённые изменения", "Unsaved changes"),
            ModalDialog::None => "",
        };

        let max_modal_w = (ctx.screen_rect().width() - 28.0).clamp(260.0, 620.0);
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                EguiFrame::window(&ctx.style())
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0_f32, p.line))
                    .shadow(egui::Shadow::NONE)
                    .corner_radius(CornerRadius::ZERO),
            )
            .show(ctx, |ui| {
                ui.set_max_width(max_modal_w);
                ui.set_min_width(max_modal_w.min(280.0));
                match self.modal.clone() {
                    ModalDialog::NewProject => {
                        ui.label(tr(lang, "Название:", "Name:"));
                        ui.text_edit_singleline(&mut self.new_name);
                        ui.horizontal(|ui| {
                            ui.label(tr(lang, "Ширина:", "Width:"));
                            ui.add(egui::TextEdit::singleline(&mut self.new_width).desired_width(60.0));
                            ui.label(tr(lang, "Высота:", "Height:"));
                            ui.add(egui::TextEdit::singleline(&mut self.new_height).desired_width(60.0));
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button(tr(lang, "Создать", "Create")).clicked() {
                                let w = self.new_width.trim().parse::<u32>().unwrap_or(self.settings.default_width);
                                let h = self.new_height.trim().parse::<u32>().unwrap_or(self.settings.default_height);
                                let pal = FOREST_PALETTE.iter().map(|s| s.to_string()).collect();
                                match PixelDocument::new(w, h, self.new_name.trim(), pal) {
                                    Ok(doc) => {
                                        self.history.clear();
                                        self.doc_id = Self::make_doc_id(&doc.name);
                                        self.document = doc;
                                        self.selected_layer = 0;
                                        self.selected_frame = 0;
                                        self.selection = None;
                                        self.dirty = false;
                                        self.fit_requested = true;
                                        self.canvas_dirty = true;
                                        self.thumbs_dirty = true;
                                        self.show_start_menu = false;
                                        self.sync_before_unload();
                                        self.record_current_recent("new");
                                        close = true;
                                    }
                                    Err(err) => self.show_toast(ctx, err),
                                }
                            }
                            if ui.button(tr(lang, "Отмена", "Cancel")).clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::Rename => {
                        ui.text_edit_singleline(&mut self.rename_buf);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Сохранить").clicked() {
                                let trimmed = self.rename_buf.trim();
                                if !trimmed.is_empty() {
                                    self.document.name = trimmed.chars().take(200).collect();
                                    self.dirty = true;
                                }
                                close = true;
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::Export => {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.export_format, ExportFormat::Png, "PNG");
                            ui.selectable_value(&mut self.export_format, ExportFormat::Jpeg, "JPEG");
                            ui.selectable_value(&mut self.export_format, ExportFormat::Gif, "GIF");
                            ui.selectable_value(&mut self.export_format, ExportFormat::Sheet, "Спрайт-лист");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Масштаб:");
                            ui.add(egui::DragValue::new(&mut self.export_scale).range(1..=16).suffix("x"));
                            if self.export_format == ExportFormat::Sheet {
                                ui.label("Столбцов:");
                                ui.add(egui::DragValue::new(&mut self.export_columns).range(1..=32));
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Скачать").clicked() {
                                let res: Result<bool, String> = match self.export_format {
                                    ExportFormat::Png => export_png(&self.document, self.selected_frame, self.export_scale)
                                        .and_then(|b| save_file(&format!("{}.png", self.document.name), &b)),
                                    ExportFormat::Jpeg => export_jpeg(&self.document, self.selected_frame, self.export_scale)
                                        .and_then(|b| save_file(&format!("{}.jpg", self.document.name), &b)),
                                    ExportFormat::Gif => export_gif(&self.document, self.export_scale)
                                        .and_then(|b| save_file(&format!("{}.gif", self.document.name), &b)),
                                    ExportFormat::Sheet => export_spritesheet(&self.document, self.export_scale, self.export_columns)
                                        .and_then(|(png, json)| {
                                            let saved = save_file(&format!("{}-sheet.png", self.document.name), &png)?;
                                            if saved {
                                                save_file(&format!("{}-sheet.json", self.document.name), json.as_bytes())?;
                                            }
                                            Ok(saved)
                                        }),
                                };
                                match res {
                                    Ok(true) => {
                                        self.show_toast(ctx, tr(lang, "Экспорт готов", "Export ready"));
                                        close = true;
                                    }
                                    Ok(false) => {}
                                    Err(err) => self.show_toast(ctx, err),
                                }
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::Resize => {
                        ui.horizontal(|ui| {
                            ui.label("Ширина:");
                            ui.add(egui::TextEdit::singleline(&mut self.resize_w).desired_width(60.0));
                            ui.label("Высота:");
                            ui.add(egui::TextEdit::singleline(&mut self.resize_h).desired_width(60.0));
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Применить").clicked() {
                                let nw = self.resize_w.trim().parse::<u32>().unwrap_or(self.document.width);
                                let nh = self.resize_h.trim().parse::<u32>().unwrap_or(self.document.height);
                                match check_budget(nw, nh, self.document.layers.len(), self.document.frames.len()) {
                                    Ok(()) => {
                                        self.history.push(self.document.clone());
                                        let ow = self.document.width;
                                        let oh = self.document.height;
                                        for frame in &mut self.document.frames {
                                            for cel in &mut frame.cels {
                                                *cel = resize_nearest(cel, ow, oh, nw, nh);
                                            }
                                        }
                                        self.document.width = nw;
                                        self.document.height = nh;
                                        self.selection = None;
                                        self.fit_requested = true;
                                        self.mark_changed();
                                        close = true;
                                    }
                                    Err(err) => self.show_toast(ctx, err),
                                }
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::Adjust => {
                        ui.horizontal(|ui| {
                            ui.label("Яркость:");
                            ui.add(egui::Slider::new(&mut self.adjust_brightness, -100..=100));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Контраст:");
                            ui.add(egui::Slider::new(&mut self.adjust_contrast, -100..=100));
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Применить").clicked() {
                                if self.can_edit_active_layer(ctx) {
                                    self.history.push(self.document.clone());
                                    if let Some(cel) = self
                                        .document
                                        .frames
                                        .get_mut(self.selected_frame)
                                        .and_then(|f| f.cels.get_mut(self.selected_layer))
                                    {
                                        apply_color_adjust(cel, self.adjust_brightness, self.adjust_contrast);
                                        self.mark_changed();
                                    }
                                }
                                close = true;
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::FrameSettings => {
                        ui.label("Длительность (мс):");
                        ui.text_edit_singleline(&mut self.frame_duration_buf);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Сохранить").clicked() {
                                if let Ok(ms) = self.frame_duration_buf.trim().parse::<u32>() {
                                    let clamped = ms.clamp(10, 60000);
                                    self.history.push(self.document.clone());
                                    self.document.frames[self.selected_frame].duration_ms = clamped;
                                    self.mark_changed();
                                }
                                close = true;
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::TextPrompt { x, y } => {
                        ui.label("Текст (пиксельный шрифт 5×7):");
                        ui.text_edit_singleline(&mut self.text_input_buf);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Нарисовать").clicked() {
                                let txt = self.text_input_buf.clone();
                                self.draw_pixel_text(x, y, &txt);
                                close = true;
                            }
                            if ui.button("Отмена").clicked() {
                                close = true;
                            }
                        });
                    }
                    ModalDialog::Settings => {
                        if self.render_settings_content(ui, ctx, p) {
                            close = true;
                        }
                    }
                    ModalDialog::UnsavedChanges => {
                        if self.render_unsaved_content(ui, ctx, p) {
                            close = true;
                        }
                    }
                    ModalDialog::None => {}
                }
            });

        if close {
            if self.modal == ModalDialog::Settings {
                self.capturing_hotkey = None;
            }
            if self.modal == ModalDialog::UnsavedChanges {
                self.pending_action = None;
            }
            self.modal = ModalDialog::None;
        }
    }

    fn render_start_menu(&mut self, ui: &mut egui::Ui, p: Palette, is_mobile: bool) {
        let lang = self.settings.language;
        let is_en = lang == Language::En;
        let now = current_timestamp_secs();

        egui::ScrollArea::vertical().show(ui, |ui| {
            let max_w = if is_mobile {
                (ui.available_width() - 24.0).max(260.0)
            } else {
                (ui.available_width() - 48.0).clamp(320.0, 920.0)
            };

            ui.vertical_centered(|ui| {
                ui.add_space(if is_mobile { 16.0 } else { 36.0 });
                ui.allocate_ui(Vec2::new(max_w, 0.0), |ui| {
                    ui.vertical(|ui| {
                        // Title block
                        EguiFrame::NONE
                            .fill(p.panel)
                            .stroke(Stroke::new(1.0_f32, p.line))
                            .inner_margin(egui::Margin::same(if is_mobile { 16 } else { 24 }))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                                    draw_icon(ui.painter(), ir, Icon::Image, p.green);
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new("MogDop").size(22.0).strong().color(p.ink));
                                            ui.add_space(-6.0);
                                            ui.label(RichText::new("Pixes").size(22.0).strong().color(p.green));
                                        });
                                        ui.label(
                                            RichText::new(tr(
                                                lang,
                                                "Пиксельный редактор со слоями и покадровой анимацией",
                                                "Pixel art editor with layers and frame-by-frame animation",
                                            ))
                                            .size(12.0)
                                            .color(p.muted),
                                        );
                                    });
                                });
                            });

                        ui.add_space(12.0);

                        if is_mobile {
                            self.render_start_actions(ui, p, lang);
                            ui.add_space(12.0);
                            self.render_start_recents(ui, p, lang, is_en, now);
                        } else {
                            ui.columns(2, |cols| {
                                self.render_start_actions(&mut cols[0], p, lang);
                                self.render_start_recents(&mut cols[1], p, lang, is_en, now);
                            });
                        }

                        ui.add_space(12.0);
                        if is_mobile {
                            if ui
                                .checkbox(
                                    &mut self.settings.show_start_menu,
                                    RichText::new(tr(
                                        lang,
                                        "Открывать главное меню при старте",
                                        "Show start menu on launch",
                                    ))
                                    .size(11.0)
                                    .color(p.muted),
                                )
                                .changed()
                            {
                                self.settings.save();
                            }
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Все файлы обрабатываются локально",
                                    "All files are processed locally",
                                ))
                                .size(10.0)
                                .color(p.muted),
                            );
                        } else {
                            ui.horizontal(|ui| {
                                if ui
                                    .checkbox(
                                        &mut self.settings.show_start_menu,
                                        RichText::new(tr(
                                            lang,
                                            "Открывать главное меню при старте",
                                            "Show start menu on launch",
                                        ))
                                        .size(11.0)
                                        .color(p.muted),
                                    )
                                    .changed()
                                {
                                    self.settings.save();
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(tr(
                                            lang,
                                            "Все файлы обрабатываются локально",
                                            "All files are processed locally",
                                        ))
                                        .size(10.0)
                                        .color(p.muted),
                                    );
                                });
                            });
                        }
                    });
                });
                ui.add_space(24.0);
            });
        });
    }

    fn render_start_actions(&mut self, ui: &mut egui::Ui, p: Palette, lang: Language) {
        EguiFrame::NONE
            .fill(p.panel)
            .stroke(Stroke::new(1.0_f32, p.line))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(tr(lang, "НАЧАЛО РАБОТЫ", "GET STARTED"))
                        .monospace()
                        .size(9.0)
                        .color(p.muted),
                );
                ui.add_space(10.0);

                // Continue current work
                let continue_label = if self.dirty {
                    format!(
                        "{}: {} *",
                        tr(lang, "Продолжить", "Continue"),
                        self.document.name
                    )
                } else {
                    format!(
                        "{}: {}",
                        tr(lang, "Продолжить", "Continue"),
                        self.document.name
                    )
                };
                if ui
                    .add_sized(
                        [ui.available_width(), 38.0],
                        egui::Button::new(RichText::new(continue_label).size(12.0).color(p.on_green))
                            .fill(p.green)
                            .corner_radius(CornerRadius::ZERO),
                    )
                    .clicked()
                {
                    self.show_start_menu = false;
                }
                ui.add_space(6.0);

                let btn_size = Vec2::new(ui.available_width(), 34.0);
                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(RichText::new(tr(lang, "Новый проект…", "New project…")).size(12.0))
                            .stroke(Stroke::new(1.0_f32, p.line))
                            .corner_radius(CornerRadius::ZERO),
                    )
                    .clicked()
                {
                    self.request_action(PendingAction::NewProject);
                }
                ui.add_space(4.0);

                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            RichText::new(tr(
                                lang,
                                "Открыть файл (.pixes, PNG, GIF, ASE)…",
                                "Open file (.pixes, PNG, GIF, ASE)…",
                            ))
                            .size(12.0),
                        )
                        .stroke(Stroke::new(1.0_f32, p.line))
                        .corner_radius(CornerRadius::ZERO),
                    )
                    .clicked()
                {
                    self.request_action(PendingAction::OpenFile);
                }
                ui.add_space(4.0);

                if ui
                    .add_sized(
                        btn_size,
                        egui::Button::new(
                            RichText::new(tr(lang, "Открыть пример спрайта", "Open sample sprite")).size(12.0),
                        )
                        .stroke(Stroke::new(1.0_f32, p.line))
                        .corner_radius(CornerRadius::ZERO),
                    )
                    .clicked()
                {
                    self.request_action(PendingAction::OpenSample);
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(tr(lang, "Настройки", "Settings")).size(11.0))
                                .stroke(Stroke::new(1.0_f32, p.line))
                                .corner_radius(CornerRadius::ZERO),
                        )
                        .clicked()
                    {
                        self.open_settings(SettingsTab::General);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(tr(lang, "Горячие клавиши", "Hotkeys")).size(11.0))
                                .stroke(Stroke::new(1.0_f32, p.line))
                                .corner_radius(CornerRadius::ZERO),
                        )
                        .clicked()
                    {
                        self.open_settings(SettingsTab::Hotkeys);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(tr(lang, "Справка", "Help")).size(11.0))
                                .stroke(Stroke::new(1.0_f32, p.line))
                                .corner_radius(CornerRadius::ZERO),
                        )
                        .clicked()
                    {
                        self.open_settings(SettingsTab::Help);
                    }
                });
            });
    }

    fn render_start_recents(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        lang: Language,
        is_en: bool,
        now: u64,
    ) {
        let items = self.recents.items().to_vec();
        let mut open_id: Option<String> = None;
        let mut remove_id: Option<String> = None;
        let mut clear_all = false;

        EguiFrame::NONE
            .fill(p.panel)
            .stroke(Stroke::new(1.0_f32, p.line))
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "ПОСЛЕДНИЕ РАБОТЫ И ФАЙЛЫ", "RECENT PROJECTS & FILES"))
                            .monospace()
                            .size(9.0)
                            .color(p.muted),
                    );
                    if !items.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(tr(lang, "Очистить", "Clear"))
                                            .size(10.0)
                                            .color(p.muted),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                clear_all = true;
                            }
                        });
                    }
                });
                ui.add_space(10.0);

                if items.is_empty() {
                    EguiFrame::NONE
                        .fill(p.paper)
                        .stroke(Stroke::new(1.0_f32, p.line))
                        .inner_margin(egui::Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Список пока пуст.",
                                    "No recent projects yet.",
                                ))
                                .size(12.0)
                                .color(p.ink),
                            );
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Созданные, открытые и сохранённые проекты появятся здесь для быстрого доступа.",
                                    "Created, opened, and saved projects will appear here for quick access.",
                                ))
                                .size(11.0)
                                .color(p.muted),
                            );
                        });
                } else {
                    for item in &items {
                        let meta = format!(
                            "{}×{} px · {} {} · {} {} · {}",
                            item.width,
                            item.height,
                            item.layers_count,
                            tr(lang, "сл.", "layers"),
                            item.frames_count,
                            tr(lang, "кадр.", "frames"),
                            format_relative_time(item.updated_at, now, is_en)
                        );
                        EguiFrame::NONE
                            .fill(p.paper)
                            .stroke(Stroke::new(1.0_f32, p.line))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&item.name).size(12.0).strong().color(p.ink));
                                        ui.label(RichText::new(meta).monospace().size(9.0).color(p.muted));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if icon_button(
                                            ui,
                                            Icon::Close,
                                            24.0,
                                            false,
                                            p.muted,
                                            p.wash,
                                            p.warn,
                                            p.wash,
                                            tr(lang, "Убрать из списка", "Remove from list"),
                                        )
                                        .clicked()
                                        {
                                            remove_id = Some(item.id.clone());
                                        }
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new(tr(lang, "Открыть", "Open"))
                                                        .size(11.0)
                                                        .color(p.green),
                                                )
                                                .stroke(Stroke::new(1.0_f32, p.green))
                                                .corner_radius(CornerRadius::ZERO),
                                            )
                                            .clicked()
                                        {
                                            open_id = Some(item.id.clone());
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            });

        if clear_all {
            self.recents.clear();
        } else if let Some(id) = remove_id {
            self.recents.remove(&id);
        } else if let Some(id) = open_id {
            self.request_action(PendingAction::OpenRecent(id));
        }
    }

    fn render_unsaved_content(&mut self, ui: &mut egui::Ui, ctx: &Context, p: Palette) -> bool {
        let lang = self.settings.language;
        let mut close = false;
        let mut save_and_go = false;
        let mut discard_and_go = false;

        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
            draw_icon(ui.painter(), ir, Icon::Warning, p.warn);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(match lang {
                        Language::Ru => format!("В проекте «{}» есть несохранённые изменения.", self.document.name),
                        Language::En => format!("Project \"{}\" has unsaved changes.", self.document.name),
                    })
                    .size(12.0)
                    .color(p.ink),
                );
                ui.label(
                    RichText::new(tr(
                        lang,
                        "Сохранить файл .pixes перед продолжением?",
                        "Save the .pixes file before continuing?",
                    ))
                    .size(11.0)
                    .color(p.muted),
                );
            });
        });

        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(tr(lang, "Сохранить и продолжить", "Save & continue"))
                            .size(11.0)
                            .color(p.on_green),
                    )
                    .fill(p.green)
                    .corner_radius(CornerRadius::ZERO),
                )
                .clicked()
            {
                save_and_go = true;
            }
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(tr(lang, "Не сохранять", "Discard"))
                            .size(11.0)
                            .color(p.warn),
                    )
                    .stroke(Stroke::new(1.0_f32, p.warn))
                    .corner_radius(CornerRadius::ZERO),
                )
                .clicked()
            {
                discard_and_go = true;
            }
            if ui
                .add(
                    egui::Button::new(RichText::new(tr(lang, "Отмена", "Cancel")).size(11.0))
                        .stroke(Stroke::new(1.0_f32, p.line))
                        .corner_radius(CornerRadius::ZERO),
                )
                .clicked()
            {
                close = true;
            }
        });

        if save_and_go {
            if self.save_project_file(ctx) {
                if let Some(action) = self.pending_action.take() {
                    self.execute_pending_action(action);
                }
                return true;
            }
            return false;
        }
        if discard_and_go {
            if let Some(action) = self.pending_action.take() {
                self.dirty = false;
                self.sync_before_unload();
                self.execute_pending_action(action);
            }
            return true;
        }
        close
    }

    fn render_settings_content(&mut self, ui: &mut egui::Ui, ctx: &Context, p: Palette) -> bool {
        let lang = self.settings.language;
        let mut close = false;
        let mut changed = false;

        // Tab bar
        ui.horizontal_wrapped(|ui| {
            let tabs = [
                (SettingsTab::General, tr(lang, "Основные", "General")),
                (SettingsTab::Appearance, tr(lang, "Оформление", "Appearance")),
                (SettingsTab::Hotkeys, tr(lang, "Клавиши", "Hotkeys")),
                (SettingsTab::Help, tr(lang, "Справка", "Help")),
            ];
            for (tab, label) in tabs {
                let active = self.settings_tab == tab;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .size(11.0)
                        .color(if active { p.on_green } else { p.ink }),
                )
                .fill(if active { p.green } else { p.paper })
                .stroke(Stroke::new(1.0_f32, if active { p.green } else { p.line }))
                .corner_radius(CornerRadius::ZERO);
                if ui.add(btn).clicked() {
                    self.settings_tab = tab;
                    self.capturing_hotkey = None;
                }
            }
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| match self.settings_tab {
                SettingsTab::General => {
                    ui.label(RichText::new(tr(lang, "Язык интерфейса", "Interface language")).size(11.0).strong());
                    ui.horizontal(|ui| {
                        for option in Language::ALL {
                            if ui
                                .selectable_value(&mut self.settings.language, option, option.label())
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    if ui
                        .checkbox(
                            &mut self.settings.show_start_menu,
                            tr(lang, "Показывать главное меню при старте", "Show start menu on launch"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut self.settings.confirm_unsaved,
                            tr(lang, "Предупреждать о несохранённых изменениях", "Warn about unsaved changes"),
                        )
                        .changed()
                    {
                        changed = true;
                        self.sync_before_unload();
                    }
                    if ui
                        .checkbox(
                            &mut self.settings.autosave_recents,
                            tr(lang, "Запоминать проекты в списке «Последние»", "Save projects to Recent list"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut self.settings.default_grid,
                            tr(lang, "Включать пиксельную сетку по умолчанию", "Enable pixel grid by default"),
                        )
                        .changed()
                    {
                        changed = true;
                    }

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(RichText::new(tr(lang, "Новый проект по умолчанию", "New project defaults")).size(11.0).strong());
                    ui.horizontal(|ui| {
                        ui.label(tr(lang, "Ширина:", "Width:"));
                        if ui
                            .add(egui::DragValue::new(&mut self.settings.default_width).range(1..=2048).suffix(" px"))
                            .changed()
                        {
                            changed = true;
                        }
                        ui.label(tr(lang, "Высота:", "Height:"));
                        if ui
                            .add(egui::DragValue::new(&mut self.settings.default_height).range(1..=2048).suffix(" px"))
                            .changed()
                        {
                            changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("FPS:");
                        if ui
                            .add(egui::DragValue::new(&mut self.settings.default_fps).range(1..=30))
                            .changed()
                        {
                            changed = true;
                        }
                    });
                }
                SettingsTab::Appearance => {
                    ui.label(RichText::new(tr(lang, "Тема оформления", "Theme")).size(11.0).strong());
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_value(
                                &mut self.settings.theme,
                                ThemeMode::Light,
                                tr(lang, "Светлая", "Light"),
                            )
                            .changed()
                        {
                            self.theme = ThemeMode::Light;
                            self.apply_current_theme(ctx);
                            changed = true;
                        }
                        if ui
                            .selectable_value(
                                &mut self.settings.theme,
                                ThemeMode::Dark,
                                tr(lang, "Тёмная", "Dark"),
                            )
                            .changed()
                        {
                            self.theme = ThemeMode::Dark;
                            self.apply_current_theme(ctx);
                            changed = true;
                        }
                    });

                    ui.add_space(10.0);
                    ui.label(RichText::new(tr(lang, "Акцентный цвет", "Accent color")).size(11.0).strong());
                    ui.add_space(4.0);
                    for preset in AccentColor::ALL {
                        let (swatch, _, _) = preset.colors(self.theme);
                        let selected = self.settings.accent == preset;
                        ui.horizontal(|ui| {
                            let (sr, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            ui.painter().rect_filled(sr, 0.0, swatch);
                            ui.painter().rect_stroke(
                                sr,
                                0.0,
                                Stroke::new(1.0_f32, p.ink),
                                egui::StrokeKind::Inside,
                            );
                            if ui
                                .selectable_label(selected, preset.label(lang))
                                .clicked()
                            {
                                self.settings.accent = preset;
                                self.apply_current_theme(ctx);
                                changed = true;
                            }
                        });
                    }

                    ui.add_space(10.0);
                    if ui
                        .button(tr(lang, "Сбросить фон холста", "Reset canvas backdrop"))
                        .clicked()
                    {
                        self.custom_board_bg = None;
                    }
                }
                SettingsTab::Hotkeys => {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Нажмите на клавишу, чтобы переназначить. Esc отменяет ввод.",
                                "Click a key button to rebind. Esc cancels capture.",
                            ))
                            .size(11.0)
                            .color(p.muted),
                        );
                    });
                    ui.add_space(6.0);
                    for action in HotkeyAction::ALL {
                        let is_capturing = self.capturing_hotkey == Some(action);
                        let current = self.settings.hotkeys.get(action).to_string();
                        let conflict = self.settings.hotkeys.has_conflict(action);

                        ui.horizontal(|ui| {
                            ui.label(RichText::new(action.label(lang)).size(11.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !current.is_empty() && !is_capturing {
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new("×").size(10.0).color(p.muted))
                                                .frame(false),
                                        )
                                        .on_hover_text(tr(lang, "Очистить", "Clear"))
                                        .clicked()
                                    {
                                        self.settings.hotkeys.set(action, String::new());
                                        changed = true;
                                    }
                                }
                                let btn_text = if is_capturing {
                                    tr(lang, "Нажмите…", "Press key…").to_string()
                                } else if current.is_empty() {
                                    tr(lang, "—", "—").to_string()
                                } else {
                                    current
                                };
                                let border = if is_capturing {
                                    p.green
                                } else if conflict {
                                    p.warn
                                } else {
                                    p.line
                                };
                                if ui
                                    .add_sized(
                                        [88.0, 22.0],
                                        egui::Button::new(
                                            RichText::new(btn_text)
                                                .monospace()
                                                .size(10.0)
                                                .color(if conflict { p.warn } else { p.ink }),
                                        )
                                        .stroke(Stroke::new(1.0_f32, border))
                                        .corner_radius(CornerRadius::ZERO),
                                    )
                                    .clicked()
                                {
                                    self.capturing_hotkey = if is_capturing { None } else { Some(action) };
                                }
                            });
                        });
                    }
                    ui.add_space(8.0);
                    if ui
                        .button(tr(lang, "Сбросить по умолчанию", "Reset to defaults"))
                        .clicked()
                    {
                        self.settings.hotkeys.reset();
                        self.capturing_hotkey = None;
                        changed = true;
                    }
                }
                SettingsTab::Help => {
                    ui.label(RichText::new(concat!("MogDopPixes ", env!("CARGO_PKG_VERSION"))).size(13.0).strong());
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Локальный пиксельный редактор со слоями, покадровой анимацией, палитрами и экспортом в PNG/JPEG/GIF/спрайт-лист.",
                            "Local pixel art editor with layers, frame-by-frame animation, palettes, and PNG/JPEG/GIF/spritesheet export.",
                        ))
                        .size(11.0)
                        .color(p.muted),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr(lang, "Поддерживаемые форматы", "Supported formats")).size(11.0).strong());
                    ui.label(RichText::new("• Проекты: .pixes (JSON v1), .ase / .aseprite (импорт)").size(11.0));
                    ui.label(RichText::new("• Изображения: PNG, JPEG, WebP, GIF").size(11.0));
                    ui.label(RichText::new("• Палитры: JASC PAL, GPL, HEX, TXT").size(11.0));
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr(lang, "Системные сочетания", "System shortcuts")).size(11.0).strong());
                    ui.label(RichText::new(tr(lang, "Ctrl+N — новый проект · Ctrl+O — открыть файл", "Ctrl+N — new project · Ctrl+O — open file")).size(11.0));
                    ui.label(RichText::new(tr(lang, "Ctrl+S — сохранить .pixes · Ctrl+E — экспорт", "Ctrl+S — save .pixes · Ctrl+E — export")).size(11.0));
                    ui.label(RichText::new(tr(lang, "Ctrl+Z / Ctrl+Shift+Z — отмена и повтор", "Ctrl+Z / Ctrl+Shift+Z — undo and redo")).size(11.0));
                    ui.label(RichText::new(tr(lang, "Ctrl+C / X / V / A — копировать, вырезать, вставить, всё", "Ctrl+C / X / V / A — copy, cut, paste, select all")).size(11.0));
                    ui.label(RichText::new(tr(lang, "Ctrl+, — открыть настройки", "Ctrl+, — open settings")).size(11.0));
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Настройки и последние проекты хранятся только локально (в браузере — localStorage, на ПК — в папке конфигурации).",
                            "Settings and recent projects are stored locally (localStorage in the browser, config directory on desktop).",
                        ))
                        .size(10.0)
                        .color(p.muted),
                    );
                }
            });

        if changed {
            self.settings.save();
        }

        ui.add_space(8.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new(tr(lang, "Готово", "Done")).size(11.0).color(p.on_green))
                            .fill(p.green)
                            .corner_radius(CornerRadius::ZERO),
                    )
                    .clicked()
                {
                    close = true;
                }
            });
        });
        close
    }

    fn render_toast(&mut self, ctx: &Context, p: Palette) {
        let now = ctx.input(|i| i.time);
        if let Some((ref msg, until)) = self.toast {
            if now > until {
                self.toast = None;
                return;
            }
            egui::Area::new(egui::Id::new("toast_area"))
                .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -54.0))
                .show(ctx, |ui| {
                    EguiFrame::NONE
                        .fill(p.ink)
                        .inner_margin(egui::Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.label(RichText::new(msg).size(11.0).color(p.panel));
                        });
                });
        }
    }
}
