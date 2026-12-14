//! `StealthDirector` — сервис восприятия уровня.
//!
//! Держит реестр датчиков (охранники) и целей (игрок, тела), принимает шумы и по бюджету обновляет
//! осведомлённость наблюдателей: геометрия зон зрения и слуха считается в ядре, лучи прямой видимости
//! и заглушения пускает физика Godot.
//!
//! Правила повторного входа (gdext паникует, если обработчик сигнала вызывает объект, который сейчас
//! занят `&mut self`):
//! - такт директора не вызывает GDScript: поведение само опрашивает датчики;
//! - методы, испускающие `noise_emitted`, принимают `Gd<Self>` (`gd_self`) и испускают сигнал уже после
//!   того, как освободили объект, поэтому обработчик может снова вызывать директора.

use std::collections::BTreeSet;

use godot::classes::{INode3D, Node3D, PhysicsDirectSpaceState3D, PhysicsRayQueryParameters3D};
use godot::prelude::*;
use stealth_core::awareness::{AwarenessState, Stimulus};
use stealth_core::config::{GameTuning, PerceptionProfile, TargetKind, VisionTuning};
use stealth_core::glam::Vec3;
use stealth_core::hearing;
use stealth_core::noise::{Noise, NoiseEvent, NoiseMeaning, NoiseThreat};
use stealth_core::scheduler::RoundRobinScheduler;
use stealth_core::vision::{self, Eye, VisibleSample};

use crate::config::GameConfig;
use crate::convert::{forward_of, to_vec3, to_vector3};
use crate::perception_nodes::{StealthSensor, StealthTarget};

/// Шум в очереди вместе с тем, кто его издал (сам себя источник не слышит).
struct QueuedNoise {
    noise: Noise,
    source: Option<InstanceId>,
}

/// Цель восприятия, снятая один раз за такт: точки и веса уже сопоставлены с профилем.
struct TargetSnapshot {
    id: i64,
    kind: TargetKind,
    exposure: f32,
    origin: Vec3,
    /// Вес и мировая позиция каждой точки видимости из профиля.
    samples: Vec<(f32, Vec3)>,
    total_weight: f32,
    /// Как далеко от `origin` лежат точки — для грубого отсечения по дальности.
    extent: f32,
    discovery_visibility: f32,
}

#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct StealthDirector {
    base: Base<Node3D>,
    /// Слои физики, которые перекрывают обзор.
    #[export(flags_3d_physics)]
    vision_mask: u32,
    /// Слои физики, которые глушат звук.
    #[export(flags_3d_physics)]
    hearing_mask: u32,
    config: Option<Gd<GameConfig>>,
    sensors: Vec<Gd<StealthSensor>>,
    targets: Vec<Gd<StealthTarget>>,
    noises: Vec<QueuedNoise>,
    scheduler: RoundRobinScheduler,
    clock: f64,
    /// Ошибки, уже выведенные в лог: в горячем цикле каждая пишется один раз.
    reported: BTreeSet<String>,
}

#[godot_api]
impl INode3D for StealthDirector {
    fn physics_process(&mut self, delta: f64) {
        self.clock += delta;
        let (Some(config), Some(space)) = (self.config.clone(), self.space_state()) else {
            self.noises.clear();
            return;
        };
        let tuning = config.bind().tuning();
        let los = LineOfSight::new(space);

        self.sensors.retain(|s| s.is_instance_valid());
        self.targets.retain(|t| t.is_instance_valid());

        let mut problems = Vec::new();
        self.propagate_noises(&tuning, &los, &mut problems);
        let targets = self.snapshot_targets(&tuning, &mut problems);
        self.update_sensors(&tuning, &los, &targets, delta as f32, &mut problems);
        for problem in problems {
            self.report_once(problem);
        }
    }
}

#[godot_api]
impl StealthDirector {
    /// Шум для отладки и звуковых эффектов: где, какого радиуса и что это было.
    #[signal]
    fn noise_emitted(position: Vector3, radius: f32, kind: StringName);

    /// Подключает настройки. Без них директор ничего не делает.
    #[func]
    fn setup(&mut self, config: Gd<GameConfig>) {
        if self.vision_mask == 0 || self.hearing_mask == 0 {
            godot_error!(
                "StealthDirector {}: vision_mask или hearing_mask не заданы — стены не будут \
                 закрывать обзор и глушить звук",
                self.base().get_path()
            );
        }
        self.config = Some(config);
    }

    #[func]
    fn register_sensor(&mut self, sensor: Gd<StealthSensor>) {
        let archetype = sensor.bind().archetype_id();
        if let Some(config) = &self.config
            && let Err(e) = config.bind().tuning().archetype(&archetype)
        {
            godot_error!("Датчик {}: {e}", sensor.get_path());
            return;
        }
        if !self.sensors.contains(&sensor) {
            self.sensors.push(sensor);
        }
    }

    #[func]
    fn unregister_sensor(&mut self, sensor: Gd<StealthSensor>) {
        self.sensors.retain(|s| *s != sensor);
    }

    #[func]
    fn register_target(&mut self, target: Gd<StealthTarget>) {
        let profile = target.bind().profile_id();
        if let Some(config) = &self.config
            && let Err(e) = config.bind().tuning().target_profile(&profile)
        {
            godot_error!("Цель восприятия {}: {e}", target.get_path());
            return;
        }
        if !self.targets.contains(&target) {
            self.targets.push(target);
        }
    }

    #[func]
    fn unregister_target(&mut self, target: Gd<StealthTarget>) {
        self.targets.retain(|t| *t != target);
    }

    /// Подозрительный шум заданного радиуса: шаги, приземление. `kind` — вид шума: по нему
    /// `noise.toml` → `[threat]` задаёт класс угрозы (минорный или мажорный).
    #[func(gd_self)]
    fn emit_noise(mut this: Gd<Self>, position: Vector3, radius: f32, kind: StringName) {
        let threat = this.bind_mut().threat_of(&kind);
        let noise = Noise {
            position: to_vec3(position),
            radius,
            meaning: NoiseMeaning::Suspicious { threat },
        };
        this.bind_mut().queue(noise, None);
        Self::announce(&mut this, position, radius, &kind);
    }

    /// Дискретное событие с радиусом из `noise.toml` → `[events]`: `takedown`, `blink_arrival`, `body_fall`.
    #[func(gd_self)]
    fn emit_event(mut this: Gd<Self>, event: StringName, position: Vector3) {
        let Some(radius) = this.bind().event_radius(&event) else {
            return;
        };
        let threat = this.bind_mut().threat_of(&event);
        let noise = Noise {
            position: to_vec3(position),
            radius,
            meaning: NoiseMeaning::Suspicious { threat },
        };
        this.bind_mut().queue(noise, None);
        Self::announce(&mut this, position, radius, &event);
    }

    /// Крик тревоги охранника `shouter`: союзники в радиусе идут обыскивать место `intruder_at`.
    #[func(gd_self)]
    fn emit_alarm(mut this: Gd<Self>, shouter: Gd<StealthSensor>, intruder_at: Vector3) {
        let key = StringName::from(NoiseEvent::Shout.key());
        let Some(radius) = this.bind().event_radius(&key) else {
            return;
        };
        let position = shouter.get_global_position();
        let noise = Noise {
            position: to_vec3(position),
            radius,
            meaning: NoiseMeaning::Alarm {
                intruder_at: to_vec3(intruder_at),
            },
        };
        this.bind_mut().queue(noise, Some(shouter.instance_id()));
        Self::announce(&mut this, position, radius, &key);
    }

    #[func]
    fn sensor_count(&self) -> i64 {
        self.sensors.len() as i64
    }
}

impl StealthDirector {
    fn space_state(&self) -> Option<Gd<PhysicsDirectSpaceState3D>> {
        self.base().get_world_3d()?.get_direct_space_state()
    }

    /// Испускает `noise_emitted`. Вызывать, только когда объект не занят (`bind` / `bind_mut` отпущены).
    fn announce(this: &mut Gd<Self>, position: Vector3, radius: f32, kind: &StringName) {
        this.signals().noise_emitted().emit(position, radius, kind);
    }

    fn event_radius(&self, event: &StringName) -> Option<f32> {
        let config = self.config.as_ref()?;
        let key = event.to_string();
        if NoiseEvent::parse(&key).is_none() {
            godot_error!("Неизвестное шумовое событие «{key}»");
            return None;
        }
        config.bind().tuning().noise.events.get(&key).copied()
    }

    /// Класс угрозы шума по виду. Неизвестный вид — ошибка в лог (один раз) и класс «мажорный»:
    /// лучше лишняя настороженность охраны, чем незамеченный шум.
    fn threat_of(&mut self, kind: &StringName) -> NoiseThreat {
        let key = kind.to_string();
        let threat = self
            .config
            .as_ref()
            .and_then(|c| c.bind().tuning().noise.threat.get(&key).copied());
        threat.unwrap_or_else(|| {
            self.report_once(format!(
                "Шум «{key}» без класса угрозы в noise.toml → [threat]"
            ));
            NoiseThreat::Major
        })
    }

    fn queue(&mut self, noise: Noise, source: Option<InstanceId>) {
        self.noises.push(QueuedNoise { noise, source });
    }

    fn report_once(&mut self, problem: String) {
        if self.reported.insert(problem.clone()) {
            godot_error!("{problem}");
        }
    }

    fn propagate_noises(
        &mut self,
        tuning: &GameTuning,
        los: &LineOfSight,
        problems: &mut Vec<String>,
    ) {
        let noises = std::mem::take(&mut self.noises);
        if noises.is_empty() {
            return;
        }
        for mut sensor in self.sensors.iter().cloned() {
            let ear = to_vec3(sensor.get_global_position());
            let id = sensor.instance_id();
            let mut s = sensor.bind_mut();
            if !s.is_active() {
                continue;
            }
            let profile = match perception_of(tuning, &s.archetype_id()) {
                Ok(p) => p,
                Err(problem) => {
                    problems.push(problem);
                    continue;
                }
            };
            for queued in noises.iter().filter(|q| q.source != Some(id)) {
                let noise = &queued.noise;
                if ear.distance(noise.position) > hearing::audible_distance(&profile.hearing, noise)
                {
                    continue;
                }
                let occluded = los.blocked(noise.position, ear, self.hearing_mask);
                let Some(intensity) = hearing::perceived_intensity(
                    &tuning.noise.propagation,
                    &profile.hearing,
                    ear,
                    noise,
                    occluded,
                ) else {
                    continue;
                };
                s.pending.push(match noise.meaning {
                    NoiseMeaning::Suspicious { threat } => Stimulus::Sound {
                        amount: hearing::suspicion_from(&profile.hearing, intensity),
                        position: noise.position,
                        threat,
                    },
                    NoiseMeaning::Alarm { intruder_at } => Stimulus::Alarm {
                        position: intruder_at,
                    },
                });
            }
        }
    }

    fn snapshot_targets(
        &self,
        tuning: &GameTuning,
        problems: &mut Vec<String>,
    ) -> Vec<TargetSnapshot> {
        let mut snapshots = Vec::with_capacity(self.targets.len());
        for target in &self.targets {
            let t = target.bind();
            if !t.is_active() {
                continue;
            }
            let profile = match tuning.target_profile(&t.profile_id()) {
                Ok(p) => p,
                Err(e) => {
                    problems.push(format!("Цель восприятия {}: {e}", target.get_path()));
                    continue;
                }
            };
            let origin = to_vec3(target.get_global_position());
            let samples: Vec<(f32, Vec3)> = t
                .sample_points()
                .into_iter()
                .filter_map(|(name, point)| Some((*profile.samples.get(&name)?, to_vec3(point))))
                .collect();
            let extent = samples
                .iter()
                .map(|(_, p)| p.distance(origin))
                .fold(0.0, f32::max);
            snapshots.push(TargetSnapshot {
                id: target.instance_id().to_i64(),
                kind: profile.kind,
                exposure: t.current_exposure(),
                origin,
                samples,
                total_weight: profile.samples.values().sum(),
                extent,
                discovery_visibility: profile.discovery_visibility,
            });
        }
        snapshots
    }

    fn update_sensors(
        &mut self,
        tuning: &GameTuning,
        los: &LineOfSight,
        targets: &[TargetSnapshot],
        dt: f32,
        problems: &mut Vec<String>,
    ) {
        let planned = self
            .scheduler
            .plan(&tuning.simulation.perception, self.sensors.len(), dt);
        let fallback_dt = 1.0 / tuning.simulation.perception.sensor_update_hz;
        for index in planned {
            let mut sensor = self.sensors[index].clone();
            let sensor_node = sensor.clone().upcast::<Node3D>();
            let eye = Eye {
                position: to_vec3(sensor_node.get_global_position()),
                forward: forward_of(&sensor_node),
            };

            let mut s = sensor.bind_mut();
            let profile = match perception_of(tuning, &s.archetype_id()) {
                Ok(p) => p,
                Err(problem) => {
                    problems.push(problem);
                    continue;
                }
            };
            let since = s
                .last_update_time
                .map_or(fallback_dt, |t| (self.clock - t) as f32);
            s.last_update_time = Some(self.clock);

            let mut stimuli = std::mem::take(&mut s.pending);
            if !s.is_active() {
                continue;
            }
            let state = s.snapshot().state;
            self.look(
                &profile.vision,
                &eye,
                los,
                targets,
                state,
                &mut s.known_bodies,
                &mut stimuli,
            );
            s.model
                .update(&profile.awareness, &profile.hearing, since, &stimuli);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn look(
        &self,
        vision_tuning: &VisionTuning,
        eye: &Eye,
        los: &LineOfSight,
        targets: &[TargetSnapshot],
        state: AwarenessState,
        known_bodies: &mut BTreeSet<i64>,
        stimuli: &mut Vec<Stimulus>,
    ) {
        for target in targets {
            if target.origin.distance(eye.position) > vision_tuning.max_range() + target.extent {
                continue;
            }
            let visible: Vec<VisibleSample> = target
                .samples
                .iter()
                .filter_map(|&(weight, point)| {
                    let gain = vision::zone_gain(vision_tuning, eye, point);
                    (gain > 0.0 && !los.blocked(eye.position, point, self.vision_mask))
                        .then_some(VisibleSample { gain, weight })
                })
                .collect();
            if visible.is_empty() {
                continue;
            }
            match target.kind {
                TargetKind::Intruder => stimuli.push(Stimulus::Sight {
                    rate: vision::sight_rate(&visible, target.total_weight, target.exposure),
                    position: target.origin,
                }),
                TargetKind::Body => {
                    // В погоне на тело не отвлекаются; запомнить его можно, только когда оно сработало.
                    let can_react = state != AwarenessState::Alerted;
                    let seen_enough = vision::visible_fraction(&visible, target.total_weight)
                        >= target.discovery_visibility;
                    if can_react && seen_enough && known_bodies.insert(target.id) {
                        stimuli.push(Stimulus::BodyFound {
                            position: target.origin,
                        });
                    }
                }
            }
        }
    }
}

fn perception_of<'a>(
    tuning: &'a GameTuning,
    archetype: &str,
) -> Result<&'a PerceptionProfile, String> {
    tuning
        .archetype(archetype)
        .and_then(|a| tuning.perception_profile(&a.perception))
        .map_err(|e| format!("Датчик восприятия: {e}"))
}

/// Лучи прямой видимости через физику Godot. Параметры запроса создаются один раз на такт.
struct LineOfSight {
    space: Gd<PhysicsDirectSpaceState3D>,
    query: Gd<PhysicsRayQueryParameters3D>,
}

impl LineOfSight {
    fn new(space: Gd<PhysicsDirectSpaceState3D>) -> Self {
        Self {
            space,
            query: PhysicsRayQueryParameters3D::new_gd(),
        }
    }

    fn blocked(&self, from: Vec3, to: Vec3, mask: u32) -> bool {
        let mut query = self.query.clone();
        query.set_from(to_vector3(from));
        query.set_to(to_vector3(to));
        query.set_collision_mask(mask);
        !self.space.clone().intersect_ray(&query).is_empty()
    }
}
