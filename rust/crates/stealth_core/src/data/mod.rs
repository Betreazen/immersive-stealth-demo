//! Данные: загрузка и проверка настроек из TOML (ADR-0005, ADR-0006).

pub mod config;
pub mod validate;

// Домены настроек: один файл `game/data/tuning/<домен>.toml` — один модуль.
pub mod abilities;
pub mod guards;
pub mod noise;
pub mod perception;
pub mod player;
pub mod simulation;

#[cfg(test)]
mod error_texts;
