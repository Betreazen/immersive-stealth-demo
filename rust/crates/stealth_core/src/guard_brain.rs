//! Поведение охранника: что делать при данном уровне осведомлённости.
//!
//! Мозг получает снимок осведомлённости и своё положение и возвращает намерение: куда идти, с какой
//! скоростью, куда смотреть, кричать ли. Движение по навигационной сетке, повороты и анимации — дело
//! движка. Мозг детерминирован: случайные точки поиска берутся из своего генератора с зерном.

use glam::Vec3;

use crate::awareness::{AwarenessSnapshot, AwarenessState};
use crate::config::BehaviourProfile;
use crate::rng::Pcg32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardMode {
    Patrol,
    Return,
    Investigate,
    Search,
    Chase,
}

impl GuardMode {
    /// Числовой код для Godot. Порядок стабилен.
    pub const fn code(self) -> i64 {
        match self {
            Self::Patrol => 0,
            Self::Return => 1,
            Self::Investigate => 2,
            Self::Search => 3,
            Self::Chase => 4,
        }
    }
}

/// Точка маршрута патруля. Расставляется в редакторе уровня.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PatrolPoint {
    pub position: Vec3,
    /// Сколько стоять в точке, с.
    pub wait: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrainInput {
    pub awareness: AwarenessSnapshot,
    pub position: Vec3,
    /// Движок дошёл до цели прошлого намерения (или до ближайшей достижимой к ней точки).
    pub reached_target: bool,
    pub dt: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GuardIntent {
    pub mode: GuardMode,
    /// Куда идти. `None` — стоять на месте.
    pub move_target: Option<Vec3>,
    pub speed: f32,
    /// Куда смотреть. `None` — по направлению движения.
    pub look_at: Option<Vec3>,
    /// Скорость поворота, °/с: на звук и при проверке медленнее, чем в патруле и погоне.
    pub turn_speed: f32,
    /// Крикнуть союзникам «тревога» на этом кадре.
    pub shout: bool,
    /// Нарушитель пойман.
    pub catch_intruder: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum InvestigatePhase {
    /// Замер и смотрит на источник.
    React { left: f32 },
    /// Идёт к источнику.
    Approach,
    /// Осматривается на месте.
    LookAround { left: f32 },
    /// Ждёт, пока успокоится.
    Hold,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GuardBrain {
    route: Vec<PatrolPoint>,
    home: Vec3,
    route_index: usize,
    patrol_wait: Option<f32>,
    mode: GuardMode,
    investigate: InvestigatePhase,
    seen_focus_revision: u32,
    seen_alarm_revision: u32,
    search_points: Vec<Vec3>,
    search_index: usize,
    search_wait: f32,
    shout_cooldown: f32,
    rng: Pcg32,
}

impl GuardBrain {
    /// `home` — где стоять, если маршрут пуст. `seed` делает поиск воспроизводимым.
    pub fn new(route: Vec<PatrolPoint>, home: Vec3, seed: u64) -> Self {
        Self {
            route,
            home,
            route_index: 0,
            patrol_wait: None,
            mode: GuardMode::Patrol,
            investigate: InvestigatePhase::Hold,
            seen_focus_revision: 0,
            seen_alarm_revision: 0,
            search_points: Vec::new(),
            search_index: 0,
            search_wait: 0.0,
            shout_cooldown: 0.0,
            rng: Pcg32::new(seed, 0x5EA2C4),
        }
    }

    pub fn mode(&self) -> GuardMode {
        self.mode
    }

    pub fn think(&mut self, b: &BehaviourProfile, input: &BrainInput) -> GuardIntent {
        let a = &input.awareness;
        let shout = self.update_shout(b, a, input.dt);
        let focus_changed = a.focus_revision != self.seen_focus_revision;
        self.seen_focus_revision = a.focus_revision;

        let mut intent = match a.state {
            AwarenessState::Alerted => self.chase(b, input),
            AwarenessState::Searching => self.search(b, input, focus_changed),
            AwarenessState::Suspicious => self.investigate(b, input, focus_changed),
            AwarenessState::Unaware => self.patrol(b, input),
        };
        intent.shout = shout;
        intent.turn_speed = if self.mode == GuardMode::Investigate {
            b.alert_turn_speed_deg
        } else {
            b.turn_speed_deg
        };
        intent
    }

    fn update_shout(&mut self, b: &BehaviourProfile, a: &AwarenessSnapshot, dt: f32) -> bool {
        self.shout_cooldown = (self.shout_cooldown - dt).max(0.0);
        if a.alarm_revision == self.seen_alarm_revision {
            return false;
        }
        self.seen_alarm_revision = a.alarm_revision;
        if self.shout_cooldown > 0.0 {
            return false;
        }
        self.shout_cooldown = b.shout_cooldown;
        true
    }

    fn chase(&mut self, b: &BehaviourProfile, input: &BrainInput) -> GuardIntent {
        self.mode = GuardMode::Chase;
        let a = &input.awareness;
        let catch_intruder = a.sees_intruder
            && a.focus
                .is_some_and(|f| f.distance(input.position) <= b.catch_distance);
        GuardIntent {
            mode: self.mode,
            move_target: a.focus,
            speed: b.chase_speed,
            look_at: a.focus,
            turn_speed: b.turn_speed_deg,
            shout: false,
            catch_intruder,
        }
    }

    fn search(
        &mut self,
        b: &BehaviourProfile,
        input: &BrainInput,
        focus_changed: bool,
    ) -> GuardIntent {
        if self.mode != GuardMode::Search || focus_changed || self.search_points.is_empty() {
            let center = input.awareness.focus.unwrap_or(input.position);
            self.plan_search(b, center);
        }
        self.mode = GuardMode::Search;

        let target = self.search_points[self.search_index];
        let mut move_target = Some(target);
        if arrived(b, input, target) {
            move_target = None;
            self.search_wait += input.dt;
            if self.search_wait >= b.search_point_wait {
                self.search_wait = 0.0;
                self.search_index = (self.search_index + 1) % self.search_points.len();
            }
        }
        GuardIntent {
            mode: self.mode,
            move_target,
            speed: b.search_speed,
            ..idle()
        }
    }

    fn plan_search(&mut self, b: &BehaviourProfile, center: Vec3) {
        // Первая точка — само место, затем точки в круге вокруг (равномерно по площади).
        let extra = (0..b.search_point_count).map(|_| {
            let angle = self.rng.range(0.0, std::f32::consts::TAU);
            let radius = b.search_radius * self.rng.next_f32().sqrt();
            center + Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius)
        });
        self.search_points = std::iter::once(center).chain(extra).collect();
        self.search_index = 0;
        self.search_wait = 0.0;
    }

    fn investigate(
        &mut self,
        b: &BehaviourProfile,
        input: &BrainInput,
        focus_changed: bool,
    ) -> GuardIntent {
        if self.mode != GuardMode::Investigate {
            self.investigate = InvestigatePhase::React {
                left: b.reaction_delay,
            };
        } else if focus_changed {
            // Уже настороже: на новый звук идёт сразу, без повторной паузы.
            self.investigate = InvestigatePhase::Approach;
        }
        self.mode = GuardMode::Investigate;

        let focus = input.awareness.focus;
        let dt = input.dt;
        let (next, move_target, look_at) = match (self.investigate, focus) {
            (InvestigatePhase::React { left }, _) if left > dt => {
                // «Хм?»: сначала замер без поворота, потом медленный поворот к источнику.
                let frozen = b.reaction_delay - left < b.hear_turn_delay;
                let look = if frozen { None } else { focus };
                (InvestigatePhase::React { left: left - dt }, None, look)
            }
            (InvestigatePhase::React { .. }, Some(f)) => {
                (InvestigatePhase::Approach, Some(f), None)
            }
            (InvestigatePhase::Approach, Some(f)) if !arrived(b, input, f) => {
                (InvestigatePhase::Approach, Some(f), None)
            }
            (InvestigatePhase::React { .. } | InvestigatePhase::Approach, _) => (
                InvestigatePhase::LookAround {
                    left: b.investigate_look_time,
                },
                None,
                None,
            ),
            (InvestigatePhase::LookAround { left }, _) if left > dt => {
                (InvestigatePhase::LookAround { left: left - dt }, None, None)
            }
            (InvestigatePhase::LookAround { .. } | InvestigatePhase::Hold, _) => {
                (InvestigatePhase::Hold, None, None)
            }
        };
        self.investigate = next;
        GuardIntent {
            mode: self.mode,
            move_target,
            speed: b.investigate_speed,
            look_at,
            ..idle()
        }
    }

    fn patrol(&mut self, b: &BehaviourProfile, input: &BrainInput) -> GuardIntent {
        if matches!(
            self.mode,
            GuardMode::Investigate | GuardMode::Search | GuardMode::Chase
        ) {
            self.route_index = self.nearest_route_point(input.position);
            self.patrol_wait = None;
            self.mode = GuardMode::Return;
        }

        let Some(point) = self.route.get(self.route_index).copied() else {
            let move_target = (!arrived(b, input, self.home)).then_some(self.home);
            self.mode = GuardMode::Patrol;
            return GuardIntent {
                mode: self.mode,
                move_target,
                speed: b.patrol_speed,
                ..idle()
            };
        };

        if let Some(left) = self.patrol_wait {
            let left = left - input.dt;
            if left > 0.0 {
                self.patrol_wait = Some(left);
                return GuardIntent {
                    mode: self.mode,
                    speed: b.patrol_speed,
                    ..idle()
                };
            }
            self.patrol_wait = None;
            self.route_index = (self.route_index + 1) % self.route.len();
        } else if arrived(b, input, point.position) {
            self.mode = GuardMode::Patrol;
            self.patrol_wait = Some(point.wait);
            return GuardIntent {
                mode: self.mode,
                speed: b.patrol_speed,
                ..idle()
            };
        }

        let target = self.route[self.route_index].position;
        GuardIntent {
            mode: self.mode,
            move_target: Some(target),
            speed: b.patrol_speed,
            ..idle()
        }
    }

    fn nearest_route_point(&self, position: Vec3) -> usize {
        self.route
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.position
                    .distance_squared(position)
                    .total_cmp(&b.position.distance_squared(position))
            })
            .map_or(0, |(i, _)| i)
    }
}

fn arrived(b: &BehaviourProfile, input: &BrainInput, target: Vec3) -> bool {
    let flat = Vec3::new(
        target.x - input.position.x,
        0.0,
        target.z - input.position.z,
    );
    input.reached_target || flat.length() <= b.arrive_distance
}

const fn idle() -> GuardIntent {
    GuardIntent {
        mode: GuardMode::Patrol,
        move_target: None,
        speed: 0.0,
        look_at: None,
        turn_speed: 0.0,
        shout: false,
        catch_intruder: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::awareness::AwarenessModel;
    use crate::test_support::tuning;

    const DT: f32 = 0.1;

    fn behaviour() -> BehaviourProfile {
        tuning().guards.behaviours["guard"].clone()
    }

    fn snapshot(state: AwarenessState, focus: Option<Vec3>) -> AwarenessSnapshot {
        AwarenessSnapshot {
            state,
            focus,
            ..AwarenessModel::new().snapshot()
        }
    }

    fn input(awareness: AwarenessSnapshot, position: Vec3) -> BrainInput {
        BrainInput {
            awareness,
            position,
            reached_target: false,
            dt: DT,
        }
    }

    fn route() -> Vec<PatrolPoint> {
        vec![
            PatrolPoint {
                position: Vec3::ZERO,
                wait: 0.5,
            },
            PatrolPoint {
                position: Vec3::new(10.0, 0.0, 0.0),
                wait: 0.5,
            },
        ]
    }

    #[test]
    fn patrols_waits_and_moves_on() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 1);
        let calm = snapshot(AwarenessState::Unaware, None);

        let at_first = brain.think(&b, &input(calm, Vec3::ZERO));
        assert_eq!(at_first.move_target, None, "ждёт в первой точке");
        for _ in 0..5 {
            brain.think(&b, &input(calm, Vec3::ZERO));
        }
        let leaving = brain.think(&b, &input(calm, Vec3::ZERO));
        assert_eq!(leaving.move_target, Some(Vec3::new(10.0, 0.0, 0.0)));
        assert_eq!(leaving.speed, b.patrol_speed);
    }

    #[test]
    fn suspicious_guard_freezes_then_investigates() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 1);
        let noise = Vec3::new(0.0, 0.0, 8.0);
        let mut s = snapshot(AwarenessState::Suspicious, Some(noise));
        s.focus_revision = 1;

        let first = brain.think(&b, &input(s, Vec3::ZERO));
        assert_eq!(first.mode, GuardMode::Investigate);
        assert_eq!(first.move_target, None, "сначала замирает");
        assert_eq!(first.look_at, None, "и не поворачивается сразу");
        assert_eq!(first.turn_speed, b.alert_turn_speed_deg);

        let frozen_steps = (b.hear_turn_delay / DT).ceil() as usize;
        let mut last = first;
        for _ in 0..frozen_steps {
            last = brain.think(&b, &input(s, Vec3::ZERO));
        }
        assert_eq!(last.move_target, None);
        assert_eq!(
            last.look_at,
            Some(noise),
            "после паузы медленно поворачивается"
        );
        assert!(
            last.turn_speed < b.turn_speed_deg,
            "на звук медленнее, чем в погоне"
        );

        let steps = (b.reaction_delay / DT).ceil() as usize + 1;
        for _ in 0..steps {
            last = brain.think(&b, &input(s, Vec3::ZERO));
        }
        assert_eq!(last.move_target, Some(noise));
        assert_eq!(last.speed, b.investigate_speed);
    }

    #[test]
    fn alerted_guard_chases_shouts_once_and_catches() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 1);
        let intruder = Vec3::new(0.0, 0.0, 6.0);
        let mut s = snapshot(AwarenessState::Alerted, Some(intruder));
        s.sees_intruder = true;
        s.alarm_revision = 1;

        let first = brain.think(&b, &input(s, Vec3::ZERO));
        assert_eq!(first.mode, GuardMode::Chase);
        assert_eq!(
            first.turn_speed, b.turn_speed_deg,
            "в погоне — полная скорость поворота"
        );
        assert!(first.shout);
        assert!(!first.catch_intruder);
        assert!(
            !brain.think(&b, &input(s, Vec3::ZERO)).shout,
            "кричит один раз"
        );

        let close = brain.think(&b, &input(s, intruder - Vec3::Z * (b.catch_distance * 0.5)));
        assert!(close.catch_intruder);
    }

    #[test]
    fn repeated_alarm_within_cooldown_is_silent() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 1);
        let mut s = snapshot(AwarenessState::Searching, Some(Vec3::X));
        s.alarm_revision = 1;
        assert!(brain.think(&b, &input(s, Vec3::ZERO)).shout);
        s.alarm_revision = 2;
        assert!(!brain.think(&b, &input(s, Vec3::ZERO)).shout);
    }

    #[test]
    fn search_starts_at_focus_and_stays_in_radius() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 7);
        let center = Vec3::new(20.0, 0.0, 20.0);
        let mut s = snapshot(AwarenessState::Searching, Some(center));
        s.focus_revision = 1;
        let first = brain.think(&b, &input(s, Vec3::ZERO));
        assert_eq!(first.move_target, Some(center));
        assert_eq!(first.speed, b.search_speed);
        for p in &brain.search_points {
            assert!(p.distance(center) <= b.search_radius + 1e-4);
        }
        assert_eq!(brain.search_points.len(), b.search_point_count as usize + 1);
    }

    #[test]
    fn calms_down_and_returns_to_nearest_route_point() {
        let b = behaviour();
        let mut brain = GuardBrain::new(route(), Vec3::ZERO, 1);
        let mut s = snapshot(AwarenessState::Suspicious, Some(Vec3::new(9.0, 0.0, 3.0)));
        s.focus_revision = 1;
        brain.think(&b, &input(s, Vec3::new(9.0, 0.0, 2.0)));
        let back = brain.think(
            &b,
            &input(
                snapshot(AwarenessState::Unaware, None),
                Vec3::new(9.0, 0.0, 2.0),
            ),
        );
        assert_eq!(back.mode, GuardMode::Return);
        assert_eq!(back.move_target, Some(Vec3::new(10.0, 0.0, 0.0)));
    }
}
