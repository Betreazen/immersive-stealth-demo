//! Чтение папки уровня: все файлы разбираются строго, ошибки всех файлов — одним списком.

use std::path::Path;

use serde::de::DeserializeOwned;

use super::schema::{BuildingFile, RawLevel};
use crate::error::{ConfigError, ConfigResult};

/// Папка зданий внутри папки уровня.
const BUILDINGS_DIR: &str = "buildings";

/// Читает папку уровня `dir` без проверки ссылок и геометрии.
///
/// Ошибки чтения и разбора всех файлов собираются в [`ConfigError::Invalid`], по строке на файл:
/// `buildings/mansion.toml: <причина с номером строки и полем>`. Здания читаются из
/// `buildings/*.toml` в порядке имён; имя файла совпадает с id здания.
pub fn load_dir(dir: &Path) -> ConfigResult<RawLevel> {
    let mut errors = Vec::new();
    let mut read = Reader {
        dir,
        errors: &mut errors,
    };
    let level = read.file("level.toml");
    let outdoor = read.file("outdoor.toml");
    let lights = read.file("lights.toml");
    let placement = read.file("placement.toml");
    let routes = read.file("routes.toml");
    let mission = read.file("mission.toml");
    let metrics = read.file("metrics.toml");
    let buildings = read.buildings();
    match (
        level, outdoor, lights, placement, routes, mission, metrics, buildings,
    ) {
        (
            Some(level),
            Some(outdoor),
            Some(lights),
            Some(placement),
            Some(routes),
            Some(mission),
            Some(metrics),
            Some(buildings),
        ) if errors.is_empty() => Ok(RawLevel {
            level,
            outdoor,
            buildings,
            lights,
            placement,
            routes,
            mission,
            metrics,
        }),
        _ => Err(ConfigError::Invalid(errors)),
    }
}

struct Reader<'a> {
    dir: &'a Path,
    errors: &'a mut Vec<String>,
}

impl Reader<'_> {
    /// Читает и разбирает `name` (путь от папки уровня через `/`). При ошибке пишет её в список.
    fn file<T: DeserializeOwned>(&mut self, name: &str) -> Option<T> {
        let text = match std::fs::read_to_string(self.dir.join(name)) {
            Ok(text) => text,
            Err(e) => {
                self.errors.push(format!("{name}: файл не прочитан: {e}"));
                return None;
            }
        };
        toml::from_str(&text)
            .map_err(|e| {
                self.errors
                    .push(format!("{name}: {}", e.to_string().trim_end()))
            })
            .ok()
    }

    fn buildings(&mut self) -> Option<Vec<BuildingFile>> {
        let names = match building_file_names(&self.dir.join(BUILDINGS_DIR)) {
            Ok(names) => names,
            Err(e) => {
                self.errors
                    .push(format!("{BUILDINGS_DIR}/: папка не прочитана: {e}"));
                return None;
            }
        };
        let mut buildings = Vec::with_capacity(names.len());
        for stem in names {
            let name = format!("{BUILDINGS_DIR}/{stem}.toml");
            let Some(building) = self.file::<BuildingFile>(&name) else {
                continue;
            };
            if building.id != stem {
                self.errors.push(format!(
                    "{name}: id «{}» не совпадает с именем файла «{stem}»",
                    building.id
                ));
            }
            buildings.push(building);
        }
        Some(buildings)
    }
}

/// Имена файлов `*.toml` папки без расширения, по алфавиту. Другие файлы (например, `.import`)
/// пропускаются; имя не в UTF-8 — ошибка.
fn building_file_names(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if !path.extension().is_some_and(|e| e == "toml") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
            std::io::Error::other(format!("имя файла не в UTF-8: {}", path.display()))
        })?;
        names.push(stem.to_owned());
    }
    names.sort();
    Ok(names)
}
