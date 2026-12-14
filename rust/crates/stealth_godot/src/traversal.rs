//! `TraversalSolver` — телепорт, уступы и проверки места для тела на физике Godot.

use godot::classes::{
    CapsuleShape3D, Node3D, PhysicsDirectSpaceState3D, PhysicsRayQueryParameters3D,
    PhysicsShapeQueryParameters3D,
};
use godot::prelude::*;
use stealth_core::glam::Vec3;
use stealth_core::traversal::{
    self, BlinkOutcome, BodyShape, Ledge, RayHit, SpatialQuery, TraversalRules,
};

use crate::config::GameConfig;
use crate::convert::{to_vec3, to_vector3};

/// План телепорта для GDScript.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct BlinkPlanView {
    /// 0 — встать, 1 — повиснуть, 2 — упасть.
    #[var(no_set)]
    outcome: i64,
    #[var(no_set)]
    feet: Vector3,
    #[var(no_set)]
    marker: Vector3,
    /// Уступ, если исход — вис; иначе null.
    #[var(no_set)]
    ledge: Option<Gd<LedgeView>>,
}

/// Уступ для GDScript.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct LedgeView {
    #[var(no_set)]
    edge: Vector3,
    #[var(no_set)]
    top_feet: Vector3,
    #[var(no_set)]
    wall_normal: Vector3,
}

impl LedgeView {
    fn from_core(l: &Ledge) -> Gd<Self> {
        Gd::from_object(Self {
            edge: to_vector3(l.edge),
            top_feet: to_vector3(l.top_feet),
            wall_normal: to_vector3(l.wall_normal),
        })
    }
}

#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct TraversalSolver {
    config: Gd<GameConfig>,
    /// Что считается геометрией для лучей телепорта и поиска уступов (стены, полы).
    #[var]
    geometry_mask: u32,
    /// Что мешает телу встать (геометрия и другие персонажи).
    #[var]
    body_mask: u32,
}

#[godot_api]
impl TraversalSolver {
    #[constant]
    const OUTCOME_STAND: i64 = BlinkOutcome::Stand.code();
    #[constant]
    const OUTCOME_HANG: i64 = BlinkOutcome::Hang.code();
    #[constant]
    const OUTCOME_FALL: i64 = BlinkOutcome::Fall.code();

    #[func]
    fn create(config: Gd<GameConfig>, geometry_mask: u32, body_mask: u32) -> Gd<Self> {
        Gd::from_object(Self {
            config,
            geometry_mask,
            body_mask,
        })
    }

    /// План телепорта. `world` — любой узел в нужном мире; вызывать в физическом кадре.
    /// `exclude` — RID тел, которые не мешают (сам игрок). null, если телепорт невозможен.
    #[func]
    fn plan_blink(
        &self,
        world: Gd<Node3D>,
        feet: Vector3,
        eye: Vector3,
        aim: Vector3,
        exclude: Array<Rid>,
    ) -> Option<Gd<BlinkPlanView>> {
        let tuning = self.config.bind().tuning();
        let space = GodotSpace::new(&world, self.geometry_mask, self.body_mask, exclude)?;
        let rules = rules(&tuning, false);
        let plan =
            traversal::plan_blink(&space, &rules, to_vec3(feet), to_vec3(eye), to_vec3(aim))?;
        Some(Gd::from_object(BlinkPlanView {
            outcome: plan.outcome.code(),
            feet: to_vector3(plan.feet),
            marker: to_vector3(plan.marker),
            ledge: plan.ledge.as_ref().map(LedgeView::from_core),
        }))
    }

    /// Уступ для забирания перед игроком. null, если забраться некуда.
    #[func]
    fn find_mantle(
        &self,
        world: Gd<Node3D>,
        feet: Vector3,
        facing: Vector3,
        exclude: Array<Rid>,
    ) -> Option<Gd<LedgeView>> {
        let tuning = self.config.bind().tuning();
        let space = GodotSpace::new(&world, self.geometry_mask, self.body_mask, exclude)?;
        let rules = rules(&tuning, false);
        traversal::find_mantle(&space, &rules, to_vec3(feet), to_vec3(facing))
            .map(|l| LedgeView::from_core(&l))
    }

    /// Помещается ли тело игрока в стойке `crouching` со ступнями в `feet`.
    #[func]
    fn body_fits(
        &self,
        world: Gd<Node3D>,
        feet: Vector3,
        crouching: bool,
        exclude: Array<Rid>,
    ) -> bool {
        let tuning = self.config.bind().tuning();
        let Some(space) = GodotSpace::new(&world, self.geometry_mask, self.body_mask, exclude)
        else {
            return false;
        };
        let rules = rules(&tuning, crouching);
        let lifted = to_vec3(feet) + Vec3::Y * tuning.abilities.ledge.surface_skin;
        space.body_fits(lifted, rules.body)
    }
}

fn rules(tuning: &stealth_core::GameTuning, crouching: bool) -> TraversalRules<'_> {
    let body = &tuning.player.body;
    TraversalRules {
        blink: &tuning.abilities.blink,
        ledge: &tuning.abilities.ledge,
        mantle: &tuning.abilities.mantle,
        body: BodyShape {
            radius: body.radius,
            height: body.height(crouching),
        },
    }
}

/// Реализация запросов ядра через `PhysicsDirectSpaceState3D`.
struct GodotSpace {
    space: Gd<PhysicsDirectSpaceState3D>,
    ray: Gd<PhysicsRayQueryParameters3D>,
    shape_query: Gd<PhysicsShapeQueryParameters3D>,
    capsule: Gd<CapsuleShape3D>,
    geometry_mask: u32,
    body_mask: u32,
}

impl GodotSpace {
    fn new(
        world: &Gd<Node3D>,
        geometry_mask: u32,
        body_mask: u32,
        exclude: Array<Rid>,
    ) -> Option<Self> {
        let space = world.get_world_3d()?.get_direct_space_state()?;
        let mut ray = PhysicsRayQueryParameters3D::new_gd();
        ray.set_exclude(&exclude);
        let mut shape_query = PhysicsShapeQueryParameters3D::new_gd();
        shape_query.set_exclude(&exclude);
        let capsule = CapsuleShape3D::new_gd();
        shape_query.set_shape(&capsule);
        Some(Self {
            space,
            ray,
            shape_query,
            capsule,
            geometry_mask,
            body_mask,
        })
    }
}

impl SpatialQuery for GodotSpace {
    fn cast_ray(&self, from: Vec3, to: Vec3) -> Option<RayHit> {
        let mut ray = self.ray.clone();
        ray.set_from(to_vector3(from));
        ray.set_to(to_vector3(to));
        ray.set_collision_mask(self.geometry_mask);
        let hit = self.space.clone().intersect_ray(&ray);
        let point = hit.get("position")?.try_to::<Vector3>().ok()?;
        let normal = hit.get("normal")?.try_to::<Vector3>().ok()?;
        Some(RayHit {
            point: to_vec3(point),
            normal: to_vec3(normal),
        })
    }

    fn body_fits(&self, feet: Vec3, body: BodyShape) -> bool {
        let mut capsule = self.capsule.clone();
        capsule.set_radius(body.radius);
        capsule.set_height(body.height);
        let mut query = self.shape_query.clone();
        let center = feet + Vec3::Y * (body.height * 0.5);
        query.set_transform(Transform3D::new(Basis::IDENTITY, to_vector3(center)));
        query.set_collision_mask(self.body_mask);
        self.space
            .clone()
            .intersect_shape_ex(&query)
            .max_results(1)
            .done()
            .is_empty()
    }
}
