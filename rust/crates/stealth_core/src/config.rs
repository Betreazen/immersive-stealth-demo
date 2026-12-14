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
        let steps = &self.player.steps;
        let mantle = &self.abilities.mantle;
        // Ступень, которую тело берёт само, должна быть ниже уступа, на который забираются руками.
        v.scope("player.steps").less(
            ("max_height", steps.max_height),
            ("abilities.mantle.min_height", mantle.min_height),
        );
        // В позе тихого убийства капсулы игрока и жертвы не должны пересекаться (радиус охранника —
        // данные сцены, его проверяет интеграционный тест).
        let body = &self.player.body;
        v.scope("abilities.takedown").ordered(
            (
                "2·player.body.radius + abilities.ledge.surface_skin",
                2.0 * body.radius + self.abilities.ledge.surface_skin,
            ),
            ("pose_distance", self.abilities.takedown.pose_distance),
        );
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
    pub slide: SlideTuning,
    pub steps: StepTuning,
    pub camera: CameraTuning,
    pub view: ViewTuning,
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
    /// Ускорение на земле (модель Source): прибавка скорости за секунду = rate × целевая скорость.
    pub ground_accel_rate: f32,
    /// Трение на земле, 1/с: скорость теряет `max(скорость, stop_speed) × friction × dt`.
    pub ground_friction: f32,
    /// Ниже этой скорости трение тормозит постоянно (короткий «хвост» остановки), м/с.
    pub stop_speed: f32,
    pub air_acceleration: f32,
    pub jump_velocity: f32,
    pub max_fall_speed: f32,
    /// Сколько секунд после схода с края прыжок ещё разрешён.
    pub coyote_time: f32,
    /// Сколько секунд нажатие прыжка ждёт касания земли.
    pub jump_buffer_time: f32,
    /// Скорость удара о землю, начиная с которой теряется горизонтальная скорость, м/с.
    pub landing_brake_min_impact: f32,
    /// Доля горизонтальной скорости, теряемая при жёстком приземлении.
    pub landing_brake: f32,
}

/// Подкат (`player.toml` → `[slide]`): присед на бегу. Скорости горизонтальные, м/с.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlideTuning {
    /// Подкат начинается, только если скорость не ниже этой.
    pub min_entry_speed: f32,
    /// Прибавка скорости в начале подката с земли (при приземлении в подкат прибавки нет).
    pub boost: f32,
    /// Прибавка не поднимает скорость выше этой.
    pub max_entry_speed: f32,
    /// Равномерное торможение в подкате, м/с².
    pub deceleration: f32,
    /// Медленнее этого подкат кончается.
    pub exit_speed: f32,
    /// Подкат не длиннее этого, с.
    pub max_duration: f32,
    /// Насколько быстро можно довернуть направление подката, °/с.
    pub steer_rate_deg: f32,
    /// После конца подката новый не начнётся раньше, с.
    pub cooldown: f32,
}

/// Автоподъём на ступени и бордюры.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepTuning {
    /// Ступень не выше этого, м.
    pub max_height: f32,
    /// Площадка ступени не мельче этого, м.
    pub min_depth: f32,
    /// Насколько перед капсулой искать верх ступени, м.
    pub probe_ahead: f32,
    /// Боковые пробы ставятся на этой доле радиуса капсулы.
    pub side_probe: f32,
    /// Прилипание к полу при спуске (`floor_snap_length` тела), м.
    pub snap_down: f32,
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
    /// За сколько секунд тело плавно поворачивается к уступу или жертве.
    pub snap_turn_time: f32,
}

/// Ощущения камеры (`player.toml` → `[view]`): покачивание, проседание, поле зрения, крен.
/// Только показ: на правила игры эти числа не влияют.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewTuning {
    pub walk_bob_vertical: f32,
    pub walk_bob_lateral: f32,
    pub walk_bob_roll_deg: f32,
    pub run_bob_vertical: f32,
    pub run_bob_lateral: f32,
    pub run_bob_roll_deg: f32,
    pub sneak_bob_vertical: f32,
    pub sneak_bob_lateral: f32,
    pub sneak_bob_roll_deg: f32,
    pub bob_blend_rate: f32,
    pub idle_sway: f32,
    pub idle_sway_hz: f32,
    pub landing_min_impact: f32,
    pub landing_dip_per_impact: f32,
    pub landing_dip_max: f32,
    pub landing_pitch_per_impact_deg: f32,
    pub landing_pitch_max_deg: f32,
    pub landing_spring_hz: f32,
    pub landing_damping: f32,
    pub jump_dip: f32,
    pub hang_catch_dip: f32,
    pub step_smoothing_rate: f32,
    pub step_smoothing_min: f32,
    pub run_fov_add_deg: f32,
    pub crouch_fov_add_deg: f32,
    pub fov_rate: f32,
    pub strafe_roll_deg: f32,
    pub tilt_rate: f32,
    /// В подкате глаза ниже глаз в приседе на столько, м.
    pub slide_eye_drop: f32,
    /// Крен камеры в подкате, градусы.
    pub slide_roll_deg: f32,
    /// Прибавка поля зрения в подкате, градусы.
    pub slide_fov_add_deg: f32,
    /// Скорость входа камеры в позу подката и выхода из неё, 1/с.
    pub slide_blend_rate: f32,
}

/// Насколько игрока легко заметить в разных состояниях (множитель к скорости набора подозрения).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExposureTuning {
    pub standing: f32,
    pub crouching: f32,
    /// Добавка к заметности на бегу.
    pub running_bonus: f32,
    /// Заметность в подкате (без добавки бега).
    pub sliding: f32,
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
    /// Потолок подозрения от минорных звуков: шаги сами по себе не доводят до поиска.
    pub minor_cap: f32,
    /// Минорный звук переключает внимание не чаще, чем раз в столько секунд (если не громче прошлого).
    pub refocus_interval: f32,
    /// На сколько секунд минорный звук продлевает идущий поиск (не до полного времени поиска).
    pub minor_search_extension: f32,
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
    pub slide: SlideNoiseTuning,
    pub landing: LandingTuning,
    /// Радиусы дискретных событий: тихое убийство, прибытие телепорта, крик тревоги, …
    pub events: BTreeMap<String, f32>,
    /// Класс угрозы каждого подозрительного шума: шаги, приземление, события.
    pub threat: BTreeMap<String, crate::noise::NoiseThreat>,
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

/// Шум подката: первый — в момент начала, дальше — через каждые `interval` метров.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlideNoiseTuning {
    pub radius: f32,
    /// Путь между шумами подката, м.
    pub interval: f32,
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
    /// Ease-out рывка: `1 − (1 − t)^p`.
    pub travel_ease_power: f32,
    /// Прибытие в воздух поднимает ступни не выше этого над стартом, м.
    pub max_air_rise: f32,
    /// Из точки прибытия в воздухе пол ищется вниз на это расстояние, м.
    pub air_ground_probe: f32,
    /// Как далеко вниз искать точку падения для метки, м.
    pub fall_preview_distance: f32,
    /// Если прицел промахнулся мимо края, дополнительные лучи ниже прицела на эти углы ловят уступ.
    pub ledge_magnet_angles_deg: Vec<f32>,
    /// Скорость по направлению рывка после прибытия, м/с.
    pub exit_speed: f32,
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
    /// Доля времени подъёма на уступ, отведённая на движение вверх; остальное — шаг вперёд.
    pub rise_fraction: f32,
    /// Ease-out подъёма: `1 − (1 − s)^p`.
    pub rise_ease_power: f32,
    /// Запас над кромкой при подъёме, м.
    pub clearance: f32,
    /// Кивок камеры вниз на вершине подъёма, градусы.
    pub pitch_nod_deg: f32,
    /// Доля скорости, с которой игрок шёл к уступу, остающаяся после подъёма.
    pub carry_momentum: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TakedownTuning {
    /// Горизонтальная дальность выбора жертвы и подсказки, м.
    pub engage_distance: f32,
    /// Та же дальность, пока игрок в подкате: подкат в спину охраннику открывает убийство раньше.
    pub slide_engage_distance: f32,
    /// Допустимая разница высот ступней игрока и жертвы, м.
    pub max_height_delta: f32,
    /// Полуугол сектора за спиной жертвы, из которого возможно тихое убийство.
    pub behind_half_angle_deg: f32,
    /// Жертва должна быть в этом конусе от горизонтального взгляда игрока.
    pub aim_half_angle_deg: f32,
    pub aim_score_weight: f32,
    pub distance_score_weight: f32,
    /// Другой кандидат выбирается, только если его оценка лучше на столько.
    pub switch_margin: f32,
    /// Сколько секунд помнится нажатие до появления кандидата.
    pub input_buffer_time: f32,
    /// Сколько секунд кандидат остаётся допустимым после потери геометрических условий.
    pub grace_time: f32,
    /// Расстояние от центра жертвы до ступней игрока в позе убийства, м.
    pub pose_distance: f32,
    /// За сколько секунд игрок подтягивается в позу.
    pub snap_time: f32,
    /// Ease-out подтягивания в позу: `1 − (1 − t)^p`.
    pub snap_ease_power: f32,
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

    /// Строго внутри (0, 1).
    pub fn open_unit(&mut self, field: &str, value: f32) {
        if !(value.is_finite() && value > 0.0 && value < 1.0) {
            self.fail(field, format!("должно быть в (0, 1), сейчас {value}"));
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
        // Глаза в подкате опускаются ниже глаз в приседе, но не до пола.
        s.scope("view").less(
            ("slide_eye_drop", self.view.slide_eye_drop),
            ("body.crouch_eye_height", b.crouch_eye_height),
        );

        let l = &self.locomotion;
        let mut sl = s.scope("locomotion");
        sl.positive("walk_speed", l.walk_speed);
        sl.positive("run_speed", l.run_speed);
        sl.positive("crouch_speed", l.crouch_speed);
        sl.ordered(("walk_speed", l.walk_speed), ("run_speed", l.run_speed));
        sl.positive("ground_accel_rate", l.ground_accel_rate);
        sl.positive("ground_friction", l.ground_friction);
        sl.positive("stop_speed", l.stop_speed);
        // На целевой скорости w за секунду прибавляется rate·w, а трение отнимает friction·w:
        // при rate ≤ friction целевая скорость недостижима.
        sl.less(
            ("ground_friction", l.ground_friction),
            ("ground_accel_rate", l.ground_accel_rate),
        );
        sl.non_negative("air_acceleration", l.air_acceleration);
        sl.positive("jump_velocity", l.jump_velocity);
        sl.positive("max_fall_speed", l.max_fall_speed);
        sl.non_negative("coyote_time", l.coyote_time);
        sl.non_negative("jump_buffer_time", l.jump_buffer_time);
        sl.non_negative("landing_brake_min_impact", l.landing_brake_min_impact);
        sl.open_unit("landing_brake", l.landing_brake);

        self.slide.validate(&mut s.scope("slide"), l);

        let st = &self.steps;
        let mut ss = s.scope("steps");
        ss.positive("max_height", st.max_height);
        ss.positive("min_depth", st.min_depth);
        ss.positive("probe_ahead", st.probe_ahead);
        ss.unit("side_probe", st.side_probe);
        ss.positive("snap_down", st.snap_down);
        // Иначе тело, поднявшись на ступень, не «доедет» вниз со ступени той же высоты.
        ss.ordered(("max_height", st.max_height), ("snap_down", st.snap_down));

        let c = &self.camera;
        let mut sc = s.scope("camera");
        sc.angle("fov_deg", c.fov_deg, 179.0);
        sc.positive("mouse_sensitivity", c.mouse_sensitivity);
        sc.angle("pitch_limit_deg", c.pitch_limit_deg, 89.9);
        sc.non_negative("lean_distance", c.lean_distance);
        sc.non_negative("lean_roll_deg", c.lean_roll_deg);
        sc.positive("lean_speed", c.lean_speed);
        sc.positive("snap_turn_time", c.snap_turn_time);

        self.view.validate(&mut s.scope("view"));

        let e = &self.exposure;
        let mut se = s.scope("exposure");
        se.non_negative("standing", e.standing);
        se.non_negative("crouching", e.crouching);
        se.non_negative("running_bonus", e.running_bonus);
        se.non_negative("sliding", e.sliding);
        se.non_negative("hanging", e.hanging);
        se.non_negative("traversing", e.traversing);
        se.non_negative("locked", e.locked);
    }
}

impl SlideTuning {
    fn validate(&self, s: &mut Scope<'_>, l: &LocomotionTuning) {
        s.positive("min_entry_speed", self.min_entry_speed);
        s.non_negative("boost", self.boost);
        s.positive("deceleration", self.deceleration);
        s.positive("exit_speed", self.exit_speed);
        s.positive("max_duration", self.max_duration);
        s.non_negative("steer_rate_deg", self.steer_rate_deg);
        s.non_negative("cooldown", self.cooldown);
        // Подкат начинается на бегу: порог не выше скорости бега, иначе бегом его не начать.
        s.ordered(
            ("min_entry_speed", self.min_entry_speed),
            ("locomotion.run_speed", l.run_speed),
        );
        s.ordered(
            ("min_entry_speed", self.min_entry_speed),
            ("max_entry_speed", self.max_entry_speed),
        );
        // Подкат кончается медленнее, чем начинается, но не медленнее приседа: иначе он «ползёт».
        s.less(
            ("exit_speed", self.exit_speed),
            ("min_entry_speed", self.min_entry_speed),
        );
        s.ordered(
            ("locomotion.crouch_speed", l.crouch_speed),
            ("exit_speed", self.exit_speed),
        );
    }
}

impl Validate for ViewTuning {
    fn validate(&self, s: &mut Scope<'_>) {
        for (field, value) in [
            ("walk_bob_vertical", self.walk_bob_vertical),
            ("walk_bob_lateral", self.walk_bob_lateral),
            ("walk_bob_roll_deg", self.walk_bob_roll_deg),
            ("run_bob_vertical", self.run_bob_vertical),
            ("run_bob_lateral", self.run_bob_lateral),
            ("run_bob_roll_deg", self.run_bob_roll_deg),
            ("sneak_bob_vertical", self.sneak_bob_vertical),
            ("sneak_bob_lateral", self.sneak_bob_lateral),
            ("sneak_bob_roll_deg", self.sneak_bob_roll_deg),
            ("idle_sway", self.idle_sway),
            ("landing_min_impact", self.landing_min_impact),
            ("landing_dip_per_impact", self.landing_dip_per_impact),
            ("landing_dip_max", self.landing_dip_max),
            (
                "landing_pitch_per_impact_deg",
                self.landing_pitch_per_impact_deg,
            ),
            ("landing_pitch_max_deg", self.landing_pitch_max_deg),
            ("jump_dip", self.jump_dip),
            ("hang_catch_dip", self.hang_catch_dip),
            ("step_smoothing_min", self.step_smoothing_min),
            ("run_fov_add_deg", self.run_fov_add_deg),
            ("strafe_roll_deg", self.strafe_roll_deg),
            ("slide_eye_drop", self.slide_eye_drop),
            ("slide_roll_deg", self.slide_roll_deg),
            ("slide_fov_add_deg", self.slide_fov_add_deg),
        ] {
            s.non_negative(field, value);
        }
        for (field, value) in [
            ("bob_blend_rate", self.bob_blend_rate),
            ("idle_sway_hz", self.idle_sway_hz),
            ("landing_spring_hz", self.landing_spring_hz),
            ("step_smoothing_rate", self.step_smoothing_rate),
            ("fov_rate", self.fov_rate),
            ("tilt_rate", self.tilt_rate),
            ("slide_blend_rate", self.slide_blend_rate),
        ] {
            s.positive(field, value);
        }
        // Знак свободный (присед может сужать или расширять поле зрения), но число должно быть числом.
        if !self.crouch_fov_add_deg.is_finite() {
            s.fail("crouch_fov_add_deg", "должно быть конечным числом");
        }
        // Формула импульса пружины рассчитана на недодемпфированный случай.
        s.open_unit("landing_damping", self.landing_damping);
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
            sh.unit("minor_cap", p.hearing.minor_cap);
            sh.less(
                ("minor_cap", p.hearing.minor_cap),
                ("awareness.alert_threshold", p.awareness.alert_threshold),
            );
            sh.non_negative("refocus_interval", p.hearing.refocus_interval);
            sh.non_negative("minor_search_extension", p.hearing.minor_search_extension);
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
        let sd = &self.slide;
        let mut ssd = s.scope("slide");
        ssd.non_negative("radius", sd.radius);
        ssd.positive("interval", sd.interval);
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
        if b.travel_ease_power.is_nan() || b.travel_ease_power < 1.0 {
            sb.fail(
                "travel_ease_power",
                format!("должно быть ≥ 1, сейчас {}", b.travel_ease_power),
            );
        }
        sb.non_negative("max_air_rise", b.max_air_rise);
        sb.ordered(
            ("ground_snap_distance", b.ground_snap_distance),
            ("air_ground_probe", b.air_ground_probe),
        );
        sb.positive("fall_preview_distance", b.fall_preview_distance);
        for (i, angle) in b.ledge_magnet_angles_deg.iter().enumerate() {
            sb.angle(&format!("ledge_magnet_angles_deg[{i}]"), *angle, 90.0);
        }
        sb.non_negative("exit_speed", b.exit_speed);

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
        sm.open_unit("rise_fraction", m.rise_fraction);
        if m.rise_ease_power.is_nan() || m.rise_ease_power < 1.0 {
            sm.fail(
                "rise_ease_power",
                format!("должно быть ≥ 1, сейчас {}", m.rise_ease_power),
            );
        }
        sm.non_negative("clearance", m.clearance);
        sm.non_negative("pitch_nod_deg", m.pitch_nod_deg);
        sm.unit("carry_momentum", m.carry_momentum);

        let t = &self.takedown;
        let mut st = s.scope("takedown");
        st.positive("engage_distance", t.engage_distance);
        st.ordered(
            ("engage_distance", t.engage_distance),
            ("slide_engage_distance", t.slide_engage_distance),
        );
        st.non_negative("max_height_delta", t.max_height_delta);
        st.angle("behind_half_angle_deg", t.behind_half_angle_deg, 180.0);
        st.angle("aim_half_angle_deg", t.aim_half_angle_deg, 90.0);
        st.non_negative("aim_score_weight", t.aim_score_weight);
        st.non_negative("distance_score_weight", t.distance_score_weight);
        st.non_negative("switch_margin", t.switch_margin);
        st.non_negative("input_buffer_time", t.input_buffer_time);
        st.non_negative("grace_time", t.grace_time);
        st.positive("pose_distance", t.pose_distance);
        st.less(
            ("pose_distance", t.pose_distance),
            ("engage_distance", t.engage_distance),
        );
        st.positive("snap_time", t.snap_time);
        if t.snap_ease_power.is_nan() || t.snap_ease_power < 1.0 {
            st.fail(
                "snap_ease_power",
                format!("должно быть ≥ 1, сейчас {}", t.snap_ease_power),
            );
        }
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

    /// Битое значение даёт ошибку, в тексте которой есть имя поля.
    fn assert_rejected(domain: &str, from: &str, to: &str, field: &str) {
        let r = load_with_override(domain, |t| {
            assert!(t.contains(from), "в {domain}.toml нет «{from}»");
            t.replacen(from, to, 1)
        });
        let Err(ConfigError::Invalid(problems)) = r else {
            panic!("{from} → {to}: ожидалась ошибка валидации, получено {r:?}")
        };
        assert!(
            problems.iter().any(|p| p.contains(field)),
            "{from} → {to}: нет ошибки про {field}: {problems:?}"
        );
    }

    #[test]
    fn landing_spring_must_be_underdamped() {
        assert_rejected(
            "player",
            "landing_damping = 0.65",
            "landing_damping = 1.0",
            "landing_damping",
        );
    }

    #[test]
    fn step_must_be_lower_than_mantle() {
        assert_rejected(
            "player",
            "max_height = 0.4 ",
            "max_height = 0.6 ",
            "player.steps",
        );
    }

    #[test]
    fn takedown_pose_must_clear_both_capsules() {
        assert_rejected(
            "abilities",
            "pose_distance = 0.9",
            "pose_distance = 0.5",
            "pose_distance",
        );
    }

    #[test]
    fn acceleration_must_beat_friction() {
        assert_rejected(
            "player",
            "ground_accel_rate = 12.0",
            "ground_accel_rate = 8.0",
            "ground_accel_rate",
        );
    }

    #[test]
    fn snap_down_must_cover_step_height() {
        assert_rejected("player", "snap_down = 0.45", "snap_down = 0.3", "snap_down");
    }

    #[test]
    fn blink_rules_are_validated() {
        assert_rejected(
            "abilities",
            "air_ground_probe = 2.0",
            "air_ground_probe = 0.5",
            "air_ground_probe",
        );
        assert_rejected(
            "abilities",
            "travel_ease_power = 3.0",
            "travel_ease_power = 0.5",
            "travel_ease_power",
        );
        assert_rejected(
            "abilities",
            "rise_fraction = 0.55",
            "rise_fraction = 1.0",
            "rise_fraction",
        );
        assert_rejected(
            "abilities",
            "aim_half_angle_deg = 40.0",
            "aim_half_angle_deg = 120.0",
            "aim_half_angle_deg",
        );
    }

    #[test]
    fn every_suspicious_noise_needs_a_threat_class() {
        assert_rejected("noise", "footstep = \"minor\"", "", "footstep");
        assert_rejected(
            "noise",
            "body_fall = \"major\"",
            "body_fal = \"major\"",
            "body_fal",
        );
        assert_rejected(
            "perception",
            "minor_cap = 0.6 ",
            "minor_cap = 1.0 ",
            "minor_cap",
        );
        assert_rejected(
            "guards",
            "hear_turn_delay = 0.5 ",
            "hear_turn_delay = 2.0 ",
            "reaction_delay",
        );
    }

    #[test]
    fn slide_rules_are_validated() {
        // Выход из подката быстрее входа: подкат кончился бы сразу.
        assert_rejected(
            "player",
            "exit_speed = 3.0",
            "exit_speed = 6.0",
            "exit_speed",
        );
        // Порог входа выше бега: бегом подкат не начать.
        assert_rejected(
            "player",
            "min_entry_speed = 5.2",
            "min_entry_speed = 7.0",
            "min_entry_speed",
        );
        // Выход медленнее приседа: подкат «ползёт».
        assert_rejected(
            "player",
            "exit_speed = 3.0",
            "exit_speed = 2.0",
            "exit_speed",
        );
        assert_rejected(
            "player",
            "slide_eye_drop = 0.12",
            "slide_eye_drop = 1.0",
            "slide_eye_drop",
        );
        assert_rejected(
            "abilities",
            "slide_engage_distance = 3.2",
            "slide_engage_distance = 2.0",
            "slide_engage_distance",
        );
        assert_rejected("noise", "interval = 1.5", "interval = 0.0", "interval");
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
