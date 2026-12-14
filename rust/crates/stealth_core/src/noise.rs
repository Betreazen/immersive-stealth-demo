//! Шум: события, которые слышат охранники.
//!
//! Шум описывается радиусом слышимости. Это понятная геймдизайнеру величина: «бег слышно за 11 м».
//! Слушатель сам решает, что услышал, с учётом своей чувствительности и стен (см. [`crate::hearing`]).

use glam::Vec3;

/// Что означает шум для слушателя.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoiseMeaning {
    /// Подозрительный звук: шаги, падение, возня. Слушатель идёт проверить источник.
    Suspicious,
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
}

/// Радиус шума от приземления по скорости удара о землю. `None`, если приземление бесшумное.
pub fn landing_radius(tuning: &crate::config::LandingTuning, impact_speed: f32) -> Option<f32> {
    let excess = impact_speed - tuning.min_impact_speed;
    if excess <= 0.0 {
        return None;
    }
    let radius = (excess * tuning.radius_per_impact_speed).min(tuning.max_radius);
    (radius > 0.0).then_some(radius)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LandingTuning;

    const LANDING: LandingTuning = LandingTuning {
        min_impact_speed: 4.0,
        radius_per_impact_speed: 2.0,
        max_radius: 10.0,
    };

    #[test]
    fn soft_landing_is_silent() {
        assert_eq!(landing_radius(&LANDING, 3.9), None);
    }

    #[test]
    fn hard_landing_grows_with_speed_and_is_capped() {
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
