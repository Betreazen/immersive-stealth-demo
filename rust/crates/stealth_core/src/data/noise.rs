//! Шум (`noise.toml`): распространение, шаги, подкат, приземление, события и классы угрозы.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validate::{Scope, Validate};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseTuning {
    pub propagation: PropagationTuning,
    pub footsteps: FootstepTuning,
    pub slide: SlideNoiseTuning,
    pub landing: LandingTuning,
    /// Радиусы дискретных событий: тихое убийство, прибытие телепорта, крик тревоги, …
    pub events: BTreeMap<String, f32>,
    /// Класс угрозы каждого подозрительного шума: шаги, приземление, события.
    pub threat: BTreeMap<String, crate::noise::NoiseThreat>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PropagationTuning {
    /// Во сколько раз сокращается радиус, если между источником и слушателем стена.
    pub occlusion_factor: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FootstepTuning {
    /// Доля скорости ходьбы, ниже которой игрок считается стоящим (шагов нет).
    pub min_speed_ratio: f32,
    pub slow_walk_stride: f32,
    pub walk_stride: f32,
    pub run_stride: f32,
    pub crouch_stride: f32,
    pub slow_walk_radius: f32,
    pub walk_radius: f32,
    pub run_radius: f32,
    pub crouch_radius: f32,
}

/// Шум подката: первый — в момент начала, дальше — через каждые `interval` метров.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SlideNoiseTuning {
    pub radius: f32,
    /// Путь между шумами подката, м.
    pub interval: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LandingTuning {
    /// Высота падения от вершины полёта (м), начиная с которой приземление шумит.
    pub min_fall_height: f32,
    /// Радиус шума на метр падения сверх порога.
    pub radius_per_meter: f32,
    pub max_radius: f32,
}

impl Validate for NoiseTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        s.scope("propagation")
            .unit("occlusion_factor", self.propagation.occlusion_factor);
        let f = &self.footsteps;
        let mut sf = s.scope("footsteps");
        sf.unit("min_speed_ratio", f.min_speed_ratio);
        sf.positive("slow_walk_stride", f.slow_walk_stride);
        sf.positive("walk_stride", f.walk_stride);
        sf.positive("run_stride", f.run_stride);
        sf.positive("crouch_stride", f.crouch_stride);
        sf.non_negative("slow_walk_radius", f.slow_walk_radius);
        sf.non_negative("walk_radius", f.walk_radius);
        sf.non_negative("run_radius", f.run_radius);
        sf.non_negative("crouch_radius", f.crouch_radius);
        let sd = &self.slide;
        let mut ssd = s.scope("slide");
        ssd.non_negative("radius", sd.radius);
        ssd.positive("interval", sd.interval);
        let l = &self.landing;
        let mut sl = s.scope("landing");
        sl.non_negative("min_fall_height", l.min_fall_height);
        sl.non_negative("radius_per_meter", l.radius_per_meter);
        sl.non_negative("max_radius", l.max_radius);
        for kind in crate::noise::NoiseEvent::REQUIRED_EVENTS {
            match self.events.get(kind.key()) {
                Some(r) => s.scope("events").non_negative(kind.key(), *r),
                None => s.fail(
                    "events",
                    format!("нет радиуса для события «{}»", kind.key()),
                ),
            }
        }
        for kind in crate::noise::threat_kinds() {
            if !self.threat.contains_key(kind) {
                s.fail("threat", format!("нет класса угрозы для шума «{kind}»"));
            }
        }
        for kind in self.threat.keys() {
            if !crate::noise::threat_kinds().any(|k| k == kind) {
                s.fail("threat", format!("неизвестный шум «{kind}»"));
            }
        }
    }
}
