//! Тихое убийство: можно ли его выполнить и кого выбрать.
//!
//! Решение «прощающее» (Mark of the Ninja, Celeste): игрок выбирает момент, а не пиксель.
//! - Кандидат выбирается по конусу взгляда игрока и горизонтальной дистанции, а не по ближайшим
//!   ступням.
//! - Сектор «со спины» шире конуса зрения охранника.
//! - Между грудью игрока и жертвы не должно быть геометрии: через забор не убить.
//! - Нажатие помнится `input_buffer_time`, кандидат держится `grace_time` после потери геометрических
//!   условий (охранник начал поворот), а смена кандидата требует выигрыша `switch_margin`.
//! - По нажатию игрок подтягивается в позу на `pose_distance` от жертвы вдоль линии подхода.
//! - В подкате дальность больше (`slide_engage_distance`): подкат в спину или бок охраннику
//!   открывает убийство раньше (Dishonored 2). Правило «со спины» и тревога действуют как обычно.
//!
//! GDScript передаёт снимки охранников и исполняет результат; правила и состояние — здесь.

use glam::Vec3;

use crate::awareness::AwarenessState;
use crate::config::TakedownTuning;
use crate::traversal::{BodyShape, SpatialQuery};

/// Почему тихое убийство сейчас невозможно. Нужна для подсказок в интерфейсе и для отладки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakedownBlock {
    TooFar,
    NotBehind,
    VictimAlerted,
}

impl TakedownBlock {
    pub const fn code(self) -> i64 {
        match self {
            Self::TooFar => 1,
            Self::NotBehind => 2,
            Self::VictimAlerted => 3,
        }
    }
}

/// Проверяет условия тихого убийства без учёта геометрии мира и взгляда игрока.
/// `victim_forward` — куда смотрит жертва.
pub fn evaluate(
    tuning: &TakedownTuning,
    attacker: Vec3,
    victim: Vec3,
    victim_forward: Vec3,
    victim_state: AwarenessState,
) -> Result<(), TakedownBlock> {
    if !within_reach(tuning, tuning.engage_distance, attacker, victim) {
        return Err(TakedownBlock::TooFar);
    }
    if !tuning.allowed_states.contains(&victim_state) {
        return Err(TakedownBlock::VictimAlerted);
    }
    if !is_behind(tuning, attacker, victim, victim_forward) {
        return Err(TakedownBlock::NotBehind);
    }
    Ok(())
}

/// Настройки и тело игрока, нужные для выбора жертвы.
#[derive(Debug, Clone, Copy)]
pub struct TakedownRules<'a> {
    pub tuning: &'a TakedownTuning,
    /// Капсула игрока: должна помещаться в позе убийства.
    pub body: BodyShape,
    /// Зазор над полом при проверке размещения тела.
    pub skin: f32,
}

/// Игрок: ступни, грудь (откуда виден охранник), горизонтальный взгляд камеры и подкат.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attacker {
    pub feet: Vec3,
    pub chest: Vec3,
    pub look: Vec3,
    /// Игрок в подкате: дальность выбора — `slide_engage_distance`.
    pub sliding: bool,
}

impl Attacker {
    /// Горизонтальная дальность выбора жертвы для этого игрока сейчас.
    fn engage_distance(&self, t: &TakedownTuning) -> f32 {
        if self.sliding {
            t.slide_engage_distance
        } else {
            t.engage_distance
        }
    }
}

/// Снимок охранника. `id` устойчив между кадрами (в Godot — id экземпляра).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Victim {
    pub id: i64,
    pub feet: Vec3,
    pub chest: Vec3,
    pub forward: Vec3,
    pub state: AwarenessState,
}

/// Убийство пора выполнять: игрок подтягивается в `pose_feet` и поворачивается к `face`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TakedownPlan {
    /// Индекс жертвы в массиве этого кадра.
    pub index: usize,
    pub pose_feet: Vec3,
    pub face: Vec3,
}

/// Что показать игроку.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakedownHint {
    None,
    /// Можно убить жертву с этим индексом.
    Ready(usize),
    /// Жертва в конусе взгляда и в досягаемости, но убийство невозможно по причине.
    Blocked(usize, TakedownBlock),
}

impl TakedownHint {
    pub const NONE_CODE: i64 = 0;
    pub const READY_CODE: i64 = 1;
    pub const BLOCKED_CODE: i64 = 2;

    pub const fn kind_code(self) -> i64 {
        match self {
            Self::None => Self::NONE_CODE,
            Self::Ready(_) => Self::READY_CODE,
            Self::Blocked(..) => Self::BLOCKED_CODE,
        }
    }

    /// Индекс жертвы; −1 — подсказки нет.
    pub fn index(self) -> i64 {
        match self {
            Self::None => -1,
            Self::Ready(i) | Self::Blocked(i, _) => i as i64,
        }
    }

    /// Код причины блокировки; 0 — не заблокировано.
    pub const fn block_code(self) -> i64 {
        match self {
            Self::Blocked(_, block) => block.code(),
            _ => 0,
        }
    }
}

/// Оценка одной жертвы на этом кадре.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Assessment {
    /// Горизонтальная дальность, перепад высот и конус взгляда игрока.
    in_reach: bool,
    /// Между грудью игрока и жертвы нет геометрии.
    visible: bool,
    allowed_state: bool,
    behind: bool,
    /// Поза и направление взгляда, если тело в позе помещается.
    pose: Option<(Vec3, Vec3)>,
    /// Меньше — лучше.
    score: f32,
}

impl Assessment {
    fn ready(&self) -> bool {
        self.in_reach && self.visible && self.allowed_state && self.behind && self.pose.is_some()
    }

    /// Потеряны только геометрические условия (дальность, конус, угол со спины): кандидат
    /// может пережить это время грейса. Тревога, стена и непомещающаяся поза обрывают сразу.
    fn graceable(&self) -> bool {
        self.visible && self.allowed_state && self.pose.is_some()
    }

    fn block(&self) -> Option<TakedownBlock> {
        if !(self.in_reach && self.visible) {
            None
        } else if !self.allowed_state {
            Some(TakedownBlock::VictimAlerted)
        } else if !self.behind {
            Some(TakedownBlock::NotBehind)
        } else {
            None
        }
    }
}

/// Выбор жертвы без памяти: лучший готовый кандидат с оценкой и подсказка.
pub fn select(
    world: &impl SpatialQuery,
    rules: &TakedownRules<'_>,
    attacker: &Attacker,
    victims: &[Victim],
) -> (Option<(usize, f32)>, TakedownHint) {
    let assessments = assess_all(world, rules, attacker, victims, None);
    let best = best_ready(&assessments);
    (best, hint_for(&assessments, best.map(|(i, _)| i)))
}

/// Память выбора между кадрами: гистерезис, грейс и буфер нажатия.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TakedownAssist {
    current: Option<i64>,
    grace_left: f32,
    buffer_left: f32,
}

impl TakedownAssist {
    pub fn new() -> Self {
        Self::default()
    }

    /// Шаг выбора. `pressed` — нажатие на этом кадре. Возвращает подсказку и план, если пора
    /// выполнять убийство (после плана память сбрасывается).
    pub fn step(
        &mut self,
        world: &impl SpatialQuery,
        rules: &TakedownRules<'_>,
        attacker: &Attacker,
        victims: &[Victim],
        pressed: bool,
        dt: f32,
    ) -> (TakedownHint, Option<TakedownPlan>) {
        let t = rules.tuning;
        self.buffer_left = if pressed {
            t.input_buffer_time
        } else {
            (self.buffer_left - dt).max(0.0)
        };

        let current_index = self
            .current
            .and_then(|id| victims.iter().position(|v| v.id == id));
        let assessments = assess_all(world, rules, attacker, victims, current_index);
        let chosen = self.choose(t, &assessments, current_index, dt);
        self.current = chosen.map(|i| victims[i].id);

        let hint = hint_for(&assessments, chosen);
        let plan = match (chosen, self.buffer_left > 0.0) {
            (Some(index), true) => {
                assessments[index]
                    .and_then(|a| a.pose)
                    .map(|(pose_feet, face)| TakedownPlan {
                        index,
                        pose_feet,
                        face,
                    })
            }
            _ => None,
        };
        if plan.is_some() {
            *self = Self::default();
        }
        (hint, plan)
    }

    fn choose(
        &mut self,
        t: &TakedownTuning,
        assessments: &[Option<Assessment>],
        current: Option<usize>,
        dt: f32,
    ) -> Option<usize> {
        let best = best_ready(assessments);
        let current_state = current.and_then(|i| assessments[i].map(|a| (i, a)));
        let chosen = match (current_state, best) {
            // Текущий годен: меняем, только если другой заметно лучше.
            (Some((i, a)), Some((b, score))) if a.ready() => {
                if score < a.score - t.switch_margin {
                    Some(b)
                } else {
                    Some(i)
                }
            }
            (Some((i, a)), None) if a.ready() => Some(i),
            // Текущий потерял только геометрию, а замены нет: держится время грейса.
            (Some((i, a)), None) if a.graceable() && self.grace_left - dt > 0.0 => {
                self.grace_left -= dt;
                return Some(i);
            }
            _ => best.map(|(b, _)| b),
        };
        if chosen.is_some() {
            self.grace_left = t.grace_time;
        }
        chosen
    }
}

/// Позиция ступней при подтягивании в позу убийства: ease-out `snap_ease_power` — быстро в начале,
/// мягко в позе.
pub fn approach_point(from: Vec3, pose: Vec3, tuning: &TakedownTuning, progress: f32) -> Vec3 {
    from.lerp(
        pose,
        crate::traversal::ease_out(progress, tuning.snap_ease_power),
    )
}

fn assess_all(
    world: &impl SpatialQuery,
    rules: &TakedownRules<'_>,
    attacker: &Attacker,
    victims: &[Victim],
    always: Option<usize>,
) -> Vec<Option<Assessment>> {
    victims
        .iter()
        .enumerate()
        .map(|(i, v)| assess(world, rules, attacker, v, always == Some(i)))
        .collect()
}

/// Оценивает жертву. Дальние жертвы (вне досягаемости) пропускаются без лучей, кроме `force`.
fn assess(
    world: &impl SpatialQuery,
    rules: &TakedownRules<'_>,
    attacker: &Attacker,
    victim: &Victim,
    force: bool,
) -> Option<Assessment> {
    let t = rules.tuning;
    let to_victim = flat(victim.chest - attacker.chest);
    let look = flat(attacker.look).normalize_or_zero();
    let aim_angle = match to_victim.try_normalize() {
        Some(dir) if look != Vec3::ZERO => look.angle_between(dir).to_degrees(),
        _ => 0.0,
    };
    let distance = flat(victim.feet - attacker.feet).length();
    let engage_distance = attacker.engage_distance(t);
    let in_reach = within_reach(t, engage_distance, attacker.feet, victim.feet)
        && aim_angle <= t.aim_half_angle_deg;
    if !in_reach && !force {
        return None;
    }

    let visible = world.cast_ray(attacker.chest, victim.chest).is_none();
    let pose = pose_for(world, rules, attacker, victim);
    Some(Assessment {
        in_reach,
        visible,
        allowed_state: t.allowed_states.contains(&victim.state),
        behind: is_behind(t, attacker.feet, victim.feet, victim.forward),
        pose,
        score: t.aim_score_weight * aim_angle / t.aim_half_angle_deg
            + t.distance_score_weight * distance / engage_distance,
    })
}

/// Где встаёт игрок: на `pose_distance` от жертвы вдоль линии подхода, лицом к жертве.
fn pose_for(
    world: &impl SpatialQuery,
    rules: &TakedownRules<'_>,
    attacker: &Attacker,
    victim: &Victim,
) -> Option<(Vec3, Vec3)> {
    let approach = flat(attacker.feet - victim.feet)
        .try_normalize()
        .or_else(|| (-flat(victim.forward)).try_normalize())?;
    let pose = victim.feet + approach * rules.tuning.pose_distance;
    world
        .body_fits(pose + Vec3::Y * rules.skin, rules.body)
        .then_some((pose, -approach))
}

fn best_ready(assessments: &[Option<Assessment>]) -> Option<(usize, f32)> {
    assessments
        .iter()
        .enumerate()
        .filter_map(|(i, a)| a.filter(Assessment::ready).map(|a| (i, a.score)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

fn hint_for(assessments: &[Option<Assessment>], chosen: Option<usize>) -> TakedownHint {
    if let Some(i) = chosen {
        return TakedownHint::Ready(i);
    }
    assessments
        .iter()
        .enumerate()
        .filter_map(|(i, a)| a.and_then(|a| a.block().map(|b| (i, a.score, b))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(TakedownHint::None, |(i, _, block)| {
            TakedownHint::Blocked(i, block)
        })
}

fn within_reach(t: &TakedownTuning, engage_distance: f32, attacker: Vec3, victim: Vec3) -> bool {
    flat(attacker - victim).length() <= engage_distance
        && (attacker.y - victim.y).abs() <= t.max_height_delta
}

fn is_behind(t: &TakedownTuning, attacker: Vec3, victim: Vec3, victim_forward: Vec3) -> bool {
    let to_attacker = flat(attacker - victim).normalize_or_zero();
    let behind = -flat(victim_forward).normalize_or_zero();
    if to_attacker == Vec3::ZERO || behind == Vec3::ZERO {
        return false;
    }
    behind.angle_between(to_attacker).to_degrees() <= t.behind_half_angle_deg
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{BoxWorld, tuning};
    use AwarenessState::*;

    const DT: f32 = 1.0 / 60.0;
    const CHEST: Vec3 = Vec3::new(0.0, 0.9, 0.0);

    struct Fixture {
        tuning: TakedownTuning,
        body: BodyShape,
        skin: f32,
    }

    impl Fixture {
        fn new() -> Self {
            let t = tuning();
            Self {
                tuning: t.abilities.takedown.clone(),
                body: BodyShape {
                    radius: t.player.body.radius,
                    height: t.player.body.stand_height,
                },
                skin: t.abilities.ledge.surface_skin,
            }
        }

        fn rules(&self) -> TakedownRules<'_> {
            TakedownRules {
                tuning: &self.tuning,
                body: self.body,
                skin: self.skin,
            }
        }
    }

    fn ground() -> BoxWorld {
        BoxWorld::default().with_box(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0))
    }

    /// Игрок в начале координат смотрит в −Z.
    fn attacker() -> Attacker {
        Attacker {
            feet: Vec3::ZERO,
            chest: CHEST,
            look: Vec3::NEG_Z,
            sliding: false,
        }
    }

    /// Охранник в точке `feet` смотрит в `forward`.
    fn guard(id: i64, feet: Vec3, forward: Vec3, state: AwarenessState) -> Victim {
        Victim {
            id,
            feet,
            chest: feet + CHEST,
            forward,
            state,
        }
    }

    /// Охранник впереди на `distance` м спиной к игроку.
    fn back_turned(id: i64, distance: f32) -> Victim {
        guard(id, Vec3::new(0.0, 0.0, -distance), Vec3::NEG_Z, Unaware)
    }

    #[test]
    fn evaluate_uses_horizontal_distance_and_behind_sector() {
        let f = Fixture::new();
        let t = &f.tuning;
        let victim = Vec3::new(0.0, 0.5, 0.0);
        assert_eq!(
            evaluate(t, Vec3::new(0.0, 0.0, 2.3), victim, Vec3::NEG_Z, Unaware),
            Ok(())
        );
        assert_eq!(
            evaluate(t, Vec3::new(0.0, 0.0, 2.5), victim, Vec3::NEG_Z, Unaware),
            Err(TakedownBlock::TooFar)
        );
        assert_eq!(
            evaluate(t, Vec3::new(0.0, 0.0, -1.2), victim, Vec3::NEG_Z, Unaware),
            Err(TakedownBlock::NotBehind)
        );
        assert_eq!(
            evaluate(t, Vec3::new(0.0, 0.0, 1.2), victim, Vec3::NEG_Z, Alerted),
            Err(TakedownBlock::VictimAlerted)
        );
    }

    #[test]
    fn ready_within_engage_distance_only() {
        let f = Fixture::new();
        let (best, hint) = select(&ground(), &f.rules(), &attacker(), &[back_turned(1, 2.3)]);
        assert_eq!(hint, TakedownHint::Ready(0));
        assert!(best.is_some());
        let (_, hint) = select(&ground(), &f.rules(), &attacker(), &[back_turned(1, 2.5)]);
        assert_eq!(hint, TakedownHint::None);
    }

    #[test]
    fn prefers_guard_in_view_over_nearest() {
        let f = Fixture::new();
        let near_aside = guard(1, Vec3::new(1.5, 0.0, 0.0), Vec3::X, Unaware);
        let far_ahead = back_turned(2, 2.2);
        let (_, hint) = select(&ground(), &f.rules(), &attacker(), &[near_aside, far_ahead]);
        assert_eq!(hint, TakedownHint::Ready(1));
    }

    /// Жертва в 2 м прямо перед игроком; игрок в `angle_deg` от направления «прямо за спиной».
    fn behind_at(angle_deg: f32) -> Victim {
        let a = angle_deg.to_radians();
        let behind = Vec3::new(a.sin(), 0.0, a.cos());
        guard(1, Vec3::new(0.0, 0.0, -2.0), -behind, Unaware)
    }

    #[test]
    fn behind_sector_is_generous_but_bounded() {
        let f = Fixture::new();
        let edge = f.tuning.behind_half_angle_deg;
        let (_, inside) = select(&ground(), &f.rules(), &attacker(), &[behind_at(edge - 5.0)]);
        assert_eq!(inside, TakedownHint::Ready(0));
        let (_, outside) = select(&ground(), &f.rules(), &attacker(), &[behind_at(edge + 5.0)]);
        assert_eq!(outside, TakedownHint::Blocked(0, TakedownBlock::NotBehind));
    }

    #[test]
    fn alerted_victim_shows_reason() {
        let f = Fixture::new();
        let alerted = guard(1, Vec3::new(0.0, 0.0, -2.0), Vec3::NEG_Z, Alerted);
        let (_, hint) = select(&ground(), &f.rules(), &attacker(), &[alerted]);
        assert_eq!(hint, TakedownHint::Blocked(0, TakedownBlock::VictimAlerted));
        assert_eq!(hint.block_code(), TakedownBlock::VictimAlerted.code());
    }

    #[test]
    fn wall_between_blocks_selection() {
        let f = Fixture::new();
        let fence = ground().with_box(Vec3::new(-3.0, 0.0, -1.1), Vec3::new(3.0, 2.0, -1.0));
        let (best, hint) = select(&fence, &f.rules(), &attacker(), &[back_turned(1, 2.0)]);
        assert_eq!((best, hint), (None, TakedownHint::None));
    }

    #[test]
    fn pose_is_on_approach_line_and_fits() {
        let f = Fixture::new();
        let mut assist = TakedownAssist::new();
        let victim = guard(1, Vec3::new(1.0, 0.0, -2.0), Vec3::NEG_Z, Unaware);
        let (_, plan) = assist.step(&ground(), &f.rules(), &attacker(), &[victim], true, DT);
        let plan = plan.expect("план по нажатию");
        let offset = flat(plan.pose_feet - victim.feet).length();
        assert!((offset - f.tuning.pose_distance).abs() < 1e-3);
        assert!(ground().body_fits(plan.pose_feet + Vec3::Y * f.skin, f.body));
        assert!(
            plan.face
                .dot(flat(victim.feet - plan.pose_feet).normalize())
                > 0.999
        );
    }

    #[test]
    fn no_plan_when_pose_does_not_fit() {
        let f = Fixture::new();
        // Низкий ящик на линии подхода: обзору не мешает, но встать в позу нельзя.
        let crate_world = ground().with_box(Vec3::new(-1.0, 0.0, -1.3), Vec3::new(1.0, 0.6, -0.95));
        let mut assist = TakedownAssist::new();
        let (hint, plan) = assist.step(
            &crate_world,
            &f.rules(),
            &attacker(),
            &[back_turned(1, 2.0)],
            true,
            DT,
        );
        assert_eq!((hint, plan), (TakedownHint::None, None));
    }

    /// Охранник подходит на расстояние 2,3 м через `lead` секунд после нажатия.
    fn buffered_press(lead: f32) -> Option<TakedownPlan> {
        let f = Fixture::new();
        let mut assist = TakedownAssist::new();
        let far = [back_turned(1, 2.6)];
        let frames = (lead / DT).round() as usize;
        assist.step(&ground(), &f.rules(), &attacker(), &far, true, DT);
        for _ in 1..frames {
            assist.step(&ground(), &f.rules(), &attacker(), &far, false, DT);
        }
        let near = [back_turned(1, 2.3)];
        assist
            .step(&ground(), &f.rules(), &attacker(), &near, false, DT)
            .1
    }

    #[test]
    fn input_buffer_remembers_early_press() {
        assert!(buffered_press(0.15).is_some(), "нажатие за 0,15 с");
        assert!(buffered_press(0.25).is_none(), "нажатие за 0,25 с");
    }

    #[test]
    fn grace_keeps_candidate_briefly_while_victim_turns() {
        let f = Fixture::new();
        let mut assist = TakedownAssist::new();
        let world = ground();
        let behind = [back_turned(1, 2.0)];
        let facing = [guard(1, Vec3::new(0.0, 0.0, -2.0), Vec3::Z, Unaware)];
        assist.step(&world, &f.rules(), &attacker(), &behind, false, DT);
        let mut held = 0;
        while assist
            .step(&world, &f.rules(), &attacker(), &facing, false, DT)
            .0
            == TakedownHint::Ready(0)
        {
            held += 1;
            assert!(held < 60, "кандидат держится слишком долго");
        }
        let held_time = held as f32 * DT;
        assert!(
            (held_time - f.tuning.grace_time).abs() <= DT + 1e-4,
            "грейс {held_time} с"
        );
    }

    #[test]
    fn alert_drops_candidate_immediately() {
        let f = Fixture::new();
        let mut assist = TakedownAssist::new();
        let world = ground();
        assist.step(
            &world,
            &f.rules(),
            &attacker(),
            &[back_turned(1, 2.0)],
            false,
            DT,
        );
        let alerted = [guard(1, Vec3::new(0.0, 0.0, -2.0), Vec3::NEG_Z, Alerted)];
        let (hint, _) = assist.step(&world, &f.rules(), &attacker(), &alerted, false, DT);
        assert_eq!(hint, TakedownHint::Blocked(0, TakedownBlock::VictimAlerted));
    }

    /// Первый кандидат на 1,5 м; затем появляется второй, чья оценка лучше на `advantage`.
    fn switches_for(advantage: f32) -> bool {
        let f = Fixture::new();
        let t = &f.tuning;
        let world = ground();
        let mut assist = TakedownAssist::new();
        let first = back_turned(1, 2.0);
        assist.step(&world, &f.rules(), &attacker(), &[first], false, DT);
        // Оценка по дистанции: distance_score_weight · d / engage_distance.
        let closer = 2.0 - advantage * t.engage_distance / t.distance_score_weight;
        let second = guard(2, Vec3::new(0.0, 0.0, -closer), Vec3::NEG_Z, Unaware);
        let (hint, _) = assist.step(&world, &f.rules(), &attacker(), &[first, second], false, DT);
        hint == TakedownHint::Ready(1)
    }

    #[test]
    fn hysteresis_needs_a_clear_advantage() {
        assert!(!switches_for(0.1), "разница 0,1 — без переключения");
        assert!(switches_for(0.3), "разница 0,3 — переключение");
    }

    #[test]
    fn approach_eases_into_the_pose() {
        let f = Fixture::new();
        let (from, pose) = (Vec3::ZERO, Vec3::new(0.0, 0.0, -1.5));
        assert_eq!(approach_point(from, pose, &f.tuning, 0.0), from);
        assert!(approach_point(from, pose, &f.tuning, 1.0).distance(pose) < 1e-5);
        let half = approach_point(from, pose, &f.tuning, 0.5).distance(from);
        assert!(
            half > 0.75,
            "к середине времени пройдено больше половины пути"
        );
    }

    #[test]
    fn slide_extends_engage_distance() {
        let f = Fixture::new();
        let t = &f.tuning;
        let distance = (t.engage_distance + t.slide_engage_distance) * 0.5;
        let victims = [back_turned(1, distance)];
        let (_, standing) = select(&ground(), &f.rules(), &attacker(), &victims);
        assert_eq!(
            standing,
            TakedownHint::None,
            "шагом на {distance} м — далеко"
        );
        let sliding = Attacker {
            sliding: true,
            ..attacker()
        };
        let (_, hint) = select(&ground(), &f.rules(), &sliding, &victims);
        assert_eq!(
            hint,
            TakedownHint::Ready(0),
            "в подкате на {distance} м — можно"
        );
        let too_far = [back_turned(1, t.slide_engage_distance + 0.1)];
        let (_, hint) = select(&ground(), &f.rules(), &sliding, &too_far);
        assert_eq!(hint, TakedownHint::None);
        // Подкат не отменяет правило «со спины»: лицом к лицу убийства нет.
        let facing = [guard(1, Vec3::new(0.0, 0.0, -distance), Vec3::Z, Unaware)];
        let (_, hint) = select(&ground(), &f.rules(), &sliding, &facing);
        assert_eq!(hint, TakedownHint::Blocked(0, TakedownBlock::NotBehind));
    }

    #[test]
    fn hint_codes_are_stable() {
        assert_eq!(TakedownHint::None.kind_code(), 0);
        assert_eq!(TakedownHint::Ready(2).index(), 2);
        assert_eq!(TakedownHint::None.index(), -1);
        assert_eq!(
            TakedownHint::Blocked(0, TakedownBlock::NotBehind).block_code(),
            2
        );
    }
}
