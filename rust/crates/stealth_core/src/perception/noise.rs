//! Шум: события, которые слышат охранники.
//!
//! Шум описывается радиусом слышимости. Это понятная геймдизайнеру величина: «бег слышно за 11 м».
//! Слушатель сам решает, что услышал, с учётом своей чувствительности и стен (см. [`crate::hearing`]).
//!
//! У каждого подозрительного шума есть класс угрозы (`noise.toml` → `[threat]`). Минорный звук (шаги,
//! приземление) — это «что-то»: охранник оборачивается и может пойти проверить, но тревогу и поиск
//! звук не поднимает. Мажорный (падение тела) — это «кто-то»: осознанный риск (Dishonored: «неугрожающие»
//! и «угрожающие» звуки).

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Класс угрозы подозрительного шума.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoiseThreat {
    /// «Что-то»: подозрение не выше `minor_cap`, внимание переключается не чаще `refocus_interval`.
    Minor,
    /// «Кто-то»: может довести до поиска.
    Major,
}

/// Что означает шум для слушателя.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoiseMeaning {
    /// Подозрительный звук: шаги, падение, возня. Слушатель идёт проверить источник.
    Suspicious { threat: NoiseThreat },
    /// Тревога от союзника: крик «нарушитель там». Несёт место, где видели нарушителя.
    Alarm { intruder_at: Vec3 },
}

/// Единичное шумовое событие в мире.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    pub position: Vec3,
    pub radius: f32,
    pub meaning: NoiseMeaning,
}

/// Дискретные шумовые события, радиусы которых задаются в `noise.toml` → `[events]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoiseEvent {
    Takedown,
    BlinkArrival,
    BodyFall,
    Shout,
}

impl NoiseEvent {
    /// События, без радиуса которых конфигурация считается неполной.
    pub const REQUIRED_EVENTS: [Self; 4] = [
        Self::Takedown,
        Self::BlinkArrival,
        Self::BodyFall,
        Self::Shout,
    ];

    /// Ключ события в файле настроек и в API для Godot.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Takedown => "takedown",
            Self::BlinkArrival => "blink_arrival",
            Self::BodyFall => "body_fall",
            Self::Shout => "shout",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::REQUIRED_EVENTS.into_iter().find(|e| e.key() == key)
    }

    /// Шум события — подозрительный звук (с классом угрозы), а не крик тревоги.
    pub const fn is_suspicious(self) -> bool {
        !matches!(self, Self::Shout)
    }
}

/// Шумы тела игрока (`StealthDirector.emit_noise`): у каждого должен быть класс угрозы.
pub const BODY_NOISE_KINDS: [&str; 3] = ["footstep", "landing", "slide"];

/// Все виды подозрительных шумов, которым `noise.toml` → `[threat]` обязан задать класс угрозы.
pub fn threat_kinds() -> impl Iterator<Item = &'static str> {
    BODY_NOISE_KINDS.into_iter().chain(
        NoiseEvent::REQUIRED_EVENTS
            .into_iter()
            .filter(|e| e.is_suspicious())
            .map(NoiseEvent::key),
    )
}

/// Радиус шума от приземления по высоте падения от вершины полёта, м. `None`, если приземление
/// бесшумное (обычный прыжок на тот же уровень).
pub fn landing_radius(tuning: &crate::config::LandingTuning, fall_height: f32) -> Option<f32> {
    let excess = fall_height - tuning.min_fall_height;
    if excess <= 0.0 {
        return None;
    }
    let radius = (excess * tuning.radius_per_meter).min(tuning.max_radius);
    (radius > 0.0).then_some(radius)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LandingTuning;

    const LANDING: LandingTuning = LandingTuning {
        min_fall_height: 4.0,
        radius_per_meter: 2.0,
        max_radius: 10.0,
    };

    #[test]
    fn soft_landing_is_silent() {
        assert_eq!(landing_radius(&LANDING, 3.9), None);
    }

    #[test]
    fn hard_landing_grows_with_height_and_is_capped() {
        assert_eq!(landing_radius(&LANDING, 5.0), Some(2.0));
        assert_eq!(landing_radius(&LANDING, 100.0), Some(10.0));
    }

    #[test]
    fn event_keys_round_trip() {
        for e in NoiseEvent::REQUIRED_EVENTS {
            assert_eq!(NoiseEvent::parse(e.key()), Some(e));
        }
        assert_eq!(NoiseEvent::parse("nope"), None);
    }
}
