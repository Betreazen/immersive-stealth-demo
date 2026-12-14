//! Передвижение игрока: скорость, стойка, прыжок, шаги и заметность.
//!
//! Модель не двигает тело: она считает желаемую скорость, а коллизии и скольжение остаются движку
//! (`CharacterBody3D::move_and_slide`). Так логика «как ощущается бег» тестируется без сцены.
//!
//! На земле работает модель Source (`gamemovement.cpp`, Friction/Accelerate): трение отнимает долю
//! скорости, ускорение прибавляет долю целевой скорости. Разгон быстрый, а остановка идёт с коротким
//! экспоненциальным «хвостом» — так у тела появляется масса. Прыжок прощает неточность ввода: время
//! койота после схода с края и буфер нажатия до касания земли (Maddy Thorson, «Celeste and
//! Forgiveness»).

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
    /// Прыжок нажат на этом кадре (буфер нажатия живёт внутри модели).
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

impl Gait {
    /// Числовой код для Godot. Порядок стабилен.
    pub const fn code(self) -> i64 {
        match self {
            Self::Idle => 0,
            Self::Walk => 1,
            Self::Run => 2,
            Self::Sneak => 3,
        }
    }
}

/// Результат шага передвижения.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocomotionStep {
    pub velocity: Vec3,
    pub crouching: bool,
    pub gait: Gait,
    pub jumped: bool,
    /// На этом кадре сделан шаг (нога коснулась земли), даже бесшумный.
    pub stepped: bool,
    /// Радиус шума шага, если на этом кадре случился шаг и он слышен.
    pub footstep_radius: Option<f32>,
    /// Радиус шума приземления, если игрок приземлился на этом кадре.
    pub landing_radius: Option<f32>,
    /// Скорость удара о землю, если игрок приземлился на этом кадре (м/с, ≥ 0).
    pub landing_impact: Option<f32>,
    /// Фаза шага в [0, 1): 0 — момент шага (и шума). Для покачивания камеры.
    pub stride_phase: f32,
    /// Какая нога: меняется на каждом шаге.
    pub stride_parity: bool,
    /// Желаемая горизонтальная скорость по вводу (длина ввода × скорость походки), м/с.
    pub wish_speed: f32,
    /// Насколько игрока легко заметить сейчас.
    pub exposure: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LocomotionModel {
    crouching: bool,
    stride_progress: f32,
    /// Длина шага походки, по которой копился `stride_progress`; 0 — ещё не шли.
    stride_length: f32,
    stride_parity: bool,
    was_on_floor: bool,
    air_vertical_speed: f32,
    /// Сколько секунд тело не на земле (для времени койота).
    time_since_floor: f32,
    /// После схода с края уже прыгнули: второй прыжок в воздухе запрещён.
    coyote_spent: bool,
    /// Сколько ещё секунд помнится нажатие прыжка.
    jump_buffer_left: f32,
}

impl Default for LocomotionModel {
    fn default() -> Self {
        Self::new()
    }
}

impl LocomotionModel {
    pub fn new() -> Self {
        Self {
            crouching: false,
            stride_progress: 0.0,
            stride_length: 0.0,
            stride_parity: false,
            was_on_floor: true,
            air_vertical_speed: 0.0,
            time_since_floor: 0.0,
            coyote_spent: false,
            jump_buffer_left: 0.0,
        }
    }

    pub fn crouching(&self) -> bool {
        self.crouching
    }

    /// Сбрасывает накопленное состояние после телепорта, виса и других внешних перемещений.
    /// Время койота после внешнего перемещения не действует: прыгнуть из воздуха после рывка нельзя.
    pub fn reset_motion(&mut self, on_floor: bool) {
        self.stride_progress = 0.0;
        self.stride_length = 0.0;
        self.was_on_floor = on_floor;
        self.air_vertical_speed = 0.0;
        self.time_since_floor = if on_floor { 0.0 } else { f32::INFINITY };
        self.coyote_spent = !on_floor;
        self.jump_buffer_left = 0.0;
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
        let (landed, impact) = self.detect_landing(body);

        let wish = clamp_length(Vec3::new(input.wish_dir.x, 0.0, input.wish_dir.z), 1.0);
        let wants_run = input.run && !self.crouching && wish.length_squared() > 0.0;
        let target_speed = if self.crouching {
            l.crouch_speed
        } else if wants_run {
            l.run_speed
        } else {
            l.walk_speed
        };
        let wish_speed = wish.length() * target_speed;
        let wish_dir = wish.normalize_or_zero();

        let jumped = self.try_jump(player, input, body, dt);
        let mut vertical = if jumped {
            l.jump_velocity
        } else if body.on_floor {
            body.velocity.y
        } else {
            body.velocity.y + body.gravity.y * dt
        };
        vertical = vertical.max(-l.max_fall_speed);

        let mut horizontal = Vec3::new(body.velocity.x, 0.0, body.velocity.z);
        if body.on_floor {
            if landed && impact >= l.landing_brake_min_impact {
                // Жёсткое приземление гасит разгон: падение с крыши не продолжается бегом.
                horizontal *= 1.0 - l.landing_brake;
            } else if !landed && !jumped {
                // В кадре приземления скорость ещё «воздушная», а в кадре прыжка трения нет.
                horizontal = apply_friction(horizontal, l.stop_speed, l.ground_friction, dt);
            }
            horizontal = accelerate(horizontal, wish_dir, wish_speed, l.ground_accel_rate, dt);
        } else {
            horizontal = move_toward(horizontal, wish_dir * wish_speed, l.air_acceleration * dt);
        }

        let speed = horizontal.length();
        let gait = self.classify_gait(player, noise, speed, wants_run, body.on_floor);
        let (stepped, footstep_radius) = self.advance_stride(player, noise, gait, speed, dt);

        LocomotionStep {
            velocity: Vec3::new(horizontal.x, vertical, horizontal.z),
            crouching: self.crouching,
            gait,
            jumped,
            stepped,
            footstep_radius,
            landing_radius: if landed {
                landing_radius(&noise.landing, impact)
            } else {
                None
            },
            landing_impact: landed.then_some(impact),
            stride_phase: self.stride_phase(),
            stride_parity: self.stride_parity,
            wish_speed,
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

    /// Приземлился ли игрок на этом кадре и с какой скоростью удара.
    fn detect_landing(&mut self, body: BodyContext) -> (bool, f32) {
        let landed = body.on_floor && !self.was_on_floor;
        let impact = self.air_vertical_speed;
        if body.on_floor {
            self.air_vertical_speed = 0.0;
        } else {
            self.air_vertical_speed = (-body.velocity.y).max(0.0);
        }
        self.was_on_floor = body.on_floor;
        (landed, impact)
    }

    /// Время койота и буфер прыжка. Возвращает, прыгнул ли игрок на этом кадре.
    fn try_jump(
        &mut self,
        player: &PlayerTuning,
        input: LocomotionInput,
        body: BodyContext,
        dt: f32,
    ) -> bool {
        let l = &player.locomotion;
        if body.on_floor {
            self.time_since_floor = 0.0;
            self.coyote_spent = false;
        } else {
            self.time_since_floor += dt;
        }
        if input.jump {
            self.jump_buffer_left = l.jump_buffer_time;
        } else {
            self.jump_buffer_left = (self.jump_buffer_left - dt).max(0.0);
        }

        let grounded =
            body.on_floor || (!self.coyote_spent && self.time_since_floor <= l.coyote_time);
        // Прыжок с зажатым приседом не делается: иначе капсула мигнёт «встал — присел» за кадр.
        let can_rise = !input.crouch && (!self.crouching || body.can_stand);
        if self.jump_buffer_left > 0.0 && grounded && can_rise {
            self.crouching = false;
            self.jump_buffer_left = 0.0;
            self.coyote_spent = true;
            return true;
        }
        false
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

    /// Копит пройденный путь. Возвращает (шаг сделан, радиус шума шага).
    ///
    /// Фаза шага не сбрасывается при остановке и сохраняется при смене походки (путь пересчитывается
    /// на новую длину шага): покачивание камеры, построенное на фазе, не прыгает.
    ///
    /// Быстрее скорости походки (присел на бегу, ещё не затормозив) шаг удлиняется, а не учащается:
    /// темп шагов не выше естественного для походки, и камера не трясётся мелкой дрожью.
    fn advance_stride(
        &mut self,
        player: &PlayerTuning,
        noise: &NoiseTuning,
        gait: Gait,
        speed: f32,
        dt: f32,
    ) -> (bool, Option<f32>) {
        let (f, l) = (&noise.footsteps, &player.locomotion);
        let (base_stride, gait_speed, radius) = match gait {
            Gait::Idle => return (false, None),
            Gait::Walk => (f.walk_stride, l.walk_speed, f.walk_radius),
            Gait::Run => (f.run_stride, l.run_speed, f.run_radius),
            Gait::Sneak => (f.crouch_stride, l.crouch_speed, f.crouch_radius),
        };
        let stride = base_stride * (speed / gait_speed).max(1.0);
        if self.stride_length > 0.0 && self.stride_length != stride {
            self.stride_progress *= stride / self.stride_length;
        }
        self.stride_length = stride;
        self.stride_progress += speed * dt;
        if self.stride_progress < stride {
            return (false, None);
        }
        self.stride_progress = (self.stride_progress - stride).min(stride);
        self.stride_parity = !self.stride_parity;
        (true, (radius > 0.0).then_some(radius))
    }

    fn stride_phase(&self) -> f32 {
        if self.stride_length > 0.0 {
            (self.stride_progress / self.stride_length).clamp(0.0, 1.0 - f32::EPSILON)
        } else {
            0.0
        }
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

/// Трение Source: скорость теряет `max(|h|, stop_speed) · friction · dt`, но не меняет знак.
fn apply_friction(h: Vec3, stop_speed: f32, friction: f32, dt: f32) -> Vec3 {
    let speed = h.length();
    if speed <= f32::EPSILON {
        return Vec3::ZERO;
    }
    let drop = speed.max(stop_speed) * friction * dt;
    h * ((speed - drop).max(0.0) / speed)
}

/// Ускорение Source: прибавка вдоль `wish_dir` не больше `rate · wish_speed · dt` и не выше
/// целевой скорости по этому направлению.
fn accelerate(h: Vec3, wish_dir: Vec3, wish_speed: f32, rate: f32, dt: f32) -> Vec3 {
    let current = h.dot(wish_dir);
    let add = wish_speed - current;
    if add <= 0.0 {
        return h;
    }
    h + wish_dir * (rate * wish_speed * dt).min(add)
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

    fn airborne(velocity: Vec3) -> BodyContext {
        BodyContext {
            on_floor: false,
            ..grounded(velocity)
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

    fn jump() -> LocomotionInput {
        LocomotionInput {
            jump: true,
            ..LocomotionInput::default()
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

    /// Время (с), за которое скорость с места достигает 90 % установившейся.
    fn time_to_90_percent(input: LocomotionInput, target: f32) -> f32 {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let mut velocity = Vec3::ZERO;
        for frame in 1..=120 {
            velocity = m
                .step(&t.player, &t.noise, input, grounded(velocity), DT)
                .velocity;
            if velocity.length() >= 0.9 * target {
                return frame as f32 * DT;
            }
        }
        panic!("скорость {target} не набрана за 2 с");
    }

    /// Время остановки с установившейся скорости; проверяет монотонность торможения.
    fn time_to_stop(run: bool) -> f32 {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let (mut velocity, _) = simulate(&mut m, forward(run, false), 2.0);
        let mut previous = velocity.length();
        for frame in 1..=120 {
            velocity = m
                .step(
                    &t.player,
                    &t.noise,
                    LocomotionInput::default(),
                    grounded(velocity),
                    DT,
                )
                .velocity;
            let speed = velocity.length();
            assert!(speed <= previous + 1e-6, "торможение не монотонно");
            previous = speed;
            if speed < 0.01 {
                return frame as f32 * DT;
            }
        }
        panic!("не остановился за 2 с");
    }

    #[test]
    fn walking_reaches_walk_speed() {
        let t = tuning();
        let (v, _) = simulate(&mut LocomotionModel::new(), forward(false, false), 1.0);
        assert!((v.length() - t.player.locomotion.walk_speed).abs() < 1e-3);
    }

    #[test]
    fn running_reaches_run_speed() {
        let t = tuning();
        let (v, _) = simulate(&mut LocomotionModel::new(), forward(true, false), 1.0);
        assert!((v.length() - t.player.locomotion.run_speed).abs() < 1e-3);
    }

    #[test]
    fn acceleration_is_quick_but_not_instant() {
        let t = tuning();
        let l = &t.player.locomotion;
        for (input, target) in [
            (forward(false, false), l.walk_speed),
            (forward(true, false), l.run_speed),
        ] {
            let time = time_to_90_percent(input, target);
            assert!((0.08..=0.16).contains(&time), "90 % от {target}: {time} с");
        }
    }

    #[test]
    fn stopping_has_a_short_tail() {
        let walk = time_to_stop(false);
        let run = time_to_stop(true);
        assert!(
            (0.18..=0.28).contains(&walk),
            "остановка с ходьбы: {walk} с"
        );
        assert!((0.24..=0.36).contains(&run), "остановка с бега: {run} с");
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
        let s = m.step(&t.player, &t.noise, jump(), grounded(Vec3::ZERO), DT);
        assert!(s.jumped && s.velocity.y > 0.0);
        let s2 = m.step(&t.player, &t.noise, jump(), airborne(s.velocity), DT);
        assert!(!s2.jumped && s2.velocity.y < s.velocity.y);
    }

    /// Сходит с края на первом кадре, ждёт `delay` секунд в воздухе и нажимает прыжок.
    fn jump_after_leaving_edge(delay: f32) -> (LocomotionModel, bool) {
        let t = tuning();
        let mut m = LocomotionModel::new();
        m.step(
            &t.player,
            &t.noise,
            forward(false, false),
            grounded(Vec3::ZERO),
            DT,
        );
        let mut velocity = Vec3::ZERO;
        let frames = (delay / DT).round() as usize;
        for _ in 0..frames {
            velocity = m
                .step(
                    &t.player,
                    &t.noise,
                    LocomotionInput::default(),
                    airborne(velocity),
                    DT,
                )
                .velocity;
        }
        let jumped = m
            .step(&t.player, &t.noise, jump(), airborne(velocity), DT)
            .jumped;
        (m, jumped)
    }

    #[test]
    fn coyote_time_forgives_late_jump() {
        assert!(
            jump_after_leaving_edge(0.10).1,
            "прыжок через 0,10 с после края"
        );
        assert!(!jump_after_leaving_edge(0.20).1, "через 0,20 с — уже нет");
    }

    #[test]
    fn coyote_jump_cannot_repeat_in_the_air() {
        let t = tuning();
        let (mut m, jumped) = jump_after_leaving_edge(0.05);
        assert!(jumped);
        let again = m.step(&t.player, &t.noise, jump(), airborne(Vec3::Y), DT);
        assert!(!again.jumped, "второй прыжок в воздухе");
    }

    /// Нажимает прыжок в воздухе за `lead` секунд до касания земли.
    fn jump_pressed_before_landing(lead: f32) -> bool {
        let t = tuning();
        let mut m = LocomotionModel::new();
        m.reset_motion(false);
        let falling = airborne(Vec3::new(0.0, -3.0, 0.0));
        m.step(&t.player, &t.noise, jump(), falling, DT);
        for _ in 1..(lead / DT).round() as usize {
            m.step(&t.player, &t.noise, LocomotionInput::default(), falling, DT);
        }
        m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(Vec3::ZERO),
            DT,
        )
        .jumped
    }

    #[test]
    fn jump_buffer_fires_on_landing() {
        assert!(jump_pressed_before_landing(0.10), "нажатие за 0,10 с");
        assert!(!jump_pressed_before_landing(0.25), "нажатие за 0,25 с");
    }

    #[test]
    fn hard_landing_makes_noise() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let falling = airborne(Vec3::new(0.0, -12.0, 0.0));
        m.step(&t.player, &t.noise, LocomotionInput::default(), falling, DT);
        let s = m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(Vec3::ZERO),
            DT,
        );
        assert!(s.landing_radius.is_some());
        assert!((s.landing_impact.unwrap() - 12.0).abs() < 1e-4);
    }

    #[test]
    fn hard_landing_brakes_horizontal_speed() {
        let t = tuning();
        let l = &t.player.locomotion;
        let mut m = LocomotionModel::new();
        let carried = Vec3::new(4.0, 0.0, 0.0);
        let impact = l.landing_brake_min_impact + 1.0;
        m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            airborne(carried - Vec3::Y * impact),
            DT,
        );
        let s = m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(carried),
            DT,
        );
        let expected = carried.length() * (1.0 - l.landing_brake);
        assert!((s.velocity.length() - expected).abs() < 1e-3, "{s:?}");
    }

    #[test]
    fn soft_landing_keeps_speed() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let carried = Vec3::new(4.0, 0.0, 0.0);
        m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            airborne(carried - Vec3::Y),
            DT,
        );
        let s = m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(carried),
            DT,
        );
        assert!((s.velocity.length() - carried.length()).abs() < 1e-3);
    }

    #[test]
    fn footstep_happens_exactly_when_stride_phase_wraps() {
        let t = tuning();
        for input in [
            forward(false, false),
            forward(true, false),
            forward(false, true),
        ] {
            let mut m = LocomotionModel::new();
            let mut velocity = Vec3::ZERO;
            let mut phase = 0.0;
            let mut steps = 0;
            for _ in 0..(10.0 / DT) as usize {
                let s = m.step(&t.player, &t.noise, input, grounded(velocity), DT);
                velocity = s.velocity;
                let wrapped = s.stride_phase < phase;
                assert_eq!(s.stepped, wrapped, "шаг ⇔ переход фазы через 1: {input:?}");
                if s.footstep_radius.is_some() {
                    assert!(s.stepped);
                }
                steps += usize::from(s.stepped);
                phase = s.stride_phase;
            }
            assert!(steps > 10, "{input:?}: {steps} шагов за 10 с");
        }
    }

    #[test]
    fn stride_phase_survives_gait_change_and_stops() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let (velocity, _) = simulate(&mut m, forward(false, false), 0.7);
        let before = m.stride_phase();
        let s = m.step(
            &t.player,
            &t.noise,
            forward(true, false),
            grounded(velocity),
            DT,
        );
        assert!((s.stride_phase - before).abs() < 0.05, "смена походки");
        let s = m.step(
            &t.player,
            &t.noise,
            LocomotionInput::default(),
            grounded(Vec3::ZERO),
            DT,
        );
        assert_eq!(s.gait, Gait::Idle);
        assert!((s.stride_phase - m.stride_phase()).abs() < 1e-6);
    }

    #[test]
    fn crouching_lowers_exposure() {
        let t = tuning();
        assert!(exposure(&t.player, true, Gait::Sneak) < exposure(&t.player, false, Gait::Walk));
        assert!(exposure(&t.player, false, Gait::Run) > exposure(&t.player, false, Gait::Walk));
    }
}
