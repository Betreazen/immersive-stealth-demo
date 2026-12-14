//! Передвижение игрока: скорость, стойка, прыжок, шаги и заметность.
//!
//! Модель не двигает тело: она считает желаемую скорость, а коллизии и скольжение остаются движку
//! (`CharacterBody3D::move_and_slide`). Так логика «как ощущается бег» тестируется без сцены.

use glam::Vec3;

use crate::config::{NoiseTuning, PlayerTuning};
use crate::noise::landing_radius;

/// Намерение игрока за кадр, уже переведённое в мировые координаты.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LocomotionInput {
    /// Желаемое направление по горизонтали, длина ≤ 1 (стик геймпада может дать меньше 1).
    pub wish_dir: Vec3,
    pub run: bool,
    pub crouch: bool,
    pub jump: bool,
}

/// Что движок знает о теле после прошлого кадра.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyContext {
    pub velocity: Vec3,
    pub on_floor: bool,
    /// Хватает ли места встать во весь рост (движок проверяет капсулой).
    pub can_stand: bool,
    pub gravity: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gait {
    Idle,
    Walk,
    Run,
    Sneak,
}

/// Результат шага передвижения.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocomotionStep {
    pub velocity: Vec3,
    pub crouching: bool,
    pub gait: Gait,
    pub jumped: bool,
    /// Радиус шума шага, если на этом кадре случился шаг.
    pub footstep_radius: Option<f32>,
    /// Радиус шума приземления, если игрок приземлился на этом кадре.
    pub landing_radius: Option<f32>,
    /// Насколько игрока легко заметить сейчас.
    pub exposure: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LocomotionModel {
    crouching: bool,
    stride_progress: f32,
    was_on_floor: bool,
    air_vertical_speed: f32,
}

impl LocomotionModel {
    pub fn new() -> Self {
        Self {
            was_on_floor: true,
            ..Self::default()
        }
    }

    pub fn crouching(&self) -> bool {
        self.crouching
    }

    /// Сбрасывает накопленное состояние после телепорта, виса и других внешних перемещений.
    pub fn reset_motion(&mut self, on_floor: bool) {
        self.stride_progress = 0.0;
        self.was_on_floor = on_floor;
        self.air_vertical_speed = 0.0;
    }

    pub fn step(
        &mut self,
        player: &PlayerTuning,
        noise: &NoiseTuning,
        input: LocomotionInput,
        body: BodyContext,
        dt: f32,
    ) -> LocomotionStep {
        let l = &player.locomotion;

        self.update_stance(input.crouch, body.can_stand);

        let landing = self.detect_landing(noise, body);

        let horizontal = Vec3::new(body.velocity.x, 0.0, body.velocity.z);
        let wish = clamp_length(Vec3::new(input.wish_dir.x, 0.0, input.wish_dir.z), 1.0);
        let wants_run = input.run && !self.crouching && wish.length_squared() > 0.0;
        let target_speed = if self.crouching {
            l.crouch_speed
        } else if wants_run {
            l.run_speed
        } else {
            l.walk_speed
        };
        let desired = wish * target_speed;

        let accel = match (body.on_floor, desired.length_squared() > 0.0) {
            (true, true) => l.ground_acceleration,
            (true, false) => l.ground_deceleration,
            (false, _) => l.air_acceleration,
        };
        let new_horizontal = move_toward(horizontal, desired, accel * dt);

        let mut vertical = body.velocity.y;
        let mut jumped = false;
        if body.on_floor {
            // Прыжок с зажатым приседом не делается: иначе капсула мигнёт «встал — присел» за кадр.
            if input.jump && !input.crouch && (!self.crouching || body.can_stand) {
                self.crouching = false;
                vertical = l.jump_velocity;
                jumped = true;
            }
        } else {
            vertical += body.gravity.y * dt;
        }
        vertical = vertical.max(-l.max_fall_speed);

        let speed = new_horizontal.length();
        let gait = self.classify_gait(player, noise, speed, wants_run, body.on_floor);
        let footstep_radius = self.advance_stride(noise, gait, speed, dt);

        LocomotionStep {
            velocity: Vec3::new(new_horizontal.x, vertical, new_horizontal.z),
            crouching: self.crouching,
            gait,
            jumped,
            footstep_radius,
            landing_radius: landing,
            exposure: exposure(player, self.crouching, gait),
        }
    }

    fn update_stance(&mut self, wants_crouch: bool, can_stand: bool) {
        if wants_crouch {
            self.crouching = true;
        } else if self.crouching && can_stand {
            self.crouching = false;
        }
    }

    fn detect_landing(&mut self, noise: &NoiseTuning, body: BodyContext) -> Option<f32> {
        let landed = body.on_floor && !self.was_on_floor;
        let impact = self.air_vertical_speed;
        if body.on_floor {
            self.air_vertical_speed = 0.0;
        } else {
            self.air_vertical_speed = (-body.velocity.y).max(0.0);
        }
        self.was_on_floor = body.on_floor;
        if landed {
            landing_radius(&noise.landing, impact)
        } else {
            None
        }
    }

    fn classify_gait(
        &self,
        player: &PlayerTuning,
        noise: &NoiseTuning,
        speed: f32,
        running: bool,
        on_floor: bool,
    ) -> Gait {
        let moving_threshold = noise.footsteps.min_speed_ratio * player.locomotion.walk_speed;
        if !on_floor || speed < moving_threshold {
            Gait::Idle
        } else if self.crouching {
            Gait::Sneak
        } else if running {
            Gait::Run
        } else {
            Gait::Walk
        }
    }

    fn advance_stride(
        &mut self,
        noise: &NoiseTuning,
        gait: Gait,
        speed: f32,
        dt: f32,
    ) -> Option<f32> {
        let f = &noise.footsteps;
        let (stride, radius) = match gait {
            Gait::Idle => {
                self.stride_progress = 0.0;
                return None;
            }
            Gait::Walk => (f.walk_stride, f.walk_radius),
            Gait::Run => (f.run_stride, f.run_radius),
            Gait::Sneak => (f.crouch_stride, f.crouch_radius),
        };
        self.stride_progress += speed * dt;
        if self.stride_progress < stride {
            return None;
        }
        self.stride_progress -= stride;
        (radius > 0.0).then_some(radius)
    }
}

/// Заметность игрока для зрения охранников.
pub fn exposure(player: &PlayerTuning, crouching: bool, gait: Gait) -> f32 {
    let e = &player.exposure;
    let base = if crouching { e.crouching } else { e.standing };
    let bonus = if gait == Gait::Run {
        e.running_bonus
    } else {
        0.0
    };
    base + bonus
}

fn clamp_length(v: Vec3, max: f32) -> Vec3 {
    let len = v.length();
    if len > max { v * (max / len) } else { v }
}

fn move_toward(from: Vec3, to: Vec3, max_delta: f32) -> Vec3 {
    let delta = to - from;
    let len = delta.length();
    if len <= max_delta || len <= f32::EPSILON {
        to
    } else {
        from + delta / len * max_delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::tuning;

    const DT: f32 = 1.0 / 60.0;
    const GRAVITY: Vec3 = Vec3::new(0.0, -9.8, 0.0);

    fn grounded(velocity: Vec3) -> BodyContext {
        BodyContext {
            velocity,
            on_floor: true,
            can_stand: true,
            gravity: GRAVITY,
        }
    }

    fn forward(run: bool, crouch: bool) -> LocomotionInput {
        LocomotionInput {
            wish_dir: Vec3::NEG_Z,
            run,
            crouch,
            jump: false,
        }
    }

    /// Прогоняет модель `seconds` секунд по ровному полу и возвращает число шагов с шумом.
    fn simulate(
        model: &mut LocomotionModel,
        input: LocomotionInput,
        seconds: f32,
    ) -> (Vec3, usize) {
        let t = tuning();
        let mut velocity = Vec3::ZERO;
        let mut noisy_steps = 0;
        for _ in 0..(seconds / DT) as usize {
            let step = model.step(&t.player, &t.noise, input, grounded(velocity), DT);
            velocity = step.velocity;
            noisy_steps += usize::from(step.footstep_radius.is_some());
        }
        (velocity, noisy_steps)
    }

    #[test]
    fn walking_reaches_walk_speed() {
        let t = tuning();
        let (v, _) = simulate(&mut LocomotionModel::new(), forward(false, false), 1.0);
        assert!((v.length() - t.player.locomotion.walk_speed).abs() < 1e-3);
    }

    #[test]
    fn running_is_faster_and_louder_than_walking() {
        let (walk_v, walk_steps) =
            simulate(&mut LocomotionModel::new(), forward(false, false), 3.0);
        let (run_v, run_steps) = simulate(&mut LocomotionModel::new(), forward(true, false), 3.0);
        assert!(run_v.length() > walk_v.length());
        assert!(run_steps > 0 && walk_steps > 0);
    }

    #[test]
    fn sneaking_is_silent_with_shipped_tuning() {
        let (_, steps) = simulate(&mut LocomotionModel::new(), forward(false, true), 3.0);
        assert_eq!(steps, 0, "в поставляемых настройках присед бесшумный");
    }

    #[test]
    fn crouch_cannot_run() {
        let t = tuning();
        let (v, _) = simulate(&mut LocomotionModel::new(), forward(true, true), 1.0);
        assert!((v.length() - t.player.locomotion.crouch_speed).abs() < 1e-3);
    }

    #[test]
    fn stays_crouched_under_low_ceiling() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        m.step(
            &t.player,
            &t.noise,
            forward(false, true),
            grounded(Vec3::ZERO),
            DT,
        );
        let low = BodyContext {
            can_stand: false,
            ..grounded(Vec3::ZERO)
        };
        let step = m.step(&t.player, &t.noise, forward(false, false), low, DT);
        assert!(step.crouching);
    }

    #[test]
    fn jump_only_from_floor() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let jump = LocomotionInput {
            jump: true,
            ..LocomotionInput::default()
        };
        let s = m.step(&t.player, &t.noise, jump, grounded(Vec3::ZERO), DT);
        assert!(s.jumped && s.velocity.y > 0.0);
        let airborne = BodyContext {
            on_floor: false,
            ..grounded(s.velocity)
        };
        let s2 = m.step(&t.player, &t.noise, jump, airborne, DT);
        assert!(!s2.jumped && s2.velocity.y < s.velocity.y);
    }

    #[test]
    fn hard_landing_makes_noise() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let falling = BodyContext {
            on_floor: false,
            ..grounded(Vec3::new(0.0, -12.0, 0.0))
        };
        m.step(&t.player, &t.noise, LocomotionInput::default(), falling, DT);
        let s = m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(Vec3::ZERO),
            DT,
        );
        assert!(s.landing_radius.is_some());
    }

    #[test]
    fn crouching_lowers_exposure() {
        let t = tuning();
        assert!(exposure(&t.player, true, Gait::Sneak) < exposure(&t.player, false, Gait::Walk));
        assert!(exposure(&t.player, false, Gait::Run) > exposure(&t.player, false, Gait::Walk));
    }
}
