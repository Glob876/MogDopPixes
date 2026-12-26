//! Platform abstractions for file save/open, persistent storage, timestamps, and unload guard.
use std::sync::{Arc, Mutex};

pub struct ImportedFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub type Inbox = Arc<Mutex<Vec<ImportedFile>>>;

#[cfg(not(target_arch = "wasm32"))]
fn storage_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            return Some(std::path::PathBuf::from(app_data).join("MogDopPixes"));
        }
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(std::path::PathBuf::from(xdg).join("mogdoppixes"));
    }
    if let Some(home) = std::env::var_os("HOME") {
        return Some(std::path::PathBuf::from(home).join(".config").join("mogdoppixes"));
    }
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_file(filename: &str, bytes: &[u8]) -> Result<bool, String> {
    let path = rfd::FileDialog::new()
        .set_file_name(filename)
        .save_file();
    if let Some(path) = path {
        std::fs::write(path, bytes).map_err(|error| error.to_string())?;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn open_file_async(inbox: Inbox, accept: &str) {
    let mut dialog = rfd::FileDialog::new();
    if accept.contains("pixes") {
        dialog = dialog.add_filter(
            "Изображения и проекты",
            &["pixes", "png", "jpg", "jpeg", "webp", "gif", "ase", "aseprite"],
        );
    } else if accept.contains("pal") {
        dialog = dialog.add_filter("Палитры", &["pal", "gpl", "hex", "txt"]);
    }
    if let Some(path) = dialog.pick_file() {
        if let Ok(bytes) = std::fs::read(&path) {
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "file".to_string());
            if let Ok(mut guard) = inbox.lock() {
                guard.push(ImportedFile { name, bytes });
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn read_storage(key: &str) -> Option<String> {
    let dir = storage_dir()?;
    let safe_key: String = key
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .collect();
    let path = dir.join(format!("{safe_key}.json"));
    std::fs::read_to_string(path).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write_storage(key: &str, value: &str) {
    let Some(dir) = storage_dir() else {
        return;
    };
    let safe_key: String = key
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .collect();
    if std::fs::create_dir_all(&dir).is_ok() {
        let path = dir.join(format!("{safe_key}.json"));
        let _ = std::fs::write(path, value);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_timestamp_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_before_unload(_enabled: bool) {}

#[cfg(target_arch = "wasm32")]
pub fn save_file(filename: &str, bytes: &[u8]) -> Result<bool, String> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or("Нет окна браузера.")?;
    let document = window.document().ok_or("Нет документа.")?;
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&array.buffer());
    let bag = web_sys::BlobPropertyBag::new();
    let mime = if filename.ends_with(".png") {
        "image/png"
    } else if filename.ends_with(".jpg") || filename.ends_with(".jpeg") {
        "image/jpeg"
    } else if filename.ends_with(".gif") {
        "image/gif"
    } else if filename.ends_with(".json") || filename.ends_with(".pixes") {
        "application/json"
    } else {
        "application/octet-stream"
    };
    bag.set_type(mime);
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag)
        .map_err(|_| "Не удалось создать Blob.".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Не удалось создать URL.".to_string())?;
    let anchor: web_sys::HtmlAnchorElement = document
        .create_element("a")
        .map_err(|_| "Не удалось создать ссылку.".to_string())?
        .dyn_into()
        .map_err(|_| "Ошибка приведения типа.".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    }
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(true)
}

#[cfg(target_arch = "wasm32")]
pub fn open_file_async(inbox: Inbox, accept: &str) {
    use wasm_bindgen::{closure::Closure, JsCast};
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Ok(element) = document.create_element("input") else {
        return;
    };
    let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
        return;
    };
    input.set_type("file");
    input.set_accept(accept);
    let input_clone = input.clone();
    let onchange = Closure::once(Box::new(move |_event: web_sys::Event| {
        let Some(files) = input_clone.files() else {
            return;
        };
        let Some(file) = files.get(0) else {
            return;
        };
        let name = file.name();
        let Ok(reader) = web_sys::FileReader::new() else {
            return;
        };
        let reader_clone = reader.clone();
        let onload = Closure::once(Box::new(move |_event: web_sys::Event| {
            if let Ok(result) = reader_clone.result() {
                let array = js_sys::Uint8Array::new(&result);
                let bytes = array.to_vec();
                if let Ok(mut guard) = inbox.lock() {
                    guard.push(ImportedFile { name, bytes });
                }
            }
        }) as Box<dyn FnOnce(web_sys::Event)>);
        reader.set_onload(Some(onload.as_ref().unchecked_ref()));
        onload.forget();
        let _ = reader.read_as_array_buffer(&file);
    }) as Box<dyn FnOnce(web_sys::Event)>);
    input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
    onchange.forget();
    input.click();
}

#[cfg(target_arch = "wasm32")]
pub fn read_storage(key: &str) -> Option<String> {
    let storage = web_sys::window()?.local_storage().ok()??;
    storage.get_item(key).ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn write_storage(key: &str, value: &str) {
    if let Some(Ok(Some(storage))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(target_arch = "wasm32")]
pub fn current_timestamp_secs() -> u64 {
    let millis = js_sys::Date::now();
    if millis.is_finite() && millis > 0.0 {
        (millis / 1000.0) as u64
    } else {
        0
    }
}

#[cfg(target_arch = "wasm32")]
pub fn set_before_unload(enabled: bool) {
    use wasm_bindgen::JsValue;
    let Some(window) = web_sys::window() else {
        return;
    };
    let flag_key = JsValue::from_str("__pixes_dirty__");
    let _ = js_sys::Reflect::set(&window, &flag_key, &JsValue::from_bool(enabled));
}
