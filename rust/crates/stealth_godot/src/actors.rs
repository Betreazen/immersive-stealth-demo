//! Фасады логики персонажей: передвижение игрока, мозг охранника, правила тихого убийства.

use godot::prelude::*;
use stealth_core::awareness::AwarenessState;
use stealth_core::glam::Vec3;
use stealth_core::guard_brain::{
    BrainInput, GuardBrain as CoreBrain, GuardIntent, GuardMode, PatrolPoint,
};
use stealth_core::locomotion::{
    self, BodyContext, FallDamage, Gait, LocomotionInput, LocomotionModel, LocomotionStep,
};
use stealth_core::takedown;
use stealth_core::view_feel::{
    LeanSpring, ViewEvent, ViewFeel as CoreViewFeel, ViewFeelInput, ViewPose,
};

use crate::config::{GameConfig, log_err};
use crate::convert::{to_vec3, to_vector3};
use crate::perception_nodes::StealthSensor;

// ---------------------------------------------------------------------------------------------
// Передвижение игрока
// ---------------------------------------------------------------------------------------------

/// Модель передвижения игрока. Считает скорость, стойку, подкат, шаги и заметность; тело двигает
/// GDScript.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct PlayerMotor {
    config: Gd<GameConfig>,
    model: LocomotionModel,
    last: Option<LocomotionStep>,
}

#[godot_api]
impl PlayerMotor {
    #[constant]
    const GAIT_IDLE: i64 = Gait::Idle.code();
    #[constant]
    const GAIT_WALK: i64 = Gait::Walk.code();
    #[constant]
    const GAIT_RUN: i64 = Gait::Run.code();
    #[constant]
    const GAIT_SNEAK: i64 = Gait::Sneak.code();
    #[constant]
    const GAIT_SLIDE: i64 = Gait::Slide.code();
    #[constant]
    const GAIT_SLOW_WALK: i64 = Gait::SlowWalk.code();
    #[constant]
    const FALL_NONE: i64 = FallDamage::NONE_CODE;
    #[constant]
    const FALL_HURT: i64 = FallDamage::HURT_CODE;
    #[constant]
    const FALL_LETHAL: i64 = FallDamage::LETHAL_CODE;

    #[func]
    fn create(config: Gd<GameConfig>) -> Gd<Self> {
        Gd::from_object(Self {
            config,
            model: LocomotionModel::new(),
            last: None,
        })
    }

    /// Шаг передвижения. Возвращает новую скорость для `move_and_slide()`. `facing` — взгляд по
    /// горизонтали (штраф за бег вбок и назад), `slow` — медленный шаг, `feet_height` — высота
    /// ступней (высота падения), `floor_normal` — нормаль пола (подкат по склону).
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        wish_dir: Vector3,
        facing: Vector3,
        run: bool,
        slow: bool,
        crouch: bool,
        jump: bool,
        velocity: Vector3,
        on_floor: bool,
        can_stand: bool,
        feet_height: f32,
        floor_normal: Vector3,
        delta: f64,
    ) -> Vector3 {
        let tuning = self.config.bind().tuning();
        let input = LocomotionInput {
            wish_dir: to_vec3(wish_dir),
            facing: to_vec3(facing),
            run,
            slow,
            crouch,
            jump,
        };
        let body = BodyContext {
            velocity: to_vec3(velocity),
            on_floor,
            can_stand,
            feet_height,
            floor_normal: to_vec3(floor_normal),
        };
        let step = self
            .model
            .step(&tuning.player, &tuning.noise, input, body, delta as f32);
        self.last = Some(step);
        to_vector3(step.velocity)
    }

    /// Сбросить шаги и приземление после внешнего перемещения (телепорт, вис, забирание).
    #[func]
    fn reset_motion(&mut self, on_floor: bool) {
        self.model.reset_motion(on_floor);
        self.last = None;
    }

    #[func]
    fn is_crouching(&self) -> bool {
        self.model.crouching()
    }

    /// Тело оказалось в приседе извне (низкий проём, телепорт в низкую точку). Встаёт само, когда
    /// присед отпущен и есть место.
    #[func]
    fn enter_crouch(&mut self) {
        self.model.enter_crouch();
    }

    /// Урон от падения на последнем кадре: `FALL_NONE`, `FALL_HURT` или `FALL_LETHAL`.
    #[func]
    fn fall_damage(&self) -> i64 {
        self.last
            .and_then(|s| s.fall_damage)
            .map_or(FallDamage::NONE_CODE, FallDamage::code)
    }

    /// Тяжесть несмертельного падения в (0, 1) на последнем кадре; иначе 0.
    #[func]
    fn fall_severity(&self) -> f32 {
        match self.last.and_then(|s| s.fall_damage) {
            Some(FallDamage::Hurt { severity }) => severity,
            _ => 0.0,
        }
    }

    /// Идёт подкат (тело в приседе, скорость гаснет).
    #[func]
    fn is_sliding(&self) -> bool {
        self.model.sliding()
    }

    #[func]
    fn jumped(&self) -> bool {
        self.last.is_some_and(|s| s.jumped)
    }

    /// 0 — стоит, 1 — ход, 2 — рывок, 3 — крадётся, 4 — подкат, 5 — медленный шаг (`GAIT_*`).
    #[func]
    fn gait(&self) -> i64 {
        self.last.map_or(Gait::Idle, |s| s.gait).code()
    }

    /// Фаза шага в [0, 1): 0 — момент шага. Для показа.
    #[func]
    fn stride_phase(&self) -> f32 {
        self.last.map_or(0.0, |s| s.stride_phase)
    }

    /// Какая нога сделала последний шаг.
    #[func]
    fn stride_parity(&self) -> bool {
        self.last.is_some_and(|s| s.stride_parity)
    }

    /// Скорость удара о землю на последнем кадре, 0 — не приземлялся.
    #[func]
    fn landing_impact(&self) -> f32 {
        self.last.and_then(|s| s.landing_impact).unwrap_or(0.0)
    }

    /// Желаемая горизонтальная скорость по вводу на последнем кадре, м/с.
    #[func]
    fn wish_speed(&self) -> f32 {
        self.last.map_or(0.0, |s| s.wish_speed)
    }

    /// Радиус шума шага на последнем кадре, 0 — шага не было или он бесшумный.
    #[func]
    fn footstep_radius(&self) -> f32 {
        self.last.and_then(|s| s.footstep_radius).unwrap_or(0.0)
    }

    /// Радиус шума подката на последнем кадре, 0 — подкат не шумел.
    #[func]
    fn slide_noise_radius(&self) -> f32 {
        self.last.and_then(|s| s.slide_noise_radius).unwrap_or(0.0)
    }

    /// Радиус шума приземления на последнем кадре, 0 — не было.
    #[func]
    fn landing_radius(&self) -> f32 {
        self.last.and_then(|s| s.landing_radius).unwrap_or(0.0)
    }

    /// Заметность после последнего шага; до первого шага — заметность стоящего в текущей стойке.
    #[func]
    fn exposure(&self) -> f32 {
        match self.last {
            Some(step) => step.exposure,
            None => {
                let tuning = self.config.bind().tuning();
                locomotion::exposure(&tuning.player, self.model.crouching(), Gait::Idle)
            }
        }
    }
}

impl PlayerMotor {
    fn last_step(&self) -> Option<LocomotionStep> {
        self.last
    }
}

// ---------------------------------------------------------------------------------------------
// Ощущения камеры
// ---------------------------------------------------------------------------------------------

/// Слой ощущений камеры: покачивание, проседание, поле зрения, крен, высота глаз. Вызывается раз в
/// физический кадр; камера интерполирует две последние позы.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct ViewFeel {
    config: Gd<GameConfig>,
    feel: CoreViewFeel,
    pose: ViewPose,
    lean: LeanSpring,
}

#[godot_api]
impl ViewFeel {
    #[constant]
    const EVENT_NONE: i64 = ViewEvent::NONE_CODE;
    #[constant]
    const EVENT_HANG_CATCH: i64 = ViewEvent::HANG_CATCH_CODE;
    /// Подъём на уступ; `event_value` — прогресс 0..1.
    #[constant]
    const EVENT_MANTLE: i64 = ViewEvent::MANTLE_CODE;
    #[constant]
    const EVENT_BLINK_ARRIVE: i64 = ViewEvent::BLINK_ARRIVE_CODE;

    #[func]
    fn create(config: Gd<GameConfig>) -> Gd<Self> {
        Gd::from_object(Self {
            config,
            feel: CoreViewFeel::new(),
            pose: ViewPose::default(),
            lean: LeanSpring::new(),
        })
    }

    /// Шаг ощущений. `motor_stepped` — двигала ли модель передвижения тело на этом кадре (на земле);
    /// иначе походка считается «стоит» и шаги, приземление и прыжок не учитываются.
    /// `local_velocity` — скорость тела в его осях (x — вправо), `vertical_snap` — скачок по высоте
    /// от ступени или прилипания к полу, м.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        motor: Gd<PlayerMotor>,
        motor_stepped: bool,
        on_floor: bool,
        local_velocity: Vector3,
        vertical_snap: f32,
        event_code: i64,
        event_value: f32,
        delta: f64,
    ) {
        let tuning = self.config.bind().tuning();
        let motor = motor.bind();
        let last = motor.last_step().filter(|_| motor_stepped);
        let velocity = to_vec3(local_velocity);
        let input = ViewFeelInput {
            gait: last.map_or(Gait::Idle, |s| s.gait),
            on_floor,
            crouching: motor.is_crouching(),
            horizontal_speed: Vec3::new(velocity.x, 0.0, velocity.z).length(),
            local_velocity: velocity,
            stride_phase: last.map_or(0.0, |s| s.stride_phase),
            stride_parity: last.is_some_and(|s| s.stride_parity),
            landing_impact: last.and_then(|s| s.landing_impact),
            jumped: last.is_some_and(|s| s.jumped),
            vertical_snap,
            event: ViewEvent::from_code(event_code, event_value),
        };
        self.pose = self.feel.step(
            &tuning.player,
            &tuning.abilities.mantle,
            &input,
            delta as f32,
        );
    }

    /// Смещение камеры от глаз в осях тела (x — вправо, y — вверх), м.
    #[func]
    fn offset(&self) -> Vector3 {
        to_vector3(self.pose.offset)
    }

    /// Тангаж, радианы (отрицательный — взгляд ниже).
    #[func]
    fn pitch(&self) -> f32 {
        self.pose.pitch
    }

    /// Крен, радианы.
    #[func]
    fn roll(&self) -> f32 {
        self.pose.roll
    }

    /// Прибавка к полю зрения, градусы.
    #[func]
    fn fov_add(&self) -> f32 {
        self.pose.fov_add
    }

    /// Высота глаз над ступнями без покачивания, м (до первого шага — стоя).
    #[func]
    fn eye_height(&self) -> f32 {
        if self.pose.eye_height > 0.0 {
            self.pose.eye_height
        } else {
            self.config.bind().tuning().player.body.stand_eye_height
        }
    }

    /// Шаг пружины выглядывания к цели `target` (−1 — влево, +1 — вправо). Возвращает долю наклона.
    #[func]
    fn step_lean(&mut self, target: f32, delta: f64) -> f32 {
        let tuning = self.config.bind().tuning();
        self.lean.step(&tuning.player.camera, target, delta as f32)
    }

    /// Сразу выпрямиться (вис, подъём, тихое убийство).
    #[func]
    fn reset_lean(&mut self) {
        self.lean.reset();
    }
}

// ---------------------------------------------------------------------------------------------
// Мозг охранника
// ---------------------------------------------------------------------------------------------

/// Поведение охранника. GDScript вызывает `think()` каждый физический кадр и исполняет намерение.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted, rename = GuardBrain)]
pub struct GuardBrainFacade {
    config: Gd<GameConfig>,
    archetype: String,
    brain: CoreBrain,
    intent: Option<GuardIntent>,
    /// Ошибка настроек уже выведена: в покадровом цикле пишем её один раз.
    reported_error: bool,
}

#[godot_api]
impl GuardBrainFacade {
    #[constant]
    const MODE_PATROL: i64 = GuardMode::Patrol.code();
    #[constant]
    const MODE_RETURN: i64 = GuardMode::Return.code();
    #[constant]
    const MODE_INVESTIGATE: i64 = GuardMode::Investigate.code();
    #[constant]
    const MODE_SEARCH: i64 = GuardMode::Search.code();
    #[constant]
    const MODE_CHASE: i64 = GuardMode::Chase.code();

    /// Создаёт мозг. Маршрут — точки и паузы в них (массивы одной длины). null при ошибке.
    #[func]
    fn create(
        config: Gd<GameConfig>,
        archetype: StringName,
        route_points: PackedVector3Array,
        route_waits: PackedFloat32Array,
        home: Vector3,
        seed: i64,
    ) -> Option<Gd<Self>> {
        if route_points.len() != route_waits.len() {
            godot_error!(
                "Маршрут охранника: {} точек, но {} пауз",
                route_points.len(),
                route_waits.len()
            );
            return None;
        }
        if let Some(bad) = route_waits
            .as_slice()
            .iter()
            .find(|w| !(w.is_finite() && **w >= 0.0))
        {
            godot_error!("Маршрут охранника: недопустимая пауза {bad}");
            return None;
        }
        let archetype = archetype.to_string();
        log_err(config.bind().tuning().archetype(&archetype).map(|_| ()))?;
        let route = route_points
            .as_slice()
            .iter()
            .zip(route_waits.as_slice())
            .map(|(p, w)| PatrolPoint {
                position: to_vec3(*p),
                wait: *w,
            })
            .collect();
        let brain = CoreBrain::new(route, to_vec3(home), seed as u64);
        Some(Gd::from_object(Self {
            config,
            archetype,
            brain,
            intent: None,
            reported_error: false,
        }))
    }

    /// Решает, что делать на этом кадре, по состоянию датчика.
    #[func]
    fn think(
        &mut self,
        sensor: Gd<StealthSensor>,
        position: Vector3,
        reached_target: bool,
        delta: f64,
    ) {
        let tuning = self.config.bind().tuning();
        let behaviour = match tuning
            .archetype(&self.archetype)
            .and_then(|a| tuning.behaviour_profile(&a.behaviour))
        {
            Ok(b) => b,
            Err(e) => {
                // Без профиля охранник стоит, а не доигрывает устаревшее намерение.
                self.intent = None;
                if !std::mem::replace(&mut self.reported_error, true) {
                    godot_error!("Мозг охранника: {e}");
                }
                return;
            }
        };
        self.reported_error = false;
        let input = BrainInput {
            awareness: sensor.bind().snapshot(),
            position: to_vec3(position),
            reached_target,
            dt: delta as f32,
        };
        self.intent = Some(self.brain.think(behaviour, &input));
    }

    /// 0 — патруль, 1 — возврат, 2 — проверка, 3 — поиск, 4 — погоня.
    #[func]
    fn mode(&self) -> i64 {
        self.intent.map_or(GuardMode::Patrol, |i| i.mode).code()
    }

    #[func]
    fn has_move_target(&self) -> bool {
        self.intent.is_some_and(|i| i.move_target.is_some())
    }

    #[func]
    fn move_target(&self) -> Vector3 {
        self.intent
            .and_then(|i| i.move_target)
            .map_or(Vector3::ZERO, to_vector3)
    }

    /// Скорость поворота, °/с: на звук медленнее, чем в патруле и погоне.
    #[func]
    fn turn_speed(&self) -> f32 {
        self.intent.map_or(0.0, |i| i.turn_speed)
    }

    #[func]
    fn speed(&self) -> f32 {
        self.intent.map_or(0.0, |i| i.speed)
    }

    #[func]
    fn has_look_target(&self) -> bool {
        self.intent.is_some_and(|i| i.look_at.is_some())
    }

    #[func]
    fn look_target(&self) -> Vector3 {
        self.intent
            .and_then(|i| i.look_at)
            .map_or(Vector3::ZERO, to_vector3)
    }

    #[func]
    fn wants_shout(&self) -> bool {
        self.intent.is_some_and(|i| i.shout)
    }

    #[func]
    fn caught_intruder(&self) -> bool {
        self.intent.is_some_and(|i| i.catch_intruder)
    }
}

// ---------------------------------------------------------------------------------------------
// Правила
// ---------------------------------------------------------------------------------------------

/// Чистые правила, которые нужны GDScript без состояния.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct StealthRules {}

#[godot_api]
impl StealthRules {
    #[constant]
    const TAKEDOWN_ALLOWED: i64 = 0;
    #[constant]
    const TAKEDOWN_TOO_FAR: i64 = takedown::TakedownBlock::TooFar.code();
    #[constant]
    const TAKEDOWN_NOT_BEHIND: i64 = takedown::TakedownBlock::NotBehind.code();
    #[constant]
    const TAKEDOWN_VICTIM_ALERTED: i64 = takedown::TakedownBlock::VictimAlerted.code();

    /// Проверка тихого убийства. 0 — можно; 1 — далеко; 2 — не со спины; 3 — жертва в тревоге.
    #[func]
    fn takedown_block(
        config: Gd<GameConfig>,
        attacker: Vector3,
        victim: Vector3,
        victim_forward: Vector3,
        victim_state: i64,
    ) -> i64 {
        let Some(state) = AwarenessState::from_code(victim_state) else {
            godot_error!("Неизвестный код состояния осведомлённости: {victim_state}");
            return takedown::TakedownBlock::VictimAlerted.code();
        };
        let tuning = config.bind().tuning();
        match takedown::evaluate(
            &tuning.abilities.takedown,
            to_vec3(attacker),
            to_vec3(victim),
            to_vec3(victim_forward),
            state,
        ) {
            Ok(()) => Self::TAKEDOWN_ALLOWED,
            Err(block) => block.code(),
        }
    }
}
