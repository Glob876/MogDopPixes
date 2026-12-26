//! Recent projects storage used by the start menu.
use crate::document::PixelDocument;
use crate::platform::{current_timestamp_secs, read_storage, write_storage};
use serde::{Deserialize, Serialize};

pub const RECENTS_STORAGE_KEY: &str = "pixes-recents";
const MAX_RECENTS: usize = 6;
const MAX_ENTRY_JSON_BYTES: usize = 900_000;
const MAX_TOTAL_BYTES: usize = 3_200_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RecentProject {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub layers_count: usize,
    pub frames_count: usize,
    pub updated_at: u64,
    pub source_label: String,
    pub pixes_json: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecentProjects {
    items: Vec<RecentProject>,
}

impl RecentProjects {
    pub fn load() -> Self {
        read_storage(RECENTS_STORAGE_KEY)
            .and_then(|raw| serde_json::from_str::<RecentProjects>(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string(self) {
            write_storage(RECENTS_STORAGE_KEY, &json);
        }
    }

    pub fn items(&self) -> &[RecentProject] {
        &self.items
    }

    pub fn record(&mut self, id: &str, doc: &PixelDocument, source_label: &str) -> bool {
        let Ok(pixes_json) = doc.to_json() else {
            return false;
        };
        if pixes_json.len() > MAX_ENTRY_JSON_BYTES {
            return false;
        }
        let now = current_timestamp_secs();
        let entry = RecentProject {
            id: id.to_string(),
            name: doc.name.clone(),
            width: doc.width,
            height: doc.height,
            layers_count: doc.layers.len(),
            frames_count: doc.frames.len(),
            updated_at: now,
            source_label: source_label.to_string(),
            pixes_json,
        };

        self.items.retain(|item| item.id != id);
        self.items.insert(0, entry);
        self.trim();
        self.save();
        true
    }

    pub fn open(&self, id: &str) -> Result<PixelDocument, String> {
        let entry = self
            .items
            .iter()
            .find(|item| item.id == id)
            .ok_or_else(|| "Файл не найден в списке последних.".to_string())?;
        PixelDocument::from_json(&entry.pixes_json)
    }

    pub fn remove(&mut self, id: &str) {
        self.items.retain(|item| item.id != id);
        self.save();
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.save();
    }

    fn trim(&mut self) {
        if self.items.len() > MAX_RECENTS {
            self.items.truncate(MAX_RECENTS);
        }
        loop {
            let total_bytes: usize = self.items.iter().map(|item| item.pixes_json.len()).sum();
            if total_bytes <= MAX_TOTAL_BYTES || self.items.len() <= 1 {
                break;
            }
            self.items.pop();
        }
    }
}

pub fn format_relative_time(updated_at: u64, now: u64, is_en: bool) -> String {
    if updated_at == 0 || now == 0 || updated_at > now {
        return if is_en { "recently" } else { "недавно" }.to_string();
    }
    let elapsed = now - updated_at;
    if elapsed < 60 {
        return if is_en { "just now" } else { "только что" }.to_string();
    }
    let minutes = elapsed / 60;
    if minutes < 60 {
        return if is_en {
            format!("{minutes}m ago")
        } else {
            format!("{minutes} мин назад")
        };
    }
    let hours = minutes / 60;
    if hours < 24 {
        return if is_en {
            format!("{hours}h ago")
        } else {
            format!("{hours} ч назад")
        };
    }
    let days = hours / 24;
    if is_en {
        format!("{days}d ago")
    } else {
        format!("{days} д назад")
    }
}
