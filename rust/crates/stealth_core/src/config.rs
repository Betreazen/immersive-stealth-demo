//! Схема настроек игры.
//!
//! Все числа баланса и ощущений живут в TOML-файлах (`game/data/tuning/*.toml`), а не в коде.
//! Каждый файл — один домен (`player`, `perception`, …). Поля обязательны: значения по умолчанию в коде
//! нет, поэтому забытое поле — ошибка загрузки, а не тихое «0». Неизвестные поля тоже ошибка
//! (`deny_unknown_fields`), чтобы опечатка в имени не терялась.
//!
//! Единицы в данных — человеческие: метры, секунды, градусы. Перевод в радианы делают методы-хелперы.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::error::{ConfigError, ConfigResult};

/// Имена файлов доменов. Это часть схемы: загрузчик ищет `<имя>.toml` в каталоге настроек.
pub const DOMAIN_FILES: [&str; 6] = [
    "player",
    "perception",
    "noise",
    "guards",
    "abilities",
    "simulation",
];

/// Все настройки игры, собранные из файлов доменов.
#[derive(Debug, Clone, PartialEq)]
pub struct GameTuning {
    pub player: PlayerTuning,
    pub perception: PerceptionTuning,
    pub noise: NoiseTuning,
    pub guards: GuardTuning,
    pub abilities: AbilityTuning,
    pub simulation: SimulationTuning,
}

impl GameTuning {
    /// Собирает настройки, запрашивая текст каждого домена у `read`.
    ///
    /// `read` получает имя домена (без расширения) и возвращает содержимое файла. Так ядро не знает,
    /// откуда берутся файлы: из `res://` в игре или с диска в тестах.
    pub fn load_with<F>(mut read: F) -> ConfigResult<Self>
    where
        F: FnMut(&str) -> Result<String, String>,
    {
        let mut text = |domain: &str| {
            read(domain).map_err(|reason| ConfigError::Read {
                domain: domain.to_owned(),
                reason,
            })
        };
        let tuning = Self {
            player: parse("player", &text("player")?)?,
            perception: parse("perception", &text("perception")?)?,
            noise: parse("noise", &text("noise")?)?,
            guards: parse("guards", &text("guards")?)?,
            abilities: parse("abilities", &text("abilities")?)?,
            simulation: parse("simulation", &text("simulation")?)?,
        };
        tuning.validate()?;
        Ok(tuning)
    }

    /// Проверяет диапазоны и связи между полями. Вызывается при каждой загрузке.
    pub fn validate(&self) -> ConfigResult<()> {
        let mut v = Validator::default();
        self.player.validate(&mut v.scope("player"));
        self.perception.validate(&mut v.scope("perception"));
        self.noise.validate(&mut v.scope("noise"));
        self.guards.validate(&mut v.scope("guards"));
        self.abilities.validate(&mut v.scope("abilities"));
        self.simulation.validate(&mut v.scope("simulation"));
        self.validate_cross_references(&mut v);
        v.finish()
    }

    fn validate_cross_references(&self, v: &mut Validator) {
        for (id, archetype) in &self.guards.archetypes {
            let mut s = v.scope(&format!("guards.archetypes.{id}"));
            if !self.perception.profiles.contains_key(&archetype.perception) {
                s.fail(
                    "perception",
                    format!("нет профиля восприятия «{}»", archetype.perception),
                );
            }
            if !self.guards.behaviours.contains_key(&archetype.behaviour) {
                s.fail(
                    "behaviour",
                    format!("нет профиля поведения «{}»", archetype.behaviour),
                );
            }
        }
    }

    /// Профиль архетипа охранника по идентификатору.
    pub fn archetype(&self, id: &str) -> ConfigResult<&GuardArchetype> {
        self.guards
            .archetypes
            .get(id)
            .ok_or_else(|| ConfigError::UnknownId {
                kind: "архетип охранника",
                id: id.to_owned(),
            })
    }

    pub fn perception_profile(&self, id: &str) -> ConfigResult<&PerceptionProfile> {
        self.perception
            .profiles
            .get(id)
            .ok_or_else(|| ConfigError::UnknownId {
                kind: "профиль восприятия",
                id: id.to_owned(),
            })
    }

    pub fn behaviour_profile(&self, id: &str) -> ConfigResult<&BehaviourProfile> {
        self.guards
            .behaviours
            .get(id)
            .ok_or_else(|| ConfigError::UnknownId {
                kind: "профиль поведения",
                id: id.to_owned(),
            })
    }

    pub fn target_profile(&self, id: &str) -> ConfigResult<&TargetProfile> {
        self.perception
            .targets
            .get(id)
            .ok_or_else(|| ConfigError::UnknownId {
                kind: "профиль цели восприятия",
                id: id.to_owned(),
            })
    }
}

fn parse<T: for<'de> Deserialize<'de>>(domain: &str, text: &str) -> ConfigResult<T> {
    toml::from_str(text).map_err(|e| ConfigError::Parse {
        domain: domain.to_owned(),
        reason: e.to_string(),
    })
}

// ---------------------------------------------------------------------------------------------
// player.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerTuning {
    pub body: BodyTuning,
    pub locomotion: LocomotionTuning,
    pub camera: CameraTuning,
    pub exposure: ExposureTuning,
}

/// Размеры тела игрока. Капсула, глаза и приседание.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyTuning {
    pub radius: f32,
    pub stand_height: f32,
    pub crouch_height: f32,
    pub stand_eye_height: f32,
    pub crouch_eye_height: f32,
    /// Время перехода между стойками, с.
    pub stance_transition_time: f32,
}

impl BodyTuning {
    pub fn height(&self, crouching: bool) -> f32 {
        if crouching {
            self.crouch_height
        } else {
            self.stand_height
        }
    }

    pub fn eye_height(&self, crouching: bool) -> f32 {
        if crouching {
            self.crouch_eye_height
        } else {
            self.stand_eye_height
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocomotionTuning {
    pub walk_speed: f32,
    pub run_speed: f32,
    pub crouch_speed: f32,
    pub ground_acceleration: f32,
    pub ground_deceleration: f32,
    pub air_acceleration: f32,
    pub jump_velocity: f32,
    pub max_fall_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraTuning {
    pub fov_deg: f32,
    /// Радиан поворота на пиксель движения мыши.
    pub mouse_sensitivity: f32,
    pub pitch_limit_deg: f32,
    pub lean_distance: f32,
    pub lean_roll_deg: f32,
    /// Скорость сглаживания наклона, 1/с.
    pub lean_speed: f32,
}

/// Насколько игрока легко заметить в разных состояниях (множитель к скорости набора подозрения).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposureTuning {
    pub standing: f32,
    pub crouching: f32,
    /// Добавка к заметности на бегу.
    pub running_bonus: f32,
    /// Множитель заметности, пока игрок висит на уступе.
    pub hanging: f32,
    /// Во время рывка телепорта и подъёма на уступ.
    pub traversing: f32,
    /// Пока управление заблокировано (тихое убийство).
    pub locked: f32,
}

// ---------------------------------------------------------------------------------------------
// perception.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerceptionTuning {
    /// Профили восприятия наблюдателей (охранник, цель миссии, …).
    pub profiles: BTreeMap<String, PerceptionProfile>,
    /// Профили того, кого видят: игрок, тело.
    pub targets: BTreeMap<String, TargetProfile>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerceptionProfile {
    pub vision: VisionTuning,
    pub hearing: HearingTuning,
    pub awareness: AwarenessTuning,
}

/// Зрение: ближний широкий конус, дальний узкий конус и «чутьё» вплотную со всех сторон.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisionTuning {
    pub near_range: f32,
    pub near_half_angle_deg: f32,
    /// Подозрение в секунду при полностью видимой цели в ближнем конусе.
    pub near_gain: f32,
    pub far_range: f32,
    pub far_half_angle_deg: f32,
    /// Подозрение в секунду на ближней границе дальнего конуса; к дальней границе падает до нуля.
    pub far_gain: f32,
    pub peripheral_range: f32,
    pub peripheral_gain: f32,
}

impl VisionTuning {
    pub fn max_range(&self) -> f32 {
        self.near_range
            .max(self.far_range)
            .max(self.peripheral_range)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HearingTuning {
    /// Множитель к радиусу слышимости шумов.
    pub sensitivity: f32,
    /// Подозрение, добавляемое шумом интенсивности 1 (у самого источника).
    pub gain: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AwarenessTuning {
    /// С этого уровня подозрения охранник настораживается и идёт проверять.
    pub suspicious_threshold: f32,
    /// На этом уровне охранник поднимает тревогу.
    pub alert_threshold: f32,
    /// Ниже этого уровня настороженный охранник успокаивается.
    pub calm_threshold: f32,
    /// Сколько секунд после последнего раздражителя подозрение не убывает.
    pub decay_delay: f32,
    /// Скорость убывания подозрения, ед./с.
    pub decay_rate: f32,
    /// Через сколько секунд без визуального контакта тревога переходит в поиск.
    pub lose_target_time: f32,
    /// Длительность поиска, с.
    pub search_duration: f32,
    /// Уровень подозрения после окончания поиска.
    pub post_search_suspicion: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetProfile {
    /// Веса точек цели по именам узлов-меток. Сумма весов — полная видимость.
    pub samples: BTreeMap<String, f32>,
    /// Что значит увидеть эту цель.
    pub kind: TargetKind,
    /// Для тел: доля видимости, начиная с которой тело считается обнаруженным.
    pub discovery_visibility: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    /// Нарушитель: зрение копит подозрение.
    Intruder,
    /// Тело: обнаружение сразу запускает поиск и тревогу.
    Body,
}

// ---------------------------------------------------------------------------------------------
// noise.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoiseTuning {
    pub propagation: PropagationTuning,
    pub footsteps: FootstepTuning,
    pub landing: LandingTuning,
    /// Радиусы дискретных событий: тихое убийство, прибытие телепорта, крик тревоги, …
    pub events: BTreeMap<String, f32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropagationTuning {
    /// Во сколько раз сокращается радиус, если между источником и слушателем стена.
    pub occlusion_factor: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FootstepTuning {
    /// Доля скорости ходьбы, ниже которой игрок считается стоящим (шагов нет).
    pub min_speed_ratio: f32,
    pub walk_stride: f32,
    pub run_stride: f32,
    pub crouch_stride: f32,
    pub walk_radius: f32,
    pub run_radius: f32,
    pub crouch_radius: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LandingTuning {
    /// Скорость удара о землю (м/с), начиная с которой приземление шумит.
    pub min_impact_speed: f32,
    pub radius_per_impact_speed: f32,
    pub max_radius: f32,
}

// ---------------------------------------------------------------------------------------------
// guards.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardTuning {
    /// Архетип связывает профиль восприятия и профиль поведения. Сцена охранника ссылается на архетип.
    pub archetypes: BTreeMap<String, GuardArchetype>,
    pub behaviours: BTreeMap<String, BehaviourProfile>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuardArchetype {
    pub perception: String,
    pub behaviour: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BehaviourProfile {
    pub patrol_speed: f32,
    pub investigate_speed: f32,
    pub search_speed: f32,
    pub chase_speed: f32,
    pub turn_speed_deg: f32,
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

// ---------------------------------------------------------------------------------------------
// abilities.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityTuning {
    pub blink: BlinkTuning,
    pub ledge: LedgeTuning,
    pub mantle: MantleTuning,
    pub takedown: TakedownTuning,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlinkTuning {
    pub max_range: f32,
    pub min_range: f32,
    pub cooldown: f32,
    pub travel_time: f32,
    pub fov_kick_deg: f32,
    /// Если прицел заканчивается в воздухе, а пол ниже не дальше этого, игрок встаёт на пол.
    pub ground_snap_distance: f32,
    /// На сколько метров выше точки попадания в стену телепорт «дотягивает» игрока на верх уступа.
    pub climb_allowance: f32,
    pub backoff_step: f32,
    pub max_backoff_steps: u32,
}

/// Общие правила уступов: и для телепорта, и для обычного забирания.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgeTuning {
    /// Поверхность считается полом, если нормаль смотрит вверх хотя бы настолько (y нормали).
    pub floor_min_normal_y: f32,
    /// Насколько вглубь уступа встаёт игрок после подъёма, м.
    pub inset: f32,
    /// Как высоко над точкой касания стены искать верх уступа, м.
    pub search_height: f32,
    /// Максимальная высота края над ступнями, за которую можно зацепиться руками, м.
    pub hang_reach: f32,
    /// На сколько ниже края оказываются ступни в висе, м.
    pub hang_drop: f32,
    /// Зазор между телом и поверхностью при проверках размещения, м. Защищает от ложных пересечений
    /// с полом, на котором тело стоит.
    pub surface_skin: f32,
    /// Насколько грань стены под краем может отступать от точки касания, чтобы верх считался
    /// продолжением этой же стены (а не полом за тонким забором), м.
    pub face_tolerance: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MantleTuning {
    pub forward_reach: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub duration: f32,
    pub from_hang_duration: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakedownTuning {
    pub max_distance: f32,
    /// Полуугол сектора за спиной жертвы, из которого возможно тихое убийство.
    pub behind_half_angle_deg: f32,
    pub duration: f32,
    /// Состояния тревоги жертвы, в которых тихое убийство возможно.
    pub allowed_states: Vec<crate::awareness::AwarenessState>,
}

// ---------------------------------------------------------------------------------------------
// simulation.toml
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimulationTuning {
    pub perception: PerceptionBudget,
}

/// Бюджет восприятия: как часто и сколько наблюдателей обновлять за кадр.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PerceptionBudget {
    pub sensor_update_hz: f32,
    pub max_sensor_updates_per_tick: u32,
}

// ---------------------------------------------------------------------------------------------
// Валидация
// ---------------------------------------------------------------------------------------------

/// Собирает все ошибки сразу, чтобы геймдизайнер видел полный список, а не по одной за запуск.
#[derive(Default)]
pub struct Validator {
    problems: Vec<String>,
}

impl Validator {
    pub fn scope(&mut self, path: &str) -> Scope<'_> {
        Scope {
            v: self,
            path: path.to_owned(),
        }
    }

    pub fn finish(self) -> ConfigResult<()> {
        if self.problems.is_empty() {
            Ok(())
        } else {
            Err(ConfigError::Invalid(self.problems))
        }
    }
}

pub struct Scope<'a> {
    v: &'a mut Validator,
    path: String,
}

impl Scope<'_> {
    pub fn scope(&mut self, child: &str) -> Scope<'_> {
        Scope {
            path: format!("{}.{child}", self.path),
            v: self.v,
        }
    }

    pub fn fail(&mut self, field: &str, message: impl Into<String>) {
        self.v
            .problems
            .push(format!("{}.{field}: {}", self.path, message.into()));
    }

    pub fn positive(&mut self, field: &str, value: f32) {
        if !(value.is_finite() && value > 0.0) {
            self.fail(field, format!("должно быть > 0, сейчас {value}"));
        }
    }

    pub fn non_negative(&mut self, field: &str, value: f32) {
        if !(value.is_finite() && value >= 0.0) {
            self.fail(field, format!("должно быть ≥ 0, сейчас {value}"));
        }
    }

    pub fn unit(&mut self, field: &str, value: f32) {
        if !(value.is_finite() && (0.0..=1.0).contains(&value)) {
            self.fail(field, format!("должно быть в [0, 1], сейчас {value}"));
        }
    }

    pub fn angle(&mut self, field: &str, degrees: f32, max: f32) {
        if !(degrees.is_finite() && degrees > 0.0 && degrees <= max) {
            self.fail(
                field,
                format!("угол должен быть в (0, {max}]°, сейчас {degrees}"),
            );
        }
    }

    pub fn less(&mut self, lower: (&str, f32), upper: (&str, f32)) {
        if lower.1 >= upper.1 {
            self.fail(
                upper.0,
                format!("должно быть > {} ({} ≥ {})", lower.0, lower.1, upper.1),
            );
        }
    }

    pub fn ordered(&mut self, lower: (&str, f32), upper: (&str, f32)) {
        if lower.1 > upper.1 {
            self.fail(
                upper.0,
                format!("должно быть ≥ {} ({} > {})", lower.0, lower.1, upper.1),
            );
        }
    }
}

trait Validate {
    fn validate(&self, s: &mut Scope<'_>);
}

impl PlayerTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        let b = &self.body;
        let mut sb = s.scope("body");
        sb.positive("radius", b.radius);
        sb.positive("stand_height", b.stand_height);
        sb.positive("crouch_height", b.crouch_height);
        sb.ordered(
            ("crouch_height", b.crouch_height),
            ("stand_height", b.stand_height),
        );
        sb.ordered(
            ("radius*2", b.radius * 2.0),
            ("crouch_height", b.crouch_height),
        );
        sb.ordered(
            ("crouch_eye_height", b.crouch_eye_height),
            ("stand_eye_height", b.stand_eye_height),
        );
        sb.ordered(
            ("stand_eye_height", b.stand_eye_height),
            ("stand_height", b.stand_height),
        );
        sb.ordered(
            ("crouch_eye_height", b.crouch_eye_height),
            ("crouch_height", b.crouch_height),
        );
        sb.positive("stance_transition_time", b.stance_transition_time);

        let l = &self.locomotion;
        let mut sl = s.scope("locomotion");
        sl.positive("walk_speed", l.walk_speed);
        sl.positive("run_speed", l.run_speed);
        sl.positive("crouch_speed", l.crouch_speed);
        sl.ordered(("walk_speed", l.walk_speed), ("run_speed", l.run_speed));
        sl.positive("ground_acceleration", l.ground_acceleration);
        sl.positive("ground_deceleration", l.ground_deceleration);
        sl.non_negative("air_acceleration", l.air_acceleration);
        sl.positive("jump_velocity", l.jump_velocity);
        sl.positive("max_fall_speed", l.max_fall_speed);

        let c = &self.camera;
        let mut sc = s.scope("camera");
        sc.angle("fov_deg", c.fov_deg, 179.0);
        sc.positive("mouse_sensitivity", c.mouse_sensitivity);
        sc.angle("pitch_limit_deg", c.pitch_limit_deg, 89.9);
        sc.non_negative("lean_distance", c.lean_distance);
        sc.non_negative("lean_roll_deg", c.lean_roll_deg);
        sc.positive("lean_speed", c.lean_speed);

        let e = &self.exposure;
        let mut se = s.scope("exposure");
        se.non_negative("standing", e.standing);
        se.non_negative("crouching", e.crouching);
        se.non_negative("running_bonus", e.running_bonus);
        se.non_negative("hanging", e.hanging);
        se.non_negative("traversing", e.traversing);
        se.non_negative("locked", e.locked);
    }
}

impl Validate for VisionTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        s.positive("near_range", self.near_range);
        s.angle("near_half_angle_deg", self.near_half_angle_deg, 180.0);
        s.non_negative("near_gain", self.near_gain);
        s.ordered(
            ("near_range", self.near_range),
            ("far_range", self.far_range),
        );
        s.angle("far_half_angle_deg", self.far_half_angle_deg, 180.0);
        s.non_negative("far_gain", self.far_gain);
        s.non_negative("peripheral_range", self.peripheral_range);
        s.non_negative("peripheral_gain", self.peripheral_gain);
    }
}

impl Validate for AwarenessTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        s.unit("calm_threshold", self.calm_threshold);
        s.unit("suspicious_threshold", self.suspicious_threshold);
        s.unit("alert_threshold", self.alert_threshold);
        s.ordered(
            ("calm_threshold", self.calm_threshold),
            ("suspicious_threshold", self.suspicious_threshold),
        );
        s.ordered(
            ("suspicious_threshold", self.suspicious_threshold),
            ("alert_threshold", self.alert_threshold),
        );
        s.non_negative("decay_delay", self.decay_delay);
        s.positive("decay_rate", self.decay_rate);
        s.positive("lose_target_time", self.lose_target_time);
        s.positive("search_duration", self.search_duration);
        s.unit("post_search_suspicion", self.post_search_suspicion);
        // Строго меньше: иначе по окончании поиска охранник сразу начнёт новый поиск и не успокоится.
        s.less(
            ("post_search_suspicion", self.post_search_suspicion),
            ("alert_threshold", self.alert_threshold),
        );
    }
}

impl PerceptionTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        if self.profiles.is_empty() {
            s.fail("profiles", "нужен хотя бы один профиль");
        }
        for (id, p) in &self.profiles {
            let mut sp = s.scope(&format!("profiles.{id}"));
            p.vision.validate(&mut sp.scope("vision"));
            let mut sh = sp.scope("hearing");
            sh.non_negative("sensitivity", p.hearing.sensitivity);
            sh.non_negative("gain", p.hearing.gain);
            p.awareness.validate(&mut sp.scope("awareness"));
        }
        for (id, t) in &self.targets {
            let mut st = s.scope(&format!("targets.{id}"));
            if t.samples.is_empty() {
                st.fail("samples", "нужна хотя бы одна точка");
            }
            for (name, weight) in &t.samples {
                st.positive(&format!("samples.{name}"), *weight);
            }
            st.unit("discovery_visibility", t.discovery_visibility);
        }
    }
}

impl NoiseTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        s.scope("propagation")
            .unit("occlusion_factor", self.propagation.occlusion_factor);
        let f = &self.footsteps;
        let mut sf = s.scope("footsteps");
        sf.unit("min_speed_ratio", f.min_speed_ratio);
        sf.positive("walk_stride", f.walk_stride);
        sf.positive("run_stride", f.run_stride);
        sf.positive("crouch_stride", f.crouch_stride);
        sf.non_negative("walk_radius", f.walk_radius);
        sf.non_negative("run_radius", f.run_radius);
        sf.non_negative("crouch_radius", f.crouch_radius);
        let l = &self.landing;
        let mut sl = s.scope("landing");
        sl.non_negative("min_impact_speed", l.min_impact_speed);
        sl.non_negative("radius_per_impact_speed", l.radius_per_impact_speed);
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
    }
}

impl GuardTuning {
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
            sb.non_negative("reaction_delay", b.reaction_delay);
            sb.non_negative("investigate_look_time", b.investigate_look_time);
            sb.non_negative("search_radius", b.search_radius);
            sb.non_negative("search_point_wait", b.search_point_wait);
            sb.positive("catch_distance", b.catch_distance);
            sb.non_negative("shout_cooldown", b.shout_cooldown);
            sb.positive("arrive_distance", b.arrive_distance);
        }
    }
}

impl AbilityTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        let b = &self.blink;
        let mut sb = s.scope("blink");
        sb.positive("max_range", b.max_range);
        sb.non_negative("min_range", b.min_range);
        sb.ordered(("min_range", b.min_range), ("max_range", b.max_range));
        sb.non_negative("cooldown", b.cooldown);
        sb.positive("travel_time", b.travel_time);
        sb.non_negative("fov_kick_deg", b.fov_kick_deg);
        sb.non_negative("ground_snap_distance", b.ground_snap_distance);
        sb.non_negative("climb_allowance", b.climb_allowance);
        sb.positive("backoff_step", b.backoff_step);

        let l = &self.ledge;
        let mut sl = s.scope("ledge");
        sl.unit("floor_min_normal_y", l.floor_min_normal_y);
        sl.positive("floor_min_normal_y", l.floor_min_normal_y);
        sl.positive("inset", l.inset);
        sl.positive("search_height", l.search_height);
        sl.positive("hang_reach", l.hang_reach);
        sl.positive("hang_drop", l.hang_drop);
        sl.ordered(("hang_drop", l.hang_drop), ("hang_reach", l.hang_reach));
        sl.positive("surface_skin", l.surface_skin);
        sl.positive("face_tolerance", l.face_tolerance);

        let m = &self.mantle;
        let mut sm = s.scope("mantle");
        sm.positive("forward_reach", m.forward_reach);
        sm.non_negative("min_height", m.min_height);
        sm.ordered(("min_height", m.min_height), ("max_height", m.max_height));
        sm.positive("duration", m.duration);
        sm.positive("from_hang_duration", m.from_hang_duration);

        let t = &self.takedown;
        let mut st = s.scope("takedown");
        st.positive("max_distance", t.max_distance);
        st.angle("behind_half_angle_deg", t.behind_half_angle_deg, 180.0);
        st.positive("duration", t.duration);
        if t.allowed_states.is_empty() {
            st.fail(
                "allowed_states",
                "список пуст: тихое убийство станет невозможным",
            );
        }
    }
}

impl SimulationTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        let p = &self.perception;
        let mut sp = s.scope("perception");
        sp.positive("sensor_update_hz", p.sensor_update_hz);
        if p.max_sensor_updates_per_tick == 0 {
            sp.fail("max_sensor_updates_per_tick", "должно быть ≥ 1");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{shipped_tuning_dir, tuning};

    fn read_shipped(domain: &str) -> String {
        std::fs::read_to_string(shipped_tuning_dir().join(format!("{domain}.toml"))).unwrap()
    }

    /// Загружает настройки, подменив текст одного домена.
    fn load_with_override(
        domain: &str,
        edit: impl Fn(String) -> String,
    ) -> ConfigResult<GameTuning> {
        GameTuning::load_with(|d| {
            let text = read_shipped(d);
            Ok(if d == domain { edit(text) } else { text })
        })
    }

    #[test]
    fn shipped_tuning_is_valid() {
        let t = tuning();
        assert!(t.archetype("guard").is_ok());
        assert!(t.target_profile("player").is_ok());
        assert!(t.target_profile("body").is_ok());
    }

    #[test]
    fn every_domain_file_exists() {
        for domain in DOMAIN_FILES {
            assert!(
                shipped_tuning_dir()
                    .join(format!("{domain}.toml"))
                    .is_file(),
                "{domain}"
            );
        }
    }

    #[test]
    fn missing_field_is_an_error() {
        let r = load_with_override("player", |t| t.replace("walk_speed = 3.4", ""));
        assert!(matches!(r, Err(ConfigError::Parse { .. })), "{r:?}");
    }

    #[test]
    fn unknown_field_is_an_error() {
        let r = load_with_override("simulation", |t| t + "\nsensor_upadte_hz = 3.0\n");
        assert!(matches!(r, Err(ConfigError::Parse { .. })), "{r:?}");
    }

    #[test]
    fn out_of_range_values_are_all_reported() {
        let r = load_with_override("player", |t| {
            t.replace("walk_speed = 3.4", "walk_speed = -1.0")
                .replace("fov_deg = 85.0", "fov_deg = 400.0")
        });
        let Err(ConfigError::Invalid(problems)) = r else {
            panic!("ожидалась ошибка валидации: {r:?}")
        };
        assert!(problems.iter().any(|p| p.contains("walk_speed")));
        assert!(problems.iter().any(|p| p.contains("fov_deg")));
    }

    #[test]
    fn dangling_archetype_reference_is_an_error() {
        let r = load_with_override("guards", |t| {
            t.replace("perception = \"guard\"", "perception = \"ghost\"")
        });
        let Err(ConfigError::Invalid(problems)) = r else {
            panic!("{r:?}")
        };
        assert!(problems.iter().any(|p| p.contains("ghost")));
    }

    #[test]
    fn post_search_suspicion_must_stay_below_alert() {
        let r = load_with_override("perception", |t| {
            t.replacen(
                "post_search_suspicion = 0.35",
                "post_search_suspicion = 1.0",
                1,
            )
        });
        let Err(ConfigError::Invalid(problems)) = r else {
            panic!("{r:?}")
        };
        assert!(problems.iter().any(|p| p.contains("alert_threshold")));
    }

    #[test]
    fn missing_noise_event_is_an_error() {
        let r = load_with_override("noise", |t| t.replace("shout = 28.0", ""));
        let Err(ConfigError::Invalid(problems)) = r else {
            panic!("{r:?}")
        };
        assert!(problems.iter().any(|p| p.contains("shout")));
    }
}
