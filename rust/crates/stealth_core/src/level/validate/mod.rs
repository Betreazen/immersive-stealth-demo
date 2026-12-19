//! Проверка данных уровня (ADR-0001, «Проверка в ядре»): ссылки, геометрия, земля и уличные
//! лестницы, правила игрока из настроек, вода. Все ошибки собираются одним списком с путём до поля:
//! `buildings/warehouse.toml: entrances[0] "warehouse.v1".door: нет двери «warehouse.d9» …`.

mod geometry;
mod ground;
mod index;
mod player;
mod points;
mod references;
mod water;

use super::schema::RawLevel;
use crate::config::{GameTuning, Validator};
use crate::error::ConfigResult;

pub use references::MAX_KEYS;

/// Проверяет ссылки, геометрию, землю, правила игрока и воду. Ошибки — списком с путём до поля.
pub fn validate(raw: &RawLevel, tuning: &GameTuning) -> ConfigResult<()> {
    let mut v = Validator::default();
    let index = index::Index::build(raw, &mut v);
    references::check(raw, &index, tuning, &mut v);
    geometry::check(&raw.buildings, tuning, &mut v);
    points::check(raw, &mut v);
    player::check(raw, tuning, &mut v);
    water::check(raw, tuning, &mut v);
    ground::check(raw, tuning, &mut v);
    v.finish()
}

/// Путь до записи списка: `buildings/warehouse.toml: entrances[0] "warehouse.v1"`.
fn at(file: &str, list: &str, i: usize, id: &str) -> String {
    format!("{file}: {list}[{i}] \"{id}\"")
}

/// Файл здания по его id.
fn building_file(id: &str) -> String {
    format!("buildings/{id}.toml")
}
