//! Передвижение игрока: скорость, стойка, прыжок, подкат, шаги и заметность.
//!
//! Модель не двигает тело: она считает желаемую скорость, а коллизии и скольжение остаются движку
//! (`CharacterBody3D::move_and_slide`). Так логика «как ощущается бег» тестируется без сцены.
//!
//! На земле работает модель Source (`gamemovement.cpp`, Friction/Accelerate): трение отнимает долю
//! скорости, ускорение прибавляет долю целевой скорости. Разгон быстрый, а остановка идёт с коротким
//! экспоненциальным «хвостом» — так у тела появляется масса. Прыжок прощает неточность ввода: время
//! койота после схода с края и буфер нажатия до касания земли (Maddy Thorson, «Celeste and
//! Forgiveness»).
//!
//! Подкат (Dishonored 2: присед на бегу) — сцепка «бег → подкат → прыжок». Начинается по нажатию
//! приседа на земле на скорости бега или при приземлении с зажатым приседом. Тело в приседе, скорость
//! равномерно гаснет, направление можно лишь слегка довернуть. Подкат кончается, когда скорость
//! упала ниже порога (в том числе об препятствие), по времени, при отпускании приседа или в полёте
//! дольше времени койота. Прыжок из подката сохраняет скорость. Встать после подката можно, только
//! если есть место (`can_stand`), иначе тело остаётся в приседе.

use glam::{Quat, Vec3};

use crate::config::{NoiseTuning, PlayerTuning, SlideTuning};
use crate::noise::landing_radius;

/// Намерение игрока за кадр, уже переведённое в мировые координаты.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LocomotionInput {
    /// Желаемое направление по горизонтали, длина ≤ 1 (стик геймпада может дать меньше 1).
    pub wish_dir: Vec3,
    pub run: bool,
    /// Присед зажат (нажатие для подката модель определяет сама по смене состояния).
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
    Slide,
}

impl Gait {
    /// Числовой код для Godot. Порядок стабилен.
    pub const fn code(self) -> i64 {
        match self {
            Self::Idle => 0,
            Self::Walk => 1,
            Self::Run => 2,
            Self::Sneak => 3,
            Self::Slide => 4,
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
    /// Идёт подкат.
    pub sliding: bool,
    /// На этом кадре сделан шаг (нога коснулась земли), даже бесшумный.
    pub stepped: bool,
    /// Радиус шума шага, если на этом кадре случился шаг и он слышен.
    pub footstep_radius: Option<f32>,
    /// Радиус шума подката, если на этом кадре подкат шумит.
    pub slide_noise_radius: Option<f32>,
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

/// Идущий подкат.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slide {
    /// Сколько секунд длится подкат.
    elapsed: f32,
    /// Путь с последнего шума подката, м.
    noise_progress: f32,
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
    slide: Option<Slide>,
    /// Сколько ещё секунд новый подкат недоступен.
    slide_cooldown_left: f32,
    /// Присед был зажат на прошлом кадре (нажатие — смена «не зажат → зажат»).
    crouch_held: bool,
    /// Присед зажат с подката, из которого прыгнули: не действует до отпускания.
    crouch_latched: bool,
    /// Скорость прыжка из подката: в воздухе управление её не гасит, м/с (0 — обычный прыжок).
    air_carry_speed: f32,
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
            slide: None,
            slide_cooldown_left: 0.0,
            crouch_held: false,
            crouch_latched: false,
            air_carry_speed: 0.0,
        }
    }

    pub fn crouching(&self) -> bool {
        self.crouching
    }

    pub fn sliding(&self) -> bool {
        self.slide.is_some()
    }

    /// Сбрасывает накопленное состояние после телепорта, виса и других внешних перемещений.
    /// Время койота после внешнего перемещения не действует: прыгнуть из воздуха после рывка нельзя.
    /// Подкат обрывается (перезарядка подката продолжает идти).
    pub fn reset_motion(&mut self, on_floor: bool) {
        self.stride_progress = 0.0;
        self.stride_length = 0.0;
        self.was_on_floor = on_floor;
        self.air_vertical_speed = 0.0;
        self.time_since_floor = if on_floor { 0.0 } else { f32::INFINITY };
        self.coyote_spent = !on_floor;
        self.jump_buffer_left = 0.0;
        self.slide = None;
        self.air_carry_speed = 0.0;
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

        let crouch_pressed = input.crouch && !self.crouch_held;
        self.crouch_held = input.crouch;
        if !input.crouch {
            self.crouch_latched = false;
        }
        let wants_crouch = input.crouch && !self.crouch_latched;
        self.slide_cooldown_left = (self.slide_cooldown_left - dt).max(0.0);

        let (landed, impact) = self.detect_landing(body);
        self.update_floor_time(body.on_floor, dt);
        if body.on_floor {
            self.air_carry_speed = 0.0;
        }

        let mut horizontal = Vec3::new(body.velocity.x, 0.0, body.velocity.z);
        if landed && impact >= l.landing_brake_min_impact {
            // Жёсткое приземление гасит разгон: падение с крыши не продолжается бегом.
            horizontal *= 1.0 - l.landing_brake;
        }
        let slide_started = self.update_slide(
            player,
            SlideTrigger {
                wants_crouch,
                pressed: crouch_pressed,
                landed,
                on_floor: body.on_floor,
            },
            &mut horizontal,
            dt,
        );
        self.update_stance(wants_crouch || self.slide.is_some(), body.can_stand);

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

        let was_sliding = self.slide.is_some();
        let jumped = self.try_jump(player, input, wants_crouch, body, dt);
        if jumped && was_sliding {
            // Прыжок из подката: встаёт, сохраняет скорость; зажатый присед ждёт отпускания.
            self.end_slide(&player.slide);
            self.crouch_latched = input.crouch;
            self.air_carry_speed = horizontal.length();
        }
        let mut vertical = if jumped {
            l.jump_velocity
        } else if body.on_floor {
            body.velocity.y
        } else {
            body.velocity.y + body.gravity.y * dt
        };
        vertical = vertical.max(-l.max_fall_speed);

        if self.slide.is_some() {
            // В воздухе (кочка, время койота) скорость подката сохраняется.
            if body.on_floor && !slide_started {
                horizontal = slide_velocity(&player.slide, horizontal, wish_dir, dt);
            }
        } else if body.on_floor {
            // В кадре приземления скорость ещё «воздушная», а в кадре прыжка трения нет.
            if !landed && !jumped {
                horizontal = apply_friction(horizontal, l.stop_speed, l.ground_friction, dt);
            }
            horizontal = accelerate(horizontal, wish_dir, wish_speed, l.ground_accel_rate, dt);
        } else {
            // После прыжка из подката управление в воздухе не гасит его скорость.
            let air_speed = wish_speed.max(self.air_carry_speed * wish.length());
            horizontal = move_toward(horizontal, wish_dir * air_speed, l.air_acceleration * dt);
        }

        let speed = horizontal.length();
        let gait = self.classify_gait(player, noise, speed, wants_run, body.on_floor);
        let (stepped, footstep_radius) = self.advance_stride(player, noise, gait, speed, dt);
        let slide_noise_radius = self.advance_slide_noise(noise, slide_started, speed, dt);

        LocomotionStep {
            velocity: Vec3::new(horizontal.x, vertical, horizontal.z),
            crouching: self.crouching,
            gait,
            jumped,
            sliding: self.slide.is_some(),
            stepped,
            footstep_radius,
            slide_noise_radius,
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

    /// Время в воздухе для койота (и для подката, который переживает короткий отрыв от пола).
    fn update_floor_time(&mut self, on_floor: bool, dt: f32) {
        if on_floor {
            self.time_since_floor = 0.0;
            self.coyote_spent = false;
        } else {
            self.time_since_floor += dt;
        }
    }

    /// Начинает, продолжает или заканчивает подкат. `horizontal` — горизонтальная скорость тела;
    /// в начале подката к ней прибавляется рывок. Возвращает, начался ли подкат на этом кадре.
    fn update_slide(
        &mut self,
        player: &PlayerTuning,
        trigger: SlideTrigger,
        horizontal: &mut Vec3,
        dt: f32,
    ) -> bool {
        let s = &player.slide;
        let speed = horizontal.length();
        if let Some(slide) = self.slide.as_mut() {
            slide.elapsed += dt;
            let airborne = self.time_since_floor > player.locomotion.coyote_time;
            let ends = !trigger.wants_crouch
                || speed < s.exit_speed
                || slide.elapsed >= s.max_duration
                || airborne;
            if ends {
                self.end_slide(s);
            }
            return false;
        }
        let starts = trigger.on_floor
            && trigger.wants_crouch
            && (trigger.pressed || trigger.landed)
            && speed >= s.min_entry_speed
            && self.slide_cooldown_left <= 0.0;
        if !starts {
            return false;
        }
        if !trigger.landed {
            // Рывок только с земли: цепочка «прыжок — приземление в подкат» не разгоняет бесконечно.
            let boosted = speed.max((speed + s.boost).min(s.max_entry_speed));
            *horizontal *= boosted / speed;
        }
        self.slide = Some(Slide {
            elapsed: 0.0,
            noise_progress: 0.0,
        });
        true
    }

    fn end_slide(&mut self, s: &SlideTuning) {
        self.slide = None;
        self.slide_cooldown_left = s.cooldown;
    }

    /// Шум подката: в момент начала и дальше через каждые `interval` метров.
    fn advance_slide_noise(
        &mut self,
        noise: &NoiseTuning,
        started: bool,
        speed: f32,
        dt: f32,
    ) -> Option<f32> {
        let n = &noise.slide;
        let slide = self.slide.as_mut()?;
        let pulse = if started {
            true
        } else {
            slide.noise_progress += speed * dt;
            if slide.noise_progress >= n.interval {
                slide.noise_progress = (slide.noise_progress - n.interval).min(n.interval);
                true
            } else {
                false
            }
        };
        (pulse && n.radius > 0.0).then_some(n.radius)
    }

    /// Время койота и буфер прыжка. Возвращает, прыгнул ли игрок на этом кадре.
    fn try_jump(
        &mut self,
        player: &PlayerTuning,
        input: LocomotionInput,
        wants_crouch: bool,
        body: BodyContext,
        dt: f32,
    ) -> bool {
        let l = &player.locomotion;
        if input.jump {
            self.jump_buffer_left = l.jump_buffer_time;
        } else {
            self.jump_buffer_left = (self.jump_buffer_left - dt).max(0.0);
        }

        let grounded =
            body.on_floor || (!self.coyote_spent && self.time_since_floor <= l.coyote_time);
        // Прыжок с зажатым приседом не делается: иначе капсула мигнёт «встал — присел» за кадр.
        // Исключение — прыжок из подката: после него зажатый присед не действует до отпускания.
        let can_rise =
            (!wants_crouch || self.slide.is_some()) && (!self.crouching || body.can_stand);
        let fires = self.jump_buffer_left > 0.0 && grounded && can_rise;
        if fires {
            self.crouching = false;
            self.jump_buffer_left = 0.0;
            self.coyote_spent = true;
        }
        fires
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
        if self.slide.is_some() {
            Gait::Slide
        } else if !on_floor || speed < moving_threshold {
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
            Gait::Slide => {
                self.advance_slide_phase(speed, dt);
                return (false, None);
            }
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

    /// В подкате шагов нет (его шум считает `advance_slide_noise`), но фаза идёт дальше с прежней
    /// длиной шага: покачивание камеры гаснет плавно, а не замирает на полпути.
    fn advance_slide_phase(&mut self, speed: f32, dt: f32) {
        if self.stride_length <= 0.0 {
            return;
        }
        self.stride_progress += speed * dt;
        if self.stride_progress >= self.stride_length {
            self.stride_progress =
                (self.stride_progress - self.stride_length).min(self.stride_length);
            self.stride_parity = !self.stride_parity;
        }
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
    if gait == Gait::Slide {
        return e.sliding;
    }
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

/// Что решает начало и конец подката на этом кадре.
#[derive(Debug, Clone, Copy)]
struct SlideTrigger {
    /// Присед зажат и действует (не «защёлкнут» прыжком из подката).
    wants_crouch: bool,
    /// Присед нажат на этом кадре.
    pressed: bool,
    landed: bool,
    on_floor: bool,
}

/// Подкат по полу: скорость гаснет равномерно, направление доворачивается не быстрее
/// `steer_rate_deg`.
fn slide_velocity(s: &SlideTuning, h: Vec3, wish_dir: Vec3, dt: f32) -> Vec3 {
    let speed = (h.length() - s.deceleration * dt).max(0.0);
    let dir = steer(
        h.normalize_or_zero(),
        wish_dir,
        s.steer_rate_deg.to_radians() * dt,
    );
    dir * speed
}

/// Поворачивает горизонтальное направление `dir` к `wish` не больше чем на `max_angle` радиан.
fn steer(dir: Vec3, wish: Vec3, max_angle: f32) -> Vec3 {
    if dir == Vec3::ZERO || wish == Vec3::ZERO {
        return dir;
    }
    let angle = dir.angle_between(wish);
    if angle <= max_angle {
        return wish;
    }
    let sign = dir.cross(wish).y.signum();
    Quat::from_rotation_y(sign * max_angle) * dir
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

    // --- Подкат ----------------------------------------------------------------------------------

    fn run_crouch() -> LocomotionInput {
        forward(true, true)
    }

    fn horizontal(v: Vec3) -> f32 {
        Vec3::new(v.x, 0.0, v.z).length()
    }

    /// Разгоняет модель бегом до установившейся скорости; возвращает скорость.
    fn run_up(m: &mut LocomotionModel) -> Vec3 {
        simulate(m, forward(true, false), 1.0).0
    }

    /// Шаг по ровному полу.
    fn step_on_floor(
        m: &mut LocomotionModel,
        input: LocomotionInput,
        velocity: Vec3,
    ) -> LocomotionStep {
        let t = tuning();
        m.step(&t.player, &t.noise, input, grounded(velocity), DT)
    }

    /// Ведёт подкат по ровному полу, пока он не кончится (или `max_frames`). Возвращает кадры.
    fn slide_until_end(
        m: &mut LocomotionModel,
        mut velocity: Vec3,
        max_frames: usize,
    ) -> Vec<LocomotionStep> {
        let mut frames = Vec::new();
        for _ in 0..max_frames {
            let s = step_on_floor(m, run_crouch(), velocity);
            velocity = s.velocity;
            frames.push(s);
            if !s.sliding {
                break;
            }
        }
        frames
    }

    #[test]
    fn slide_starts_when_crouch_pressed_at_run_speed() {
        let t = tuning();
        let sl = &t.player.slide;
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        assert!(s.sliding && m.sliding(), "присед на бегу — подкат");
        assert_eq!(s.gait, Gait::Slide);
        assert!(s.crouching, "в подкате тело в приседе");
        let expected = (t.player.locomotion.run_speed + sl.boost).min(sl.max_entry_speed);
        assert!(
            (horizontal(s.velocity) - expected).abs() < 1e-3,
            "скорость в начале подката {} вместо {expected}",
            horizontal(s.velocity)
        );
    }

    #[test]
    fn slide_needs_run_speed() {
        let mut m = LocomotionModel::new();
        let (v, _) = simulate(&mut m, forward(false, false), 1.0);
        let s = step_on_floor(&mut m, forward(false, true), v);
        assert!(!s.sliding, "присед на ходьбе — обычный присед");
        assert_eq!(s.gait, Gait::Sneak);
    }

    #[test]
    fn slide_needs_a_fresh_crouch_press() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        // Присед зажат заранее: игрок крадётся, а скорость бега ему сообщили извне (рывок и т. п.).
        step_on_floor(&mut m, forward(false, true), Vec3::ZERO);
        let fast = Vec3::NEG_Z * t.player.locomotion.run_speed;
        let s = step_on_floor(&mut m, run_crouch(), fast);
        assert!(!s.sliding, "удержание приседа не начинает подкат");
    }

    #[test]
    fn slide_cannot_start_in_the_air() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = m.step(&t.player, &t.noise, run_crouch(), airborne(v), DT);
        assert!(!s.sliding, "в воздухе подкат не начинается");
    }

    #[test]
    fn landing_with_crouch_held_slides_without_boost() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let carried = Vec3::NEG_Z * 7.0;
        m.reset_motion(false);
        // Присед зажат в воздухе, мягкое приземление на скорости выше порога.
        m.step(
            &t.player,
            &t.noise,
            run_crouch(),
            airborne(carried - Vec3::Y),
            DT,
        );
        let s = m.step(&t.player, &t.noise, run_crouch(), grounded(carried), DT);
        assert!(
            s.sliding,
            "приземление с зажатым приседом на скорости — подкат"
        );
        assert!(
            (horizontal(s.velocity) - 7.0).abs() < 1e-3,
            "без прибавки: {}",
            horizontal(s.velocity)
        );
    }

    #[test]
    fn slide_decays_evenly_and_ends_at_exit_speed() {
        let t = tuning();
        let sl = &t.player.slide;
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let frames = slide_until_end(&mut m, v, 200);
        let last = *frames.last().unwrap();
        assert!(!last.sliding, "подкат кончился");
        let sliding: Vec<f32> = frames
            .iter()
            .filter(|s| s.sliding)
            .map(|s| horizontal(s.velocity))
            .collect();
        for w in sliding.windows(2) {
            let drop = w[0] - w[1];
            assert!(
                (drop - sl.deceleration * DT).abs() < 1e-3,
                "торможение за кадр {drop}"
            );
        }
        assert!(*sliding.last().unwrap() >= sl.exit_speed - sl.deceleration * DT);
        let duration = sliding.len() as f32 * DT;
        // Кадр начала — без торможения.
        let expected = (sliding[0] - sl.exit_speed) / sl.deceleration + DT;
        assert!(
            (duration - expected).abs() <= 2.0 * DT,
            "подкат {duration} с, ожидалось {expected} с"
        );
        assert!(
            last.crouching && last.gait == Gait::Sneak,
            "с зажатым приседом после подката — присед"
        );
    }

    #[test]
    fn slide_covers_more_ground_than_sneaking() {
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let frames = slide_until_end(&mut m, v, 200);
        let slide_distance: f32 = frames.iter().map(|s| horizontal(s.velocity) * DT).sum();
        let mut sneak = LocomotionModel::new();
        let mut velocity = Vec3::ZERO;
        let mut sneak_distance = 0.0;
        for _ in 0..frames.len() {
            velocity = step_on_floor(&mut sneak, forward(false, true), velocity).velocity;
            sneak_distance += horizontal(velocity) * DT;
        }
        assert!(
            slide_distance > 1.5 * sneak_distance,
            "подкат {slide_distance} м против приседа {sneak_distance} м"
        );
    }

    #[test]
    fn slide_is_capped_by_max_duration() {
        let t = tuning();
        let sl = &t.player.slide;
        let mut m = LocomotionModel::new();
        run_up(&mut m);
        // Скорость не падает (например, по склону): подкат всё равно кончается по времени.
        let fast = Vec3::NEG_Z * sl.max_entry_speed;
        let mut frames = 0;
        while step_on_floor(&mut m, run_crouch(), fast).sliding {
            frames += 1;
            assert!(frames < 600, "подкат не кончается");
        }
        let duration = frames as f32 * DT;
        assert!(
            (duration - sl.max_duration).abs() <= 2.0 * DT,
            "подкат {duration} с"
        );
    }

    #[test]
    fn releasing_crouch_ends_slide_and_stands_up() {
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        assert!(s.sliding);
        let s = step_on_floor(&mut m, forward(true, false), s.velocity);
        assert!(!s.sliding && !s.crouching, "отпустил присед — встал");
    }

    #[test]
    fn slide_under_low_ceiling_stays_crouched() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        assert!(s.sliding);
        let low = |velocity| BodyContext {
            can_stand: false,
            ..grounded(velocity)
        };
        // Отпустил присед под низким потолком: подкат кончается, а тело остаётся в приседе.
        let s = m.step(
            &t.player,
            &t.noise,
            forward(true, false),
            low(s.velocity),
            DT,
        );
        assert!(!s.sliding && s.crouching, "под потолком не встаёт");
        // И после естественного конца подката под потолком — тоже присед.
        let mut m = LocomotionModel::new();
        let mut velocity = run_up(&mut m);
        let mut last = step_on_floor(&mut m, run_crouch(), velocity);
        velocity = last.velocity;
        while last.sliding {
            last = m.step(&t.player, &t.noise, run_crouch(), low(velocity), DT);
            velocity = last.velocity;
        }
        let s = m.step(
            &t.player,
            &t.noise,
            forward(false, false),
            low(velocity),
            DT,
        );
        assert!(s.crouching, "после подката под потолком тело в приседе");
    }

    #[test]
    fn slide_ends_when_blocked_by_obstacle() {
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        assert!(step_on_floor(&mut m, run_crouch(), v).sliding);
        // Движок упёр тело в стену: скорость после move_and_slide почти нулевая.
        let s = step_on_floor(&mut m, run_crouch(), Vec3::NEG_Z * 0.2);
        assert!(!s.sliding, "упёрся в препятствие — подкат кончился");
    }

    #[test]
    fn slide_jump_keeps_momentum() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        let slide_speed = horizontal(s.velocity);
        let jump_input = LocomotionInput {
            jump: true,
            ..run_crouch()
        };
        let s = step_on_floor(&mut m, jump_input, s.velocity);
        assert!(s.jumped, "из подката можно прыгнуть, не отпуская присед");
        assert!(!s.sliding && !s.crouching, "прыжок поднимает из подката");
        assert!(
            (horizontal(s.velocity) - slide_speed).abs() < 1e-3,
            "прыжок сохраняет скорость подката: {} против {slide_speed}",
            horizontal(s.velocity)
        );
        // Присед всё ещё зажат, но тело не приседает снова, а инерция в воздухе не гаснет.
        let mut velocity = s.velocity;
        for _ in 0..20 {
            let s = m.step(&t.player, &t.noise, run_crouch(), airborne(velocity), DT);
            assert!(
                !s.crouching,
                "зажатый присед после прыжка из подката не действует"
            );
            velocity = s.velocity;
        }
        assert!(
            horizontal(velocity) >= slide_speed - 1e-3,
            "инерция в воздухе: {} из {slide_speed}",
            horizontal(velocity)
        );
    }

    #[test]
    fn slide_jump_needs_headroom() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        let low = BodyContext {
            can_stand: false,
            ..grounded(s.velocity)
        };
        let jump_input = LocomotionInput {
            jump: true,
            ..run_crouch()
        };
        let s = m.step(&t.player, &t.noise, jump_input, low, DT);
        assert!(
            !s.jumped && s.sliding,
            "под низким потолком из подката не прыгнуть"
        );
    }

    #[test]
    fn slide_cooldown_prevents_spam() {
        let t = tuning();
        let sl = &t.player.slide;
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        assert!(s.sliding);
        // Отпустил присед — подкат кончился; сразу снова нажал на скорости бега.
        let s = step_on_floor(&mut m, forward(true, false), s.velocity);
        let s = step_on_floor(&mut m, run_crouch(), s.velocity);
        assert!(!s.sliding, "сразу после подката новый не начинается");
        // Отпустил, пробежал дольше перезарядки и нажал снова.
        let mut velocity = s.velocity;
        for _ in 0..((sl.cooldown / DT).ceil() as usize + 1) {
            velocity = step_on_floor(&mut m, forward(true, false), velocity).velocity;
        }
        let s = step_on_floor(&mut m, run_crouch(), velocity);
        assert!(s.sliding, "после перезарядки подкат снова доступен");
    }

    #[test]
    fn slide_steering_is_limited() {
        let t = tuning();
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        let start_dir = Vec3::new(s.velocity.x, 0.0, s.velocity.z).normalize();
        let sideways = LocomotionInput {
            wish_dir: Vec3::X,
            ..run_crouch()
        };
        let mut velocity = s.velocity;
        let frames = 6;
        for _ in 0..frames {
            velocity = step_on_floor(&mut m, sideways, velocity).velocity;
        }
        let dir = Vec3::new(velocity.x, 0.0, velocity.z).normalize();
        let turned = start_dir.angle_between(dir).to_degrees();
        let limit = t.player.slide.steer_rate_deg * frames as f32 * DT;
        assert!(turned > 0.0, "подкат можно довернуть");
        assert!(
            turned <= limit + 1e-3,
            "довернул на {turned}° (предел {limit}°)"
        );
    }

    #[test]
    fn brief_loss_of_floor_keeps_slide() {
        let t = tuning();
        let l = &t.player.locomotion;
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let s = step_on_floor(&mut m, run_crouch(), v);
        let speed = horizontal(s.velocity);
        // Кочка: тело на кадр оторвалось от пола (в пределах времени койота).
        let s = m.step(&t.player, &t.noise, run_crouch(), airborne(s.velocity), DT);
        assert!(s.sliding, "кадр без пола не обрывает подкат");
        assert!(
            (horizontal(s.velocity) - speed).abs() < 1e-3,
            "в воздухе скорость подката не гаснет"
        );
        // Сорвался с края: дольше времени койота — подкат кончается.
        let mut velocity = s.velocity;
        let mut sliding = true;
        for _ in 0..((l.coyote_time / DT).ceil() as usize + 1) {
            let s = m.step(&t.player, &t.noise, run_crouch(), airborne(velocity), DT);
            velocity = s.velocity;
            sliding = s.sliding;
        }
        assert!(!sliding, "в полёте подкат кончился");
    }

    #[test]
    fn slide_is_noisy_and_has_its_own_exposure() {
        let t = tuning();
        let n = &t.noise.slide;
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        let frames = slide_until_end(&mut m, v, 200);
        let sliding: Vec<&LocomotionStep> = frames.iter().filter(|s| s.sliding).collect();
        assert_eq!(
            sliding[0].slide_noise_radius,
            Some(n.radius),
            "шум в момент начала подката"
        );
        let distance: f32 = sliding.iter().map(|s| horizontal(s.velocity) * DT).sum();
        let pulses = sliding
            .iter()
            .filter(|s| s.slide_noise_radius.is_some())
            .count();
        let expected = 1 + (distance / n.interval).floor() as usize;
        assert!(
            pulses.abs_diff(expected) <= 1,
            "{pulses} шумов за {distance} м, ожидалось {expected}"
        );
        assert!(
            sliding
                .iter()
                .all(|s| s.footstep_radius.is_none() && !s.stepped),
            "в подкате нет шагов"
        );
        assert!(
            sliding
                .iter()
                .all(|s| s.exposure == t.player.exposure.sliding)
        );
        assert_eq!(
            exposure(&t.player, true, Gait::Slide),
            t.player.exposure.sliding
        );
    }

    #[test]
    fn reset_motion_ends_slide() {
        let mut m = LocomotionModel::new();
        let v = run_up(&mut m);
        assert!(step_on_floor(&mut m, run_crouch(), v).sliding);
        m.reset_motion(false);
        assert!(!m.sliding(), "телепорт и забирание обрывают подкат");
    }

    #[test]
    fn gait_codes_are_stable() {
        assert_eq!(Gait::Sneak.code(), 3);
        assert_eq!(Gait::Slide.code(), 4);
    }
}
