//! Данные уровня (ADR-0001): схема папки `game/data/levels/<id>/`, загрузка, проверка и запросы.
//!
//! - [`schema`] — serde-типы всех файлов с описанием каждого поля (документация формата);
//! - [`load_dir`] — строгое чтение папки, ошибки всех файлов одним списком;
//! - [`validate`] — ссылки, геометрия, правила игрока из настроек, вода;
//! - [`LevelData`] — проверенные данные и запросы `room_at`, `surface_at`, `zone_at`.
//!
//! Проверки, которым нужны физика или навмеш (достижимость, «точка на полу»), идут в Godot без
//! окна (ADR-0003).

mod load;
mod query;
pub mod schema;
mod validate;

use std::path::Path;

pub use load::load_dir;
pub use query::RoomRef;
pub use schema::*;
pub use validate::{MAX_KEYS, validate};

use crate::config::GameTuning;
use crate::error::ConfigResult;

/// Проверенные данные уровня.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelData {
    raw: RawLevel,
    /// Допуск запросов по высоте (`abilities.ledge.surface_skin`): ступни могут быть чуть ниже пола.
    skin: f32,
}

impl LevelData {
    /// Читает и проверяет папку уровня. Все ошибки — одним списком с путём до поля.
    pub fn load(dir: &Path, tuning: &GameTuning) -> ConfigResult<Self> {
        Self::from_raw(load_dir(dir)?, tuning)
    }

    /// Проверяет уже прочитанные данные.
    pub fn from_raw(raw: RawLevel, tuning: &GameTuning) -> ConfigResult<Self> {
        validate(&raw, tuning)?;
        Ok(Self {
            raw,
            skin: tuning.abilities.ledge.surface_skin,
        })
    }

    /// Все данные уровня.
    pub fn raw(&self) -> &RawLevel {
        &self.raw
    }
}
