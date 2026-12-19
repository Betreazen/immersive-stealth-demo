//! # stealth_godot
//!
//! Тонкий слой GDExtension над `stealth_core`. Регистрирует в Godot:
//! - `GameConfig` — настройки с доступом по пути;
//! - `StealthDirector`, `StealthSensor`, `StealthTarget` — восприятие уровня;
//! - `TraversalSolver` — телепорт, уступы, ступени, кривые перемещений и проверки места;
//! - `TakedownSolver` — выбор жертвы тихого убийства;
//! - `LevelData` — проверенные данные уровня (ADR-0001);
//! - `PlayerMotor`, `ViewFeel`, `GuardBrain`, `StealthRules` — логика персонажей и ощущения камеры.
//!
//! Правило слоя: никакой игровой логики, только перевод типов и доступ к движку.

// Макрос `#[class(init)]` gdext генерирует `base: base`; это не наш код.
#![allow(clippy::redundant_field_names)]

mod actors;
mod config;
mod convert;
mod director;
mod level;
mod perception_nodes;
mod takedown;
mod traversal;
mod variant_convert;

/// Точка входа GDExtension. `unsafe impl` требует сам контракт gdext; своих небезопасных операций
/// в крейте нет, поэтому разрешение ограничено этим модулем.
#[allow(unsafe_code)]
mod entry {
    use godot::prelude::*;

    struct StealthExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for StealthExtension {}
}
