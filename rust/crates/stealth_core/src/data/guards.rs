//! Охрана (`guards.toml`): архетипы и профили поведения.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validate::{Scope, Validate};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuardTuning {
    /// Архетип связывает профиль восприятия и профиль поведения. Сцена охранника ссылается на архетип.
    pub archetypes: BTreeMap<String, GuardArchetype>,
    pub behaviours: BTreeMap<String, BehaviourProfile>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GuardArchetype {
    pub perception: String,
    pub behaviour: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BehaviourProfile {
    pub patrol_speed: f32,
    pub investigate_speed: f32,
    pub search_speed: f32,
    pub chase_speed: f32,
    pub turn_speed_deg: f32,
    /// Услышав звук, охранник столько секунд стоит, не поворачиваясь (часть `reaction_delay`).
    pub hear_turn_delay: f32,
    /// Скорость поворота на звук и при проверке, °/с; `turn_speed_deg` — для патруля и погони.
    pub alert_turn_speed_deg: f32,
    /// Пауза «замер и смотрит» перед тем, как пойти проверять, с.
    pub reaction_delay: f32,
    /// Сколько осматривается на месте шума, с.
    pub investigate_look_time: f32,
    pub search_point_count: u32,
    pub search_radius: f32,
    pub search_point_wait: f32,
    /// Дистанция, на которой охранник хватает игрока, м.
    pub catch_distance: f32,
    /// Минимальный интервал между криками тревоги, с.
    pub shout_cooldown: f32,
    /// Дистанция, на которой точка маршрута считается достигнутой, м.
    pub arrive_distance: f32,
}

impl Validate for GuardTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        if self.archetypes.is_empty() {
            s.fail("archetypes", "нужен хотя бы один архетип");
        }
        for (id, b) in &self.behaviours {
            let mut sb = s.scope(&format!("behaviours.{id}"));
            sb.positive("patrol_speed", b.patrol_speed);
            sb.positive("investigate_speed", b.investigate_speed);
            sb.positive("search_speed", b.search_speed);
            sb.positive("chase_speed", b.chase_speed);
            sb.positive("turn_speed_deg", b.turn_speed_deg);
            sb.non_negative("hear_turn_delay", b.hear_turn_delay);
            sb.positive("alert_turn_speed_deg", b.alert_turn_speed_deg);
            sb.non_negative("reaction_delay", b.reaction_delay);
            sb.ordered(
                ("hear_turn_delay", b.hear_turn_delay),
                ("reaction_delay", b.reaction_delay),
            );
            sb.non_negative("investigate_look_time", b.investigate_look_time);
            sb.non_negative("search_radius", b.search_radius);
            sb.non_negative("search_point_wait", b.search_point_wait);
            sb.positive("catch_distance", b.catch_distance);
            sb.non_negative("shout_cooldown", b.shout_cooldown);
            sb.positive("arrive_distance", b.arrive_distance);
        }
    }
}
