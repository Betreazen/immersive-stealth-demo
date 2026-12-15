//! `routes.toml` (заявленные пути игрока и линии взгляда), `mission.toml` (каркас, схема —
//! М17) и `metrics.toml` (коридоры метрик, ADR-0003).

use serde::{Deserialize, Serialize};

use super::Point;

/// `routes.toml`: пути, которые проходят проверки уровня и боты (А17).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoutesFile {
    /// Заявленные пути игрока.
    pub routes: Vec<Route>,
    /// Линии взгляда (О4: цель видна со старта).
    pub sightlines: Vec<Sightline>,
}

/// Заявленный путь игрока: точка начала и шаги.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    /// Id пути.
    pub id: String,
    /// Откуда начинается путь (ступни).
    pub from: Point,
    /// Шаги по порядку: каждый начинается там, где кончился предыдущий.
    pub steps: Vec<RouteStep>,
}

/// Шаг пути.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RouteStep {
    /// Как движется игрок.
    pub kind: StepKind,
    /// Куда приходит (ступни).
    pub to: Point,
}

/// Вид движения в шаге пути.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// Пешком.
    Walk,
    /// Забраться на уступ.
    Mantle,
    /// Повиснуть и подняться из виса.
    Hang,
    /// Телепорт.
    Blink,
    /// Прыжок.
    Jump,
    /// Спрыгнуть вниз (в том числе из ниши окна).
    Drop,
    /// Пролезть в приседе.
    Crawl,
    /// По лестнице руками.
    Ladder,
}

/// Линия взгляда: должна ли точка `to` быть видна из `from`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sightline {
    /// Откуда смотрят (глаза).
    pub from: Point,
    /// Куда смотрят.
    pub to: Point,
    /// Должна быть видна (`true`) или закрыта (`false`).
    pub visible: bool,
}

/// `mission.toml` — каркас по ADR-0015, чтобы файл уже можно было класть. Полная схема — М17.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MissionFile {
    /// Id миссии.
    pub id: String,
    /// Ключ названия миссии в `strings.csv`.
    pub title: String,
    /// Цели миссии.
    pub objectives: Vec<Objective>,
    /// Триггеры (событие → действия). Пока без схемы: её вводит М17.
    pub triggers: Vec<toml::Value>,
}

/// Цель миссии.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    /// Id цели.
    pub id: String,
    /// Вид цели.
    pub kind: ObjectiveKind,
    /// Обязательная (`false` — побочная, Н03).
    pub required: bool,
    /// Цели, после которых открывается эта.
    pub requires: Vec<String>,
    /// У `eliminate`: id охранника.
    pub target: Option<String>,
    /// У `collect`: id предмета.
    pub item: Option<String>,
    /// У `reach`: id области.
    pub area: Option<String>,
}

/// Вид цели миссии.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveKind {
    /// Устранить (только убийство, Р3).
    Eliminate,
    /// Забрать предмет.
    Collect,
    /// Дойти до области.
    Reach,
}

/// `metrics.toml` — целевые коридоры метрик уровня и параметры расчёта (ADR-0003).
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MetricsFile {
    /// Коридоры: метрика должна лежать в `[min, max]`.
    pub corridors: Vec<MetricCorridor>,
    /// Шаг сетки изовистов, м.
    pub isovist_step: f32,
    /// Дальность луча изовиста, м.
    pub isovist_range: f32,
    /// Угол обзора изовиста, градусы.
    pub isovist_fov_deg: f32,
    /// Сколько точек глаз брать на маршруте патруля.
    pub probe_points: u32,
}

/// Коридор метрики.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MetricCorridor {
    /// Id метрики (`m1` … `m25`, `docs/levels/harbor_metrics.md`).
    pub metric: String,
    /// Нижняя граница.
    pub min: f32,
    /// Верхняя граница.
    pub max: f32,
}
