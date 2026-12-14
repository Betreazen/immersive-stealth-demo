//! Перемещение по геометрии: телепорт, уступы, вис и забирание.
//!
//! Ядро не знает о физическом движке: мир скрыт за трейтом [`SpatialQuery`]. В игре его реализует
//! слой Godot (лучи и проверки капсулой), в тестах — простая сцена из коробок.
//!
//! Правила телепорта при попадании прицела в стену:
//! - если верх уступа не выше `climb_allowance` над точкой попадания и путь до него укладывается
//!   в дальность телепорта — игрок оказывается **на уступе**;
//! - иначе, если край досягаем руками (`hang_reach`) — игрок **повисает** на краю;
//! - иначе игрок появляется у стены и **падает**.

use glam::Vec3;

use crate::config::{BlinkTuning, LedgeTuning, MantleTuning};

/// Попадание луча.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    pub point: Vec3,
    pub normal: Vec3,
}

/// Размеры капсулы тела.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyShape {
    pub radius: f32,
    pub height: f32,
}

/// Запросы к геометрии мира. Реализуются движком.
pub trait SpatialQuery {
    /// Первое попадание луча от `from` к `to`. Поверхности, внутри которых начинается луч, не считаются.
    fn cast_ray(&self, from: Vec3, to: Vec3) -> Option<RayHit>;

    /// Помещается ли капсула тела, стоящая ступнями в точке `feet`, не пересекая геометрию.
    fn body_fits(&self, feet: Vec3, body: BodyShape) -> bool;
}

/// Найденный уступ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ledge {
    /// Точка на краю уступа (верхняя кромка стены).
    pub edge: Vec3,
    /// Где встанет игрок, поднявшись на уступ.
    pub top_feet: Vec3,
    /// Горизонтальная нормаль стены, смотрит от стены к игроку.
    pub wall_normal: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlinkOutcome {
    /// Встаёт на поверхность.
    Stand,
    /// Повисает на краю уступа.
    Hang,
    /// Появляется в воздухе или у стены и падает.
    Fall,
}

impl BlinkOutcome {
    /// Числовой код для Godot. Порядок стабилен.
    pub const fn code(self) -> i64 {
        match self {
            Self::Stand => 0,
            Self::Hang => 1,
            Self::Fall => 2,
        }
    }
}

/// План телепорта: куда и в каком состоянии окажется игрок.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlinkPlan {
    pub outcome: BlinkOutcome,
    /// Куда встанут ступни.
    pub feet: Vec3,
    /// Где рисовать метку прицела.
    pub marker: Vec3,
    /// Уступ, если исход — вис.
    pub ledge: Option<Ledge>,
}

/// Настройки, нужные для перемещений, одним набором.
#[derive(Debug, Clone, Copy)]
pub struct TraversalRules<'a> {
    pub blink: &'a BlinkTuning,
    pub ledge: &'a LedgeTuning,
    pub mantle: &'a MantleTuning,
    pub body: BodyShape,
}

/// Ищет уступ над точкой попадания в стену. `search_height` — как высоко над точкой искать верх.
pub fn find_ledge(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    wall_hit: &RayHit,
    search_height: f32,
) -> Option<Ledge> {
    let ledge = rules.ledge;
    let wall_normal = horizontal(wall_hit.normal).try_normalize()?;
    if wall_hit.normal.y.abs() >= ledge.floor_min_normal_y {
        return None; // это пол или потолок, а не стена
    }

    // Колонка сразу за лицевой гранью стены: луч сверху вниз находит верх уступа.
    let inside = wall_hit.point - wall_normal * ledge.inset;
    let from = inside + Vec3::Y * search_height;
    let to = inside - Vec3::Y * ledge.surface_skin;
    let top = world.cast_ray(from, to)?;
    if top.normal.y < ledge.floor_min_normal_y || top.point.y <= wall_hit.point.y {
        return None;
    }

    // Верх должен продолжать ту же стену. Иначе за тонким забором найдётся пол повыше, и игрок
    // «пройдёт» сквозь забор. Луч снаружи чуть ниже верха обязан упереться в стену до колонки.
    let below_top = top.point.y - ledge.surface_skin;
    let outside =
        Vec3::new(wall_hit.point.x, below_top, wall_hit.point.z) + wall_normal * ledge.surface_skin;
    let probe_end = outside - wall_normal * (ledge.inset + ledge.surface_skin);
    let continuous = world.cast_ray(outside, probe_end).is_some_and(|face| {
        face.normal.y.abs() < ledge.floor_min_normal_y
            && face.point.distance(outside) <= ledge.surface_skin + ledge.face_tolerance
    });
    if !continuous {
        return None;
    }

    let top_feet = Vec3::new(inside.x, top.point.y, inside.z);
    if !world.body_fits(lift(top_feet, ledge), rules.body) {
        return None;
    }
    Some(Ledge {
        edge: Vec3::new(wall_hit.point.x, top.point.y, wall_hit.point.z),
        top_feet,
        wall_normal,
    })
}

/// Планирует телепорт из положения `feet` по прицелу от глаз `eye` в направлении `aim`.
/// `None` — телепорт невозможен (слишком близко или некуда встать).
pub fn plan_blink(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    feet: Vec3,
    eye: Vec3,
    aim: Vec3,
) -> Option<BlinkPlan> {
    let aim = aim.try_normalize()?;
    let end = eye + aim * rules.blink.max_range;

    let plan = match world.cast_ray(eye, end) {
        None => settle(world, rules, end, eye)?,
        Some(hit) if hit.normal.y >= rules.ledge.floor_min_normal_y => {
            settle(world, rules, hit.point, eye)?
        }
        Some(hit) if hit.normal.y <= -rules.ledge.floor_min_normal_y => {
            // Потолок: встать под ним так, чтобы макушка не упиралась.
            let below = hit.point - Vec3::Y * (rules.body.height + rules.ledge.surface_skin);
            settle(world, rules, below, eye)?
        }
        Some(hit) => plan_wall(world, rules, feet, eye, &hit)?,
    };

    (plan.feet.distance(feet) >= rules.blink.min_range).then_some(plan)
}

fn plan_wall(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    feet: Vec3,
    eye: Vec3,
    hit: &RayHit,
) -> Option<BlinkPlan> {
    let ledge_rules = rules.ledge;
    let normal = horizontal(hit.normal).try_normalize()?;
    let at_wall = hit.point + normal * (rules.body.radius + ledge_rules.surface_skin);

    if let Some(ledge) = find_ledge(world, rules, hit, ledge_rules.search_height) {
        let rise = ledge.top_feet.y - hit.point.y;
        let travel = ledge.top_feet.distance(feet);
        if rise <= rules.blink.climb_allowance && travel <= rules.blink.max_range {
            return Some(BlinkPlan {
                outcome: BlinkOutcome::Stand,
                feet: ledge.top_feet,
                marker: ledge.top_feet,
                ledge: None,
            });
        }
        let hang_feet = hang_position(rules, &ledge);
        let reachable = ledge.edge.y - at_wall.y <= ledge_rules.hang_reach;
        if reachable && world.body_fits(hang_feet, rules.body) {
            return Some(BlinkPlan {
                outcome: BlinkOutcome::Hang,
                feet: hang_feet,
                marker: ledge.edge,
                ledge: Some(ledge),
            });
        }
    }
    settle(world, rules, at_wall, eye)
}

/// Где окажутся ступни игрока, висящего на уступе.
pub fn hang_position(rules: &TraversalRules<'_>, ledge: &Ledge) -> Vec3 {
    let offset = ledge.wall_normal * (rules.body.radius + rules.ledge.surface_skin);
    Vec3::new(
        ledge.edge.x,
        ledge.edge.y - rules.ledge.hang_drop,
        ledge.edge.z,
    ) + offset
}

/// Находит ближайшее к `target` место, где помещается тело (отступая к `eye`), и решает, стоит ли
/// игрок там или падает.
fn settle(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    target: Vec3,
    eye: Vec3,
) -> Option<BlinkPlan> {
    let spot = fit_or_back_off(world, rules, target, eye)?;
    let ground_probe = world.cast_ray(
        spot + Vec3::Y * rules.ledge.surface_skin,
        spot - Vec3::Y * rules.blink.ground_snap_distance,
    );
    let grounded = ground_probe
        .filter(|g| g.normal.y >= rules.ledge.floor_min_normal_y)
        .map(|g| g.point)
        .filter(|&floor| world.body_fits(lift(floor, rules.ledge), rules.body));

    Some(match grounded {
        Some(floor) => BlinkPlan {
            outcome: BlinkOutcome::Stand,
            feet: floor,
            marker: floor,
            ledge: None,
        },
        None => BlinkPlan {
            outcome: BlinkOutcome::Fall,
            feet: spot,
            marker: spot,
            ledge: None,
        },
    })
}

fn fit_or_back_off(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    target: Vec3,
    eye: Vec3,
) -> Option<Vec3> {
    let back = (eye - target).normalize_or_zero();
    // Отступ не дальше глаз игрока: иначе кандидат окажется за спиной, возможно за стеной.
    let max_back = eye.distance(target);
    (0..=rules.blink.max_backoff_steps)
        .map(|i| (rules.blink.backoff_step * i as f32).min(max_back))
        .map(|offset| target + back * offset)
        .find(|&candidate| world.body_fits(lift(candidate, rules.ledge), rules.body))
}

/// Ищет уступ для забирания перед игроком: ящик, подоконник, край крыши.
pub fn find_mantle(
    world: &impl SpatialQuery,
    rules: &TraversalRules<'_>,
    feet: Vec3,
    facing: Vec3,
) -> Option<Ledge> {
    let mantle = rules.mantle;
    let forward = horizontal(facing).try_normalize()?;
    let from = feet + Vec3::Y * mantle.min_height.max(rules.ledge.surface_skin);
    let to = from + forward * (rules.body.radius + mantle.forward_reach);
    let wall = world.cast_ray(from, to)?;
    let search_height = (mantle.max_height - mantle.min_height).max(rules.ledge.surface_skin);
    let ledge = find_ledge(world, rules, &wall, search_height)?;
    let rise = ledge.top_feet.y - feet.y;
    (mantle.min_height..=mantle.max_height)
        .contains(&rise)
        .then_some(ledge)
}

fn horizontal(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn lift(feet: Vec3, ledge: &LedgeTuning) -> Vec3 {
    feet + Vec3::Y * ledge.surface_skin
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{BoxWorld, tuning};

    struct Fixture {
        blink: BlinkTuning,
        ledge: LedgeTuning,
        mantle: MantleTuning,
        body: BodyShape,
    }

    impl Fixture {
        fn new() -> Self {
            let t = tuning();
            Self {
                blink: t.abilities.blink.clone(),
                ledge: t.abilities.ledge.clone(),
                mantle: t.abilities.mantle.clone(),
                body: BodyShape {
                    radius: t.player.body.radius,
                    height: t.player.body.stand_height,
                },
            }
        }

        fn rules(&self) -> TraversalRules<'_> {
            TraversalRules {
                blink: &self.blink,
                ledge: &self.ledge,
                mantle: &self.mantle,
                body: self.body,
            }
        }
    }

    const FEET: Vec3 = Vec3::ZERO;
    const EYE: Vec3 = Vec3::new(0.0, 1.65, 0.0);

    fn ground() -> BoxWorld {
        BoxWorld::default().with_box(Vec3::new(-50.0, -1.0, -50.0), Vec3::new(50.0, 0.0, 50.0))
    }

    fn aim_at(point: Vec3) -> Vec3 {
        (point - EYE).normalize()
    }

    #[test]
    fn blinks_onto_floor_ahead() {
        let f = Fixture::new();
        let target = Vec3::new(0.0, 0.0, -6.0);
        let plan = plan_blink(&ground(), &f.rules(), FEET, EYE, aim_at(target)).unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Stand);
        assert!(plan.feet.distance(target) < 1e-3);
    }

    #[test]
    fn blink_into_sky_falls_at_max_range() {
        let f = Fixture::new();
        let aim = Vec3::new(0.0, 1.0, -1.0).normalize();
        let plan = plan_blink(&ground(), &f.rules(), FEET, EYE, aim).unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Fall);
        assert!((plan.feet.distance(EYE) - f.blink.max_range).abs() < 1e-3);
    }

    #[test]
    fn blink_to_low_roof_lands_on_top() {
        let f = Fixture::new();
        let world = ground().with_box(Vec3::new(-5.0, 0.0, -10.0), Vec3::new(5.0, 3.0, -5.0));
        let plan = plan_blink(
            &world,
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 2.5, -5.0)),
        )
        .unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Stand);
        assert!((plan.feet.y - 3.0).abs() < 1e-3);
        assert!(
            plan.feet.z < -5.0,
            "игрок стоит на крыше, а не перед стеной"
        );
    }

    #[test]
    fn blink_to_far_ledge_hangs_when_range_is_short() {
        let f = Fixture::new();
        let world = ground().with_box(Vec3::new(-5.0, 0.0, -16.0), Vec3::new(5.0, 4.0, -11.0));
        let plan = plan_blink(
            &world,
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 3.6, -11.0)),
        )
        .unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Hang);
        let ledge = plan.ledge.unwrap();
        assert!((ledge.edge.y - 4.0).abs() < 1e-3);
        assert!(plan.feet.z > -11.0, "висит снаружи стены");
    }

    #[test]
    fn blink_low_on_tall_wall_falls_beside_it() {
        let f = Fixture::new();
        let world = ground().with_box(Vec3::new(-5.0, 0.0, -10.0), Vec3::new(5.0, 10.0, -5.0));
        let plan = plan_blink(
            &world,
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 2.0, -5.0)),
        )
        .unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Fall);
        assert!(plan.feet.z > -5.0);
    }

    #[test]
    fn blink_too_close_is_rejected() {
        let f = Fixture::new();
        let plan = plan_blink(
            &ground(),
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 0.0, -0.4)),
        );
        assert!(plan.is_none());
    }

    #[test]
    fn blink_under_low_ceiling_backs_off() {
        let f = Fixture::new();
        let world = ground().with_box(Vec3::new(-5.0, 1.2, -8.0), Vec3::new(5.0, 2.0, -6.0));
        let plan = plan_blink(
            &world,
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 0.0, -7.0)),
        )
        .unwrap();
        assert_eq!(plan.outcome, BlinkOutcome::Stand);
        assert!(
            plan.feet.z > -6.0 + f.body.radius - 1e-3,
            "капсула не пересекает потолок"
        );
    }

    #[test]
    fn blink_does_not_pass_through_thin_fence_onto_platform_behind() {
        let f = Fixture::new();
        let world = ground()
            .with_box(Vec3::new(-5.0, 0.0, -6.0), Vec3::new(5.0, 1.5, -5.8))
            .with_box(Vec3::new(-5.0, 0.0, -12.0), Vec3::new(5.0, 2.0, -6.2));
        let plan = plan_blink(
            &world,
            &f.rules(),
            FEET,
            EYE,
            aim_at(Vec3::new(0.0, 1.2, -5.8)),
        )
        .unwrap();
        assert_ne!(plan.outcome, BlinkOutcome::Stand, "{plan:?}");
        assert!(plan.feet.z > -5.8, "игрок остаётся перед забором: {plan:?}");
    }

    #[test]
    fn backoff_never_goes_behind_the_player() {
        let f = Fixture::new();
        // Низкий потолок над всем полом: встать нельзя нигде, отступ не должен уйти за спину.
        let world = ground().with_box(Vec3::new(-50.0, 1.0, -50.0), Vec3::new(50.0, 1.5, 50.0));
        let eye = Vec3::new(0.0, 0.8, 0.0);
        let plan = plan_blink(&world, &f.rules(), FEET, eye, Vec3::NEG_Z);
        if let Some(plan) = plan {
            assert!(plan.feet.z <= 0.0 + 1e-4, "кандидат за спиной: {plan:?}");
        }
    }

    #[test]
    fn mantles_onto_crate_but_not_step_or_wall() {
        let f = Fixture::new();
        let facing = Vec3::NEG_Z;
        let crate_world = ground().with_box(Vec3::new(-1.0, 0.0, -2.0), Vec3::new(1.0, 1.2, -0.6));
        let ledge = find_mantle(&crate_world, &f.rules(), FEET, facing).unwrap();
        assert!((ledge.top_feet.y - 1.2).abs() < 1e-3);

        let step = ground().with_box(Vec3::new(-1.0, 0.0, -2.0), Vec3::new(1.0, 0.3, -0.6));
        assert!(find_mantle(&step, &f.rules(), FEET, facing).is_none());

        let wall = ground().with_box(Vec3::new(-1.0, 0.0, -2.0), Vec3::new(1.0, 6.0, -0.6));
        assert!(find_mantle(&wall, &f.rules(), FEET, facing).is_none());
    }
}
