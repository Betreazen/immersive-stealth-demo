//! Фасады логики персонажей: передвижение игрока, мозг охранника, правила тихого убийства.

use godot::prelude::*;
use stealth_core::awareness::AwarenessState;
use stealth_core::guard_brain::{
    BrainInput, GuardBrain as CoreBrain, GuardIntent, GuardMode, PatrolPoint,
};
use stealth_core::locomotion::{
    self, BodyContext, Gait, LocomotionInput, LocomotionModel, LocomotionStep,
};
use stealth_core::takedown;

use crate::config::{GameConfig, log_err};
use crate::convert::{to_vec3, to_vector3};
use crate::perception_nodes::StealthSensor;

// ---------------------------------------------------------------------------------------------
// Передвижение игрока
// ---------------------------------------------------------------------------------------------

/// Модель передвижения игрока. Считает скорость, стойку, шаги и заметность; тело двигает GDScript.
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
    const GAIT_IDLE: i64 = 0;
    #[constant]
    const GAIT_WALK: i64 = 1;
    #[constant]
    const GAIT_RUN: i64 = 2;
    #[constant]
    const GAIT_SNEAK: i64 = 3;

    #[func]
    fn create(config: Gd<GameConfig>) -> Gd<Self> {
        Gd::from_object(Self {
            config,
            model: LocomotionModel::new(),
            last: None,
        })
    }

    /// Шаг передвижения. Возвращает новую скорость для `move_and_slide()`.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        wish_dir: Vector3,
        run: bool,
        crouch: bool,
        jump: bool,
        velocity: Vector3,
        on_floor: bool,
        can_stand: bool,
        gravity: Vector3,
        delta: f64,
    ) -> Vector3 {
        let tuning = self.config.bind().tuning();
        let input = LocomotionInput {
            wish_dir: to_vec3(wish_dir),
            run,
            crouch,
            jump,
        };
        let body = BodyContext {
            velocity: to_vec3(velocity),
            on_floor,
            can_stand,
            gravity: to_vec3(gravity),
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

    #[func]
    fn jumped(&self) -> bool {
        self.last.is_some_and(|s| s.jumped)
    }

    /// 0 — стоит, 1 — идёт, 2 — бежит, 3 — крадётся.
    #[func]
    fn gait(&self) -> i64 {
        match self.last.map_or(Gait::Idle, |s| s.gait) {
            Gait::Idle => Self::GAIT_IDLE,
            Gait::Walk => Self::GAIT_WALK,
            Gait::Run => Self::GAIT_RUN,
            Gait::Sneak => Self::GAIT_SNEAK,
        }
    }

    /// Радиус шума шага на последнем кадре, 0 — шага не было или он бесшумный.
    #[func]
    fn footstep_radius(&self) -> f32 {
        self.last.and_then(|s| s.footstep_radius).unwrap_or(0.0)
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
        let state = match victim_state {
            0 => AwarenessState::Unaware,
            1 => AwarenessState::Suspicious,
            2 => AwarenessState::Alerted,
            3 => AwarenessState::Searching,
            other => {
                godot_error!("Неизвестный код состояния осведомлённости: {other}");
                return takedown::TakedownBlock::VictimAlerted.code();
            }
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
