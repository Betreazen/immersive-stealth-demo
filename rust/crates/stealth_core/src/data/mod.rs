//! Данные: загрузка и проверка настроек из TOML (ADR-0005, ADR-0006).

pub mod config;
pub mod validate;

#[cfg(test)]
mod error_texts;
