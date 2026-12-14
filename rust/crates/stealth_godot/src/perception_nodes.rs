//! Узлы восприятия, которые ставятся в сцены: датчик наблюдателя и цель.

use std::collections::BTreeSet;

use godot::classes::{INode3D, Node3D};
use godot::prelude::*;
use stealth_core::awareness::{AwarenessModel, AwarenessSnapshot, AwarenessState, Stimulus};

use crate::convert::to_vector3;

/// Глаза и уши наблюдателя. Ставится в сцену охранника на уровне глаз, смотрит по −Z.
///
/// Хранит модель осведомлённости. Обновляет её `StealthDirector` по своему расписанию, а поведение
/// охранника только читает состояние (опрос, без обратных вызовов во время такта директора).
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct StealthSensor {
    base: Base<Node3D>,
    /// Архетип из `guards.toml`: определяет профиль восприятия.
    #[export]
    archetype: StringName,
    /// Выключенный датчик ничего не видит и не слышит (охранник обезврежен).
    #[var]
    #[init(val = true)]
    active: bool,
    pub(crate) model: AwarenessModel,
    pub(crate) pending: Vec<Stimulus>,
    pub(crate) last_update_time: Option<f64>,
    pub(crate) known_bodies: BTreeSet<i64>,
}

#[godot_api]
impl INode3D for StealthSensor {}

#[godot_api]
impl StealthSensor {
    #[constant]
    const STATE_UNAWARE: i64 = AwarenessState::Unaware.code();
    #[constant]
    const STATE_SUSPICIOUS: i64 = AwarenessState::Suspicious.code();
    #[constant]
    const STATE_ALERTED: i64 = AwarenessState::Alerted.code();
    #[constant]
    const STATE_SEARCHING: i64 = AwarenessState::Searching.code();

    /// Код состояния: 0 — спокоен, 1 — настороже, 2 — тревога, 3 — поиск.
    #[func]
    fn state(&self) -> i64 {
        self.model.snapshot().state.code()
    }

    #[func]
    fn suspicion(&self) -> f32 {
        self.model.snapshot().suspicion
    }

    #[func]
    fn has_focus(&self) -> bool {
        self.model.snapshot().focus.is_some()
    }

    /// Куда направлено внимание. Имеет смысл, только если `has_focus()`.
    #[func]
    fn focus(&self) -> Vector3 {
        self.model
            .snapshot()
            .focus
            .map(to_vector3)
            .unwrap_or(Vector3::ZERO)
    }

    #[func]
    fn sees_intruder(&self) -> bool {
        self.model.snapshot().sees_intruder
    }

    #[func]
    fn get_archetype_id(&self) -> StringName {
        self.archetype.clone()
    }
}

impl StealthSensor {
    pub fn snapshot(&self) -> AwarenessSnapshot {
        self.model.snapshot()
    }

    pub fn archetype_id(&self) -> String {
        self.archetype.to_string()
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// То, что может увидеть наблюдатель: игрок или тело.
///
/// Точки проверки видимости — дочерние `Node3D` (`Head`, `Chest`, …). Их веса задаёт профиль цели
/// в `perception.toml`; точки с именами, которых нет в профиле, не учитываются.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct StealthTarget {
    base: Base<Node3D>,
    /// Профиль цели из `perception.toml` → `[targets.*]`.
    #[export]
    profile: StringName,
    /// Текущая заметность. Игрок обновляет её каждый кадр по стойке и походке.
    #[var]
    #[init(val = 1.0)]
    exposure: f32,
    #[var]
    #[init(val = true)]
    active: bool,
}

#[godot_api]
impl INode3D for StealthTarget {}

#[godot_api]
impl StealthTarget {}

impl StealthTarget {
    pub fn profile_id(&self) -> String {
        self.profile.to_string()
    }

    pub fn current_exposure(&self) -> f32 {
        self.exposure
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Точки проверки видимости: имя узла и мировая позиция.
    pub fn sample_points(&self) -> Vec<(String, Vector3)> {
        self.base()
            .get_children()
            .iter_shared()
            .filter_map(|child| child.try_cast::<Node3D>().ok())
            .map(|n| (n.get_name().to_string(), n.get_global_position()))
            .collect()
    }
}
