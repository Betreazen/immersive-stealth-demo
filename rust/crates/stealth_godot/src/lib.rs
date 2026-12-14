//! # stealth_godot
//!
//! Тонкий слой GDExtension над `stealth_core`. Регистрирует в Godot:
//! - `GameConfig` и виды разделов настроек;
//! - `StealthDirector`, `StealthSensor`, `StealthTarget` — восприятие уровня;
//! - `TraversalSolver` — телепорт, уступы и проверки места;
//! - `PlayerMotor`, `GuardBrain`, `StealthRules` — логика персонажей.
//!
//! Правило слоя: никакой игровой логики, только перевод типов и доступ к движку.

// Макрос `#[class(init)]` gdext генерирует `base: base`; это не наш код.
#![allow(clippy::redundant_field_names)]

mod actors;
mod config;
mod convert;
mod director;
mod perception_nodes;
mod traversal;

/// Точка входа GDExtension. `unsafe impl` требует сам контракт gdext; своих небезопасных операций
/// в крейте нет, поэтому разрешение ограничено этим модулем.
#[allow(unsafe_code)]
mod entry {
    use godot::prelude::*;

    struct StealthExtension;

    #[gdextension]
    unsafe impl ExtensionLibrary for StealthExtension {}
}
