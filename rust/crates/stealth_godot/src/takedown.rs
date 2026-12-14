//! `TakedownSolver` — выбор жертвы тихого убийства на физике Godot.
//!
//! Правила, гистерезис, грейс и буфер нажатия — в ядре (`stealth_core::takedown::TakedownAssist`).
//! Здесь только перевод снимков охранников из массивов Godot и доступ к лучам и проверкам капсулой.

use godot::classes::Node3D;
use godot::prelude::*;
use stealth_core::awareness::AwarenessState;
use stealth_core::takedown::{
    self, Attacker, TakedownAssist, TakedownBlock, TakedownHint, TakedownPlan, TakedownRules,
    Victim,
};
use stealth_core::traversal::BodyShape;

use crate::config::GameConfig;
use crate::convert::{to_vec3, to_vector3};
use crate::traversal::GodotSpace;

#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct TakedownSolver {
    config: Gd<GameConfig>,
    /// Что закрывает обзор между игроком и жертвой (стены, заборы).
    #[var]
    geometry_mask: u32,
    /// Что мешает игроку встать в позу убийства (геометрия и другие персонажи).
    #[var]
    body_mask: u32,
    assist: TakedownAssist,
    hint: TakedownHint,
    plan: Option<TakedownPlan>,
}

#[godot_api]
impl TakedownSolver {
    #[constant]
    const HINT_NONE: i64 = TakedownHint::NONE_CODE;
    #[constant]
    const HINT_READY: i64 = TakedownHint::READY_CODE;
    #[constant]
    const HINT_BLOCKED: i64 = TakedownHint::BLOCKED_CODE;
    #[constant]
    const BLOCK_TOO_FAR: i64 = TakedownBlock::TooFar.code();
    #[constant]
    const BLOCK_NOT_BEHIND: i64 = TakedownBlock::NotBehind.code();
    #[constant]
    const BLOCK_VICTIM_ALERTED: i64 = TakedownBlock::VictimAlerted.code();

    #[func]
    fn create(config: Gd<GameConfig>, geometry_mask: u32, body_mask: u32) -> Gd<Self> {
        Gd::from_object(Self {
            config,
            geometry_mask,
            body_mask,
            assist: TakedownAssist::new(),
            hint: TakedownHint::None,
            plan: None,
        })
    }

    /// Шаг выбора жертвы. Массивы `victims_*` одной длины: снимки живых охранников этого кадра.
    /// `victims_id` — устойчивые идентификаторы (id экземпляра), `victims_state` — коды
    /// `StealthSensor.STATE_*`. `pressed` — нажатие на этом кадре, `sliding` — игрок в подкате
    /// (дальность выбора больше). Вызывать в физическом кадре.
    #[func]
    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        world: Gd<Node3D>,
        attacker_feet: Vector3,
        attacker_chest: Vector3,
        look: Vector3,
        victims_id: PackedInt64Array,
        victims_feet: PackedVector3Array,
        victims_chest: PackedVector3Array,
        victims_forward: PackedVector3Array,
        victims_state: PackedInt32Array,
        pressed: bool,
        sliding: bool,
        delta: f64,
        exclude: Array<Rid>,
    ) {
        self.hint = TakedownHint::None;
        self.plan = None;
        let Some(victims) = collect_victims(
            &victims_id,
            &victims_feet,
            &victims_chest,
            &victims_forward,
            &victims_state,
        ) else {
            return;
        };
        let Some(space) = GodotSpace::new(&world, self.geometry_mask, self.body_mask, exclude)
        else {
            return;
        };
        let tuning = self.config.bind().tuning();
        let rules = TakedownRules {
            tuning: &tuning.abilities.takedown,
            body: BodyShape {
                radius: tuning.player.body.radius,
                height: tuning.player.body.stand_height,
            },
            skin: tuning.abilities.ledge.surface_skin,
        };
        let attacker = Attacker {
            feet: to_vec3(attacker_feet),
            chest: to_vec3(attacker_chest),
            look: to_vec3(look),
            sliding,
        };
        let (hint, plan) =
            self.assist
                .step(&space, &rules, &attacker, &victims, pressed, delta as f32);
        self.hint = hint;
        self.plan = plan;
    }

    /// Точка пути подтягивания в позу убийства при прогрессе `progress` (0..1).
    #[func]
    fn approach_point(&self, from: Vector3, pose: Vector3, progress: f32) -> Vector3 {
        let tuning = self.config.bind().tuning();
        to_vector3(takedown::approach_point(
            to_vec3(from),
            to_vec3(pose),
            &tuning.abilities.takedown,
            progress,
        ))
    }

    /// Забыть кандидата и нажатие (способность недоступна в текущем состоянии).
    #[func]
    fn reset(&mut self) {
        self.assist = TakedownAssist::new();
        self.hint = TakedownHint::None;
        self.plan = None;
    }

    /// `HINT_NONE`, `HINT_READY` или `HINT_BLOCKED`.
    #[func]
    fn hint_kind(&self) -> i64 {
        self.hint.kind_code()
    }

    /// Индекс охранника в массивах последнего шага; −1 — подсказки нет.
    #[func]
    fn hint_index(&self) -> i64 {
        self.hint.index()
    }

    /// Причина блокировки (`BLOCK_*`); 0 — не заблокировано.
    #[func]
    fn hint_block(&self) -> i64 {
        self.hint.block_code()
    }

    /// Пора выполнять убийство.
    #[func]
    fn has_plan(&self) -> bool {
        self.plan.is_some()
    }

    #[func]
    fn plan_index(&self) -> i64 {
        self.plan.map_or(-1, |p| p.index as i64)
    }

    /// Куда встанут ступни игрока.
    #[func]
    fn plan_pose(&self) -> Vector3 {
        self.plan.map_or(Vector3::ZERO, |p| to_vector3(p.pose_feet))
    }

    /// Куда повернуться (горизонтальное направление на жертву).
    #[func]
    fn plan_face(&self) -> Vector3 {
        self.plan.map_or(Vector3::ZERO, |p| to_vector3(p.face))
    }
}

/// Снимки охранников из параллельных массивов. `None` и ошибка в лог, если данные не сходятся.
fn collect_victims(
    ids: &PackedInt64Array,
    feet: &PackedVector3Array,
    chest: &PackedVector3Array,
    forward: &PackedVector3Array,
    states: &PackedInt32Array,
) -> Option<Vec<Victim>> {
    let len = ids.len();
    if [feet.len(), chest.len(), forward.len(), states.len()]
        .iter()
        .any(|&l| l != len)
    {
        godot_error!("TakedownSolver.step: массивы охранников разной длины");
        return None;
    }
    let ids = ids.as_slice();
    let (feet, chest, forward) = (feet.as_slice(), chest.as_slice(), forward.as_slice());
    states
        .as_slice()
        .iter()
        .enumerate()
        .map(|(i, &code)| {
            let state = AwarenessState::from_code(i64::from(code));
            if state.is_none() {
                godot_error!("TakedownSolver.step: неизвестный код состояния {code}");
            }
            Some(Victim {
                id: ids[i],
                feet: to_vec3(feet[i]),
                chest: to_vec3(chest[i]),
                forward: to_vec3(forward[i]),
                state: state?,
            })
        })
        .collect()
}
