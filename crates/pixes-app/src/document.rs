//! Pixel document model, history stack, and `.pixes` v1 serialization.
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::{Deserialize, Serialize};

pub const MAX_PIXELS: usize = 8 * 1024 * 1024;
pub const MAX_DIMENSION: u32 = 2048;
pub const MAX_LAYERS: usize = 128;
pub const MAX_FRAMES: usize = 512;
pub const MAX_FILE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendMode {
    #[serde(rename = "source-over")]
    Normal,
    #[serde(rename = "multiply")]
    Multiply,
    #[serde(rename = "screen")]
    Screen,
    #[serde(rename = "overlay")]
    Overlay,
}

impl BlendMode {
    pub const ALL: [BlendMode; 4] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
    ];

    pub fn label_ru(self) -> &'static str {
        match self {
            BlendMode::Normal => "Обычный",
            BlendMode::Multiply => "Умножение",
            BlendMode::Screen => "Экран",
            BlendMode::Overlay => "Перекрытие",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f32,
    pub blend: BlendMode,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub duration_ms: u32,
    pub cels: Vec<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct PixelDocument {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub palette: Vec<String>,
    pub layers: Vec<Layer>,
    pub frames: Vec<Frame>,
}

pub fn check_budget(width: u32, height: u32, layers: usize, frames: usize) -> Result<(), String> {
    if width < 1 || height < 1 || width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err(
            "Слишком большой проект. До 2048 px на сторону, 128 слоёв, 512 кадров и 8 млн пикселей суммарно."
                .to_string(),
        );
    }
    if layers < 1 || layers > MAX_LAYERS || frames < 1 || frames > MAX_FRAMES {
        return Err(
            "Слишком большой проект. До 2048 px на сторону, 128 слоёв, 512 кадров и 8 млн пикселей суммарно."
                .to_string(),
        );
    }
    let total = (width as usize)
        .checked_mul(height as usize)
        .and_then(|value| value.checked_mul(layers))
        .and_then(|value| value.checked_mul(frames));
    match total {
        Some(count) if count <= MAX_PIXELS => Ok(()),
        _ => Err(
            "Слишком большой проект. До 2048 px на сторону, 128 слоёв, 512 кадров и 8 млн пикселей суммарно."
                .to_string(),
        ),
    }
}

impl PixelDocument {
    pub fn new(width: u32, height: u32, name: impl Into<String>, palette: Vec<String>) -> Result<Self, String> {
        check_budget(width, height, 1, 1)?;
        let pixel_bytes = (width * height * 4) as usize;
        Ok(Self {
            name: name.into(),
            width,
            height,
            palette,
            layers: vec![Layer {
                name: "Слой 1".to_string(),
                visible: true,
                locked: false,
                opacity: 1.0,
                blend: BlendMode::Normal,
            }],
            frames: vec![Frame {
                duration_ms: 100,
                cels: vec![vec![0; pixel_bytes]],
            }],
        })
    }

    pub fn byte_size(&self) -> usize {
        (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(self.layers.len())
            .saturating_mul(self.frames.len())
            .saturating_mul(4)
    }

    pub fn cel_bytes(&self) -> usize {
        (self.width * self.height * 4) as usize
    }

    pub fn add_layer(&mut self, index: usize, duplicate: bool) -> Result<(), String> {
        check_budget(self.width, self.height, self.layers.len() + 1, self.frames.len())?;
        let insert_at = index.min(self.layers.len());
        let new_layer = if duplicate && index < self.layers.len() {
            let source = &self.layers[index];
            let mut name = format!("{} · копия", source.name);
            name.truncate(200);
            Layer {
                name,
                visible: source.visible,
                locked: source.locked,
                opacity: source.opacity,
                blend: source.blend,
            }
        } else {
            Layer {
                name: format!("Слой {}", self.layers.len() + 1),
                visible: true,
                locked: false,
                opacity: 1.0,
                blend: BlendMode::Normal,
            }
        };
        self.layers.insert(insert_at, new_layer);
        let cel_size = self.cel_bytes();
        for frame in &mut self.frames {
            let new_cel = if duplicate && index < frame.cels.len() {
                frame.cels[index].clone()
            } else {
                vec![0; cel_size]
            };
            frame.cels.insert(insert_at, new_cel);
        }
        Ok(())
    }

    pub fn delete_layer(&mut self, index: usize) -> Result<(), String> {
        if self.layers.len() <= 1 {
            return Err("В проекте должен остаться хотя бы один слой.".to_string());
        }
        if index >= self.layers.len() {
            return Err("Неверный индекс слоя.".to_string());
        }
        self.layers.remove(index);
        for frame in &mut self.frames {
            frame.cels.remove(index);
        }
        Ok(())
    }

    pub fn move_layer(&mut self, from: usize, to: usize) {
        if from >= self.layers.len() || to >= self.layers.len() || from == to {
            return;
        }
        let layer = self.layers.remove(from);
        self.layers.insert(to, layer);
        for frame in &mut self.frames {
            let cel = frame.cels.remove(from);
            frame.cels.insert(to, cel);
        }
    }

    pub fn add_frame(&mut self, index: usize, duplicate: bool) -> Result<(), String> {
        check_budget(self.width, self.height, self.layers.len(), self.frames.len() + 1)?;
        let source_idx = index.min(self.frames.len() - 1);
        let duration_ms = self.frames[source_idx].duration_ms;
        let cel_size = self.cel_bytes();
        let cels = if duplicate {
            self.frames[source_idx].cels.clone()
        } else {
            self.layers.iter().map(|_| vec![0; cel_size]).collect()
        };
        self.frames.insert(
            source_idx + 1,
            Frame {
                duration_ms,
                cels,
            },
        );
        Ok(())
    }

    pub fn delete_frame(&mut self, index: usize) -> Result<(), String> {
        if self.frames.len() <= 1 {
            return Err("В проекте должен остаться хотя бы один кадр.".to_string());
        }
        if index >= self.frames.len() {
            return Err("Неверный индекс кадра.".to_string());
        }
        self.frames.remove(index);
        Ok(())
    }

    pub fn move_frame(&mut self, from: usize, to: usize) {
        if from >= self.frames.len() || to >= self.frames.len() || from == to {
            return;
        }
        let frame = self.frames.remove(from);
        self.frames.insert(to, frame);
    }

    pub fn to_json(&self) -> Result<String, String> {
        let dto = SerializedDocument {
            format: "MogDopPixes".to_string(),
            version: 1,
            name: self.name.clone(),
            width: self.width,
            height: self.height,
            palette: self.palette.clone(),
            layers: self.layers.clone(),
            frames: self
                .frames
                .iter()
                .map(|frame| SerializedFrame {
                    duration: frame.duration_ms,
                    cels: frame.cels.iter().map(|cel| BASE64.encode(cel)).collect(),
                })
                .collect(),
        };
        serde_json::to_string(&dto).map_err(|error| error.to_string())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let dto: SerializedDocument =
            serde_json::from_str(text).map_err(|error| format!("Не удалось разобрать проект: {error}"))?;
        if dto.format != "MogDopPixes" || dto.version != 1 {
            return Err("Это не проект MogDopPixes версии 1.".to_string());
        }
        check_budget(dto.width, dto.height, dto.layers.len(), dto.frames.len())?;
        if dto.name.chars().count() > 200 || dto.palette.len() > 256 {
            return Err("Неверное название или палитра проекта.".to_string());
        }
        let expected_len = (dto.width * dto.height * 4) as usize;
        let mut layers = Vec::with_capacity(dto.layers.len());
        for layer in dto.layers {
            if layer.name.chars().count() > 200
                || !layer.opacity.is_finite()
                || !(0.0..=1.0).contains(&layer.opacity)
            {
                return Err("Повреждённые свойства слоя.".to_string());
            }
            layers.push(layer);
        }
        let mut frames = Vec::with_capacity(dto.frames.len());
        for frame in dto.frames {
            if frame.duration < 10 || frame.duration > 60000 || frame.cels.len() != layers.len() {
                return Err("Повреждённые данные кадра.".to_string());
            }
            let mut cels = Vec::with_capacity(frame.cels.len());
            for encoded in frame.cels {
                let decoded = BASE64
                    .decode(encoded.as_bytes())
                    .map_err(|_| "Повреждённые данные слоя.".to_string())?;
                if decoded.len() != expected_len {
                    return Err("Неверный размер данных слоя.".to_string());
                }
                cels.push(decoded);
            }
            frames.push(Frame {
                duration_ms: frame.duration,
                cels,
            });
        }
        Ok(Self {
            name: dto.name,
            width: dto.width,
            height: dto.height,
            palette: dto.palette,
            layers,
            frames,
        })
    }
}

#[derive(Serialize, Deserialize)]
struct SerializedFrame {
    duration: u32,
    cels: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct SerializedDocument {
    format: String,
    version: u32,
    name: String,
    width: u32,
    height: u32,
    palette: Vec<String>,
    layers: Vec<Layer>,
    frames: Vec<SerializedFrame>,
}

pub struct History {
    previous: Vec<PixelDocument>,
    next: Vec<PixelDocument>,
    bytes: usize,
    limit: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::new(80 * 1024 * 1024)
    }
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            previous: Vec::new(),
            next: Vec::new(),
            bytes: 0,
            limit,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.previous.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.next.is_empty()
    }

    pub fn clear(&mut self) {
        self.previous.clear();
        self.next.clear();
        self.bytes = 0;
    }

    pub fn push(&mut self, before: PixelDocument) {
        let size = before.byte_size();
        self.previous.push(before);
        self.bytes = self.bytes.saturating_add(size);
        self.next.clear();
        while self.previous.len() > 1 && (self.bytes > self.limit || self.previous.len() > 60) {
            let dropped = self.previous.remove(0);
            self.bytes = self.bytes.saturating_sub(dropped.byte_size());
        }
    }

    pub fn undo(&mut self, current: PixelDocument) -> Option<PixelDocument> {
        let previous = self.previous.pop()?;
        self.bytes = self.bytes.saturating_sub(previous.byte_size());
        self.next.push(current);
        Some(previous)
    }

    pub fn redo(&mut self, current: PixelDocument) -> Option<PixelDocument> {
        let next = self.next.pop()?;
        self.bytes = self.bytes.saturating_add(current.byte_size());
        self.previous.push(current);
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_pixes_json() {
        let mut document = PixelDocument::new(4, 4, "Тест", vec!["#202c30".into()]).unwrap();
        document.frames[0].cels[0][0..4].copy_from_slice(&[71, 104, 78, 255]);
        let json = document.to_json().unwrap();
        let parsed = PixelDocument::from_json(&json).unwrap();
        assert_eq!(parsed.name, "Тест");
        assert_eq!(parsed.width, 4);
        assert_eq!(&parsed.frames[0].cels[0][0..4], &[71, 104, 78, 255]);
    }
}
