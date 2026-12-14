//! `GameConfig` — настройки игры для Godot и типизированные «виды» на их разделы.
//!
//! Единственный источник чисел — TOML-файлы в каталоге настроек. GDScript получает их через виды
//! (`CameraTuningView` и т. п.) с типизированными свойствами только для чтения, Rust-классы — напрямую
//! через [`GameConfig::tuning`]. После `reload()` все читатели видят новые значения.

use std::rc::Rc;

use godot::classes::{FileAccess, IRefCounted, RefCounted};
use godot::prelude::*;
use stealth_core::config::{
    BehaviourProfile, BlinkTuning, BodyTuning, CameraTuning, ExposureTuning, FallDamageTuning,
    LedgeTuning, LocomotionTuning, MantleTuning, SlideTuning, StepTuning, TakedownTuning,
    VisionTuning,
};
use stealth_core::{ConfigError, GameTuning};

#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct GameConfig {
    base: Base<RefCounted>,
    tuning: Rc<GameTuning>,
    directory: GString,
}

#[godot_api]
impl IRefCounted for GameConfig {}

#[godot_api]
impl GameConfig {
    /// Настройки перечитаны: виды, закэшированные в GDScript, нужно взять заново.
    #[signal]
    fn reloaded();

    /// Загружает настройки из каталога (`res://…`). При ошибке пишет её в лог и возвращает null.
    #[func]
    fn load_from(directory: GString) -> Option<Gd<GameConfig>> {
        match read_tuning(&directory) {
            Ok(tuning) => Some(Gd::from_init_fn(|base| Self {
                base,
                tuning: Rc::new(tuning),
                directory,
            })),
            Err(e) => {
                godot_error!("Настройки не загружены из {directory}: {e}");
                None
            }
        }
    }

    /// Перечитывает файлы. При ошибке оставляет прежние значения и возвращает false.
    #[func(gd_self)]
    fn reload(mut this: Gd<Self>) -> bool {
        let directory = this.bind().directory.clone();
        match read_tuning(&directory) {
            Ok(tuning) => {
                this.bind_mut().tuning = Rc::new(tuning);
                this.signals().reloaded().emit();
                true
            }
            Err(e) => {
                godot_error!("Настройки не перечитаны, оставлены прежние: {e}");
                false
            }
        }
    }

    #[func]
    fn body(&self) -> Gd<BodyTuningView> {
        BodyTuningView::from_core(&self.tuning.player.body)
    }

    #[func]
    fn camera(&self) -> Gd<CameraTuningView> {
        CameraTuningView::from_core(&self.tuning.player.camera)
    }

    #[func]
    fn locomotion(&self) -> Gd<LocomotionTuningView> {
        LocomotionTuningView::from_core(&self.tuning.player.locomotion)
    }

    #[func]
    fn fall_damage(&self) -> Gd<FallDamageTuningView> {
        FallDamageTuningView::from_core(&self.tuning.player.fall_damage)
    }

    #[func]
    fn slide(&self) -> Gd<SlideTuningView> {
        SlideTuningView::from_core(&self.tuning.player.slide)
    }

    #[func]
    fn steps(&self) -> Gd<StepTuningView> {
        StepTuningView::from_core(&self.tuning.player.steps)
    }

    #[func]
    fn exposure(&self) -> Gd<ExposureTuningView> {
        ExposureTuningView::from_core(&self.tuning.player.exposure)
    }

    #[func]
    fn blink(&self) -> Gd<BlinkTuningView> {
        BlinkTuningView::from_core(&self.tuning.abilities.blink)
    }

    #[func]
    fn ledge(&self) -> Gd<LedgeTuningView> {
        LedgeTuningView::from_core(&self.tuning.abilities.ledge)
    }

    #[func]
    fn mantle(&self) -> Gd<MantleTuningView> {
        MantleTuningView::from_core(&self.tuning.abilities.mantle)
    }

    #[func]
    fn takedown(&self) -> Gd<TakedownTuningView> {
        TakedownTuningView::from_core(&self.tuning.abilities.takedown)
    }

    /// Поведение архетипа охранника. null, если архетипа нет.
    #[func]
    fn behaviour_of(&self, archetype: StringName) -> Option<Gd<BehaviourTuningView>> {
        let profile = self
            .tuning
            .archetype(&archetype.to_string())
            .and_then(|a| self.tuning.behaviour_profile(&a.behaviour));
        log_err(profile).map(BehaviourTuningView::from_core)
    }

    /// Зрение архетипа охранника (для отладочной отрисовки конусов). null, если архетипа нет.
    #[func]
    fn vision_of(&self, archetype: StringName) -> Option<Gd<VisionTuningView>> {
        let profile = self
            .tuning
            .archetype(&archetype.to_string())
            .and_then(|a| self.tuning.perception_profile(&a.perception));
        log_err(profile).map(|p| VisionTuningView::from_core(&p.vision))
    }

    /// Есть ли архетип с таким именем.
    #[func]
    fn has_archetype(&self, archetype: StringName) -> bool {
        self.tuning.archetype(&archetype.to_string()).is_ok()
    }
}

impl GameConfig {
    /// Текущие настройки. Держите `Rc` только на время вычисления: после `reload` придут новые.
    pub fn tuning(&self) -> Rc<GameTuning> {
        Rc::clone(&self.tuning)
    }
}

fn read_tuning(directory: &GString) -> Result<GameTuning, ConfigError> {
    GameTuning::load_with(|domain| {
        let path = format!("{directory}/{domain}.toml");
        if !FileAccess::file_exists(&path) {
            return Err(format!("нет файла {path}"));
        }
        let text = FileAccess::get_file_as_string(&path);
        if text.is_empty() {
            return Err(format!("{path}: {:?}", FileAccess::get_open_error()));
        }
        Ok(text.to_string())
    })
}

pub fn log_err<T>(result: Result<T, ConfigError>) -> Option<T> {
    result
        .map_err(|e| {
            godot_error!("{e}");
        })
        .ok()
}

/// Объявляет вид раздела настроек: класс Godot со свойствами только для чтения.
macro_rules! tuning_view {
    ($(#[$doc:meta])* $view:ident from $core:ty { $($field:ident : $ty:ty),* $(,)? }) => {
        $(#[$doc])*
        #[derive(GodotClass)]
        #[class(no_init, base = RefCounted)]
        pub struct $view {
            $( #[var(no_set)] $field: $ty, )*
        }

        impl $view {
            pub fn from_core(c: &$core) -> Gd<Self> {
                Gd::from_object(Self { $( $field: c.$field as $ty, )* })
            }
        }
    };
}

tuning_view! {
    /// Размеры тела игрока (`player.toml` → `[body]`).
    BodyTuningView from BodyTuning {
        radius: f32, stand_height: f32, crouch_height: f32,
        stand_eye_height: f32, crouch_eye_height: f32, stance_transition_time: f32,
    }
}

tuning_view! {
    /// Камера игрока (`player.toml` → `[camera]`).
    CameraTuningView from CameraTuning {
        fov_deg: f32, mouse_sensitivity: f32, pitch_limit_deg: f32,
        lean_distance: f32, lean_roll_deg: f32, lean_stiffness: f32, lean_damping: f32,
        snap_turn_time: f32,
    }
}

tuning_view! {
    /// Заметность игрока (`player.toml` → `[exposure]`).
    ExposureTuningView from ExposureTuning {
        standing: f32, crouching: f32, running_bonus: f32, sliding: f32, hanging: f32,
        traversing: f32,
        locked: f32,
    }
}

tuning_view! {
    /// Подкат (`player.toml` → `[slide]`).
    SlideTuningView from SlideTuning {
        min_entry_speed: f32, boost: f32, max_entry_speed: f32, deceleration: f32,
        exit_speed: f32, max_duration: f32, steer_rate_deg: f32, cooldown: f32,
    }
}

tuning_view! {
    /// Телепорт (`abilities.toml` → `[blink]`).
    BlinkTuningView from BlinkTuning {
        max_range: f32, min_range: f32, cooldown: f32, travel_time: f32, fov_kick_deg: f32,
        travel_ease_power: f32, max_rise: f32,
    }
}

tuning_view! {
    /// Забирание (`abilities.toml` → `[mantle]`).
    MantleTuningView from MantleTuning {
        pitch_nod_deg: f32,
        grab_fall_speed_high: f32, grab_min_height_fast: f32, grab_fall_speed_max: f32,
        clearance: f32, opening_width_margin: f32,
    }
}

tuning_view! {
    /// Тихое убийство (`abilities.toml` → `[takedown]`).
    TakedownTuningView from TakedownTuning {
        engage_distance: f32, slide_engage_distance: f32, pose_distance: f32, snap_time: f32,
        duration: f32,
    }
}

tuning_view! {
    /// Поведение охранника (`guards.toml` → `[behaviours.*]`).
    BehaviourTuningView from BehaviourProfile {
        patrol_speed: f32, chase_speed: f32, turn_speed_deg: f32,
        catch_distance: f32, arrive_distance: f32,
    }
}

tuning_view! {
    /// Зрение (`perception.toml` → `[profiles.*.vision]`).
    VisionTuningView from VisionTuning {
        near_range: f32, near_half_angle_deg: f32,
        far_range: f32, far_half_angle_deg: f32, peripheral_range: f32,
    }
}

tuning_view! {
    /// Ступени (`player.toml` → `[steps]`): `snap_down` — длина прилипания тела к полу.
    StepTuningView from StepTuning {
        max_height: f32, snap_down: f32,
    }
}

tuning_view! {
    /// Уступы (`abilities.toml` → `[ledge]`): `floor_min_normal_y` — что считается полом.
    LedgeTuningView from LedgeTuning {
        floor_min_normal_y: f32,
    }
}

tuning_view! {
    /// Передвижение игрока (`player.toml` → `[locomotion]`): скорости режимов и своя гравитация.
    LocomotionTuningView from LocomotionTuning {
        slow_walk_speed: f32, walk_speed: f32, run_speed: f32,
        gravity: f32, jump_velocity: f32, max_fall_speed: f32,
    }
}

tuning_view! {
    /// Урон от падения (`player.toml` → `[fall_damage]`), м.
    FallDamageTuningView from FallDamageTuning {
        min_height: f32, lethal_height: f32,
    }
}
