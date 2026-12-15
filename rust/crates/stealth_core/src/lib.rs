//! # stealth_core
//!
//! Правила стелс-игры без зависимости от движка: восприятие, тревога, поведение охраны, телепорт,
//! уступы, передвижение, ступени, ощущения камеры, шум и тихое убийство. Все числа приходят из
//! настроек ([`config`]).
//!
//! Слой Godot (`stealth_godot`) только переводит типы движка в типы ядра и обратно, а мир для
//! перемещений предоставляет через трейт [`traversal::SpatialQuery`].

pub mod awareness;
pub mod config;
pub mod error;
pub mod guard_brain;
pub mod hearing;
pub mod locomotion;
pub mod noise;
pub mod rng;
pub mod scheduler;
pub mod takedown;
pub mod traversal;
pub mod view_feel;
pub mod vision;

#[cfg(test)]
mod golden;
#[cfg(test)]
mod test_support;

pub use config::GameTuning;
pub use error::{ConfigError, ConfigResult};
/// Математика ядра. Реэкспорт, чтобы слой движка не расходился с ядром в версии `glam`.
pub use glam;
