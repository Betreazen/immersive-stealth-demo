//! `LevelData` — проверенные данные уровня для Godot (ADR-0001, «Слой gdext»).
//!
//! Загрузка и проверка — в ядре (`stealth_core::level`). Здесь только перевод: путь Godot → путь
//! диска, ошибки → `PackedStringArray`, всё дерево данных → `Dictionary` одной общей функцией
//! (serde → `toml::Value` → `Variant`), без ручных «видов» на каждое поле.

use std::path::PathBuf;

use godot::classes::{IRefCounted, ProjectSettings};
use godot::prelude::*;
use stealth_core::ConfigError;
use stealth_core::level::{self as core_level, Surface};

use crate::config::GameConfig;
use crate::convert::to_vec3;

/// Данные уровня: результат загрузки папки `game/data/levels/<id>/` с проверкой.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct LevelData {
    /// Проверенные данные; `None`, если загрузка не удалась.
    data: Option<core_level::LevelData>,
    /// Ошибки загрузки и проверки с путём до поля.
    errors: Vec<String>,
}

#[godot_api]
impl IRefCounted for LevelData {}

#[godot_api]
impl LevelData {
    /// Читает и проверяет папку уровня (`res://…`, `user://…` или путь диска) по настройкам
    /// `config`. Всегда возвращает объект: успех — `ok()`, ошибки — `errors()`.
    #[func]
    fn load(dir: GString, config: Gd<GameConfig>) -> Gd<LevelData> {
        let path = PathBuf::from(
            ProjectSettings::singleton()
                .globalize_path(&dir)
                .to_string(),
        );
        let tuning = config.bind().tuning();
        let (data, errors) = match core_level::LevelData::load(&path, &tuning) {
            Ok(data) => (Some(data), Vec::new()),
            Err(ConfigError::Invalid(list)) => (None, list),
            Err(other) => (None, vec![other.to_string()]),
        };
        Gd::from_object(Self { data, errors })
    }

    /// Данные загружены и прошли проверку.
    #[func]
    fn ok(&self) -> bool {
        self.data.is_some()
    }

    /// Ошибки загрузки и проверки, по строке на ошибку, с путём до поля.
    #[func]
    fn errors(&self) -> PackedStringArray {
        self.errors.iter().map(GString::from).collect()
    }

    /// Все данные уровня деревом словарей: ключи — имена файлов (`level`, `outdoor`, `buildings`,
    /// …) и полей схемы, списки — `Array`, точки — массивы чисел. Отсутствующие `Option`-поля в
    /// словаре не появляются. Пустой словарь, если данные не загружены.
    #[func]
    fn to_dictionary(&self) -> VarDictionary {
        let Some(data) = &self.data else {
            return VarDictionary::new();
        };
        match toml::Value::try_from(data.raw()) {
            Ok(value) => to_variant(&value).to::<VarDictionary>(),
            Err(e) => {
                godot_error!("данные уровня не переводятся в словарь: {e}");
                VarDictionary::new()
            }
        }
    }

    /// Комната в точке: `{ building, level, room }`; пустой словарь, если точка не в комнате.
    #[func]
    fn room_at(&self, point: Vector3) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some(room) = self.data.as_ref().and_then(|d| d.room_at(to_vec3(point))) else {
            return out;
        };
        out.set("building", room.building);
        out.set("level", room.level);
        out.set("room", room.room);
        out
    }

    /// Поверхность под точкой (`stone`, `wood`, …, Р44); пустое имя, если под точкой ничего нет.
    #[func]
    fn surface_at(&self, point: Vector3) -> StringName {
        self.data
            .as_ref()
            .and_then(|d| d.surface_at(to_vec3(point)))
            .map_or_else(StringName::default, |s| StringName::from(surface_name(s)))
    }
}

/// Имя поверхности — как в данных.
fn surface_name(surface: Surface) -> &'static str {
    match surface {
        Surface::Stone => "stone",
        Surface::Wood => "wood",
        Surface::Metal => "metal",
        Surface::Slate => "slate",
        Surface::Water => "water",
        Surface::Carpet => "carpet",
    }
}

/// Общий перевод значения TOML в `Variant`: таблица → `Dictionary`, массив → `Array`.
fn to_variant(value: &toml::Value) -> Variant {
    match value {
        toml::Value::String(s) => s.to_variant(),
        toml::Value::Integer(i) => i.to_variant(),
        toml::Value::Float(f) => f.to_variant(),
        toml::Value::Boolean(b) => b.to_variant(),
        toml::Value::Datetime(d) => d.to_string().to_variant(),
        toml::Value::Array(items) => {
            let mut array = VarArray::new();
            for item in items {
                array.push(&to_variant(item));
            }
            array.to_variant()
        }
        toml::Value::Table(table) => {
            let mut dict = VarDictionary::new();
            for (key, item) in table {
                dict.set(key.as_str(), &to_variant(item));
            }
            dict.to_variant()
        }
    }
}
