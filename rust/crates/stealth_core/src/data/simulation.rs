//! Симуляция (`simulation.toml`): бюджет обновлений восприятия.

use serde::{Deserialize, Serialize};

use super::validate::{Scope, Validate};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SimulationTuning {
    pub perception: PerceptionBudget,
}

/// Бюджет восприятия: как часто и сколько наблюдателей обновлять за кадр.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PerceptionBudget {
    pub sensor_update_hz: f32,
    pub max_sensor_updates_per_tick: u32,
}

impl Validate for SimulationTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        let p = &self.perception;
        let mut sp = s.scope("perception");
        sp.positive("sensor_update_hz", p.sensor_update_hz);
        if p.max_sensor_updates_per_tick == 0 {
            sp.fail("max_sensor_updates_per_tick", "должно быть ≥ 1");
        }
    }
}
