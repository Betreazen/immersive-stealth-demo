//! Точки и области вне зданий: прямоугольники и коробки корректны, точки лежат в границах уровня,
//! направления не нулевые.

use super::at;
use super::geometry::{aabb, rect};
use crate::config::{Scope, Validator};
use crate::level::schema::{Aabb, Heading, Point, RawLevel, Rect};

pub(super) fn check(raw: &RawLevel, v: &mut Validator) {
    let bounds = raw.level.bounds;
    let inb = |s: &mut Scope<'_>, field: &str, p: Point| in_bounds(s, field, p, &bounds);
    let l = &raw.level;
    let mut s = v.scope("level.toml");
    rect(&mut s, "bounds", &bounds);
    inb(&mut s, "start.position", l.start.position);
    heading(&mut s, "start.facing", l.start.facing);
    boxed(&mut s, "extraction", &l.extraction);

    let o = &raw.outdoor;
    for (i, z) in o.zones.iter().enumerate() {
        rect(
            &mut v.scope(&at("outdoor.toml", "zones", i, &z.id)),
            "rect",
            &z.rect,
        );
    }
    for (i, b) in o.blocks.iter().enumerate() {
        let mut s = v.scope(&at("outdoor.toml", "blocks", i, &b.id));
        aabb(&mut s, ("min", b.min), ("max", b.max));
    }
    for (i, h) in o.hatches.iter().enumerate() {
        inb(
            &mut v.scope(&at("outdoor.toml", "hatches", i, &h.id)),
            "position",
            h.position,
        );
    }
    for b in &raw.buildings {
        let file = super::building_file(&b.id);
        let fp = &b.footprint;
        let mut s = v.scope(&file);
        for (field, [x, z]) in [("footprint.min", fp.min), ("footprint.max", fp.max)] {
            inb(&mut s, field, [x, 0.0, z]);
        }
    }
    for (i, light) in raw.lights.lights.iter().enumerate() {
        inb(
            &mut v.scope(&at("lights.toml", "lights", i, &light.id)),
            "position",
            light.position,
        );
    }
    placement(raw, &bounds, v);
    for (i, r) in raw.routes.routes.iter().enumerate() {
        let mut s = v.scope(&at("routes.toml", "routes", i, &r.id));
        inb(&mut s, "from", r.from);
        for (j, step) in r.steps.iter().enumerate() {
            inb(&mut s, &format!("steps[{j}].to"), step.to);
        }
    }
    for (i, line) in raw.routes.sightlines.iter().enumerate() {
        let mut s = v.scope(&format!("routes.toml: sightlines[{i}]"));
        inb(&mut s, "from", line.from);
        inb(&mut s, "to", line.to);
    }
}

fn placement(raw: &RawLevel, bounds: &Rect, v: &mut Validator) {
    const PF: &str = "placement.toml";
    let inb = |s: &mut Scope<'_>, field: &str, p: Point| in_bounds(s, field, p, bounds);
    let p = &raw.placement;
    for (i, g) in p.guards.iter().enumerate() {
        let mut s = v.scope(&at(PF, "guards", i, &g.id));
        for (j, point) in g.points.iter().enumerate() {
            inb(&mut s, &format!("points[{j}].position"), point.position);
            s.non_negative(&format!("points[{j}].wait"), point.wait);
            if let Some(f) = point.facing {
                heading(&mut s, &format!("points[{j}].facing"), f);
            }
        }
        if let Some(alarm) = &g.on_alarm {
            inb(&mut s, "on_alarm.goto", alarm.goto);
            heading(&mut s, "on_alarm.face", alarm.face);
        }
    }
    for (i, b) in p.bells.iter().enumerate() {
        let mut s = v.scope(&at(PF, "bells", i, &b.id));
        inb(&mut s, "position", b.position);
        for (j, r) in b.reinforcements.iter().enumerate() {
            inb(&mut s, &format!("reinforcements[{j}].spawn"), r.spawn);
        }
    }
    for (i, sp) in p.search_points.iter().enumerate() {
        inb(
            &mut v.scope(&at(PF, "search_points", i, &sp.id)),
            "position",
            sp.position,
        );
    }
    for (i, c) in p.conversations.iter().enumerate() {
        let mut s = v.scope(&at(PF, "conversations", i, &c.id));
        inb(&mut s, "meet_point", c.meet_point);
        s.positive("hear_radius", c.hear_radius);
    }
    for (i, c) in p.checkpoints.iter().enumerate() {
        let mut s = v.scope(&at(PF, "checkpoints", i, &c.id));
        for (j, area) in c.areas.iter().enumerate() {
            boxed(&mut s, &format!("areas[{j}]"), area);
        }
    }
    for (i, item) in p.pickups.iter().enumerate() {
        inb(
            &mut v.scope(&at(PF, "pickups", i, &item.id)),
            "position",
            item.position,
        );
    }
    for (i, safe) in p.safes.iter().enumerate() {
        inb(
            &mut v.scope(&at(PF, "safes", i, &safe.id)),
            "position",
            safe.position,
        );
    }
    for (i, h) in p.hazards.iter().enumerate() {
        let mut s = v.scope(&at(PF, "hazards", i, &h.id));
        inb(&mut s, "trigger.position", h.trigger.position);
        boxed(&mut s, "impact_area", &h.impact_area);
        for (j, stage) in h.stages.iter().enumerate() {
            s.non_negative(&format!("stages[{j}].duration"), stage.duration);
        }
    }
    for (i, m) in p.masking_sources.iter().enumerate() {
        inb(
            &mut v.scope(&at(PF, "masking_sources", i, &m.id)),
            "position",
            m.position,
        );
    }
    for (i, h) in p.hide_spots.iter().enumerate() {
        boxed(
            &mut v.scope(&at(PF, "hide_spots", i, &h.id)),
            "area",
            &h.area,
        );
    }
}

/// Коробка-поле записи: `min < max` по всем осям.
fn boxed(s: &mut Scope<'_>, field: &str, b: &Aabb) {
    aabb(
        s,
        (&format!("{field}.min"), b.min),
        (&format!("{field}.max"), b.max),
    );
}

/// Точка лежит в границах уровня на плане.
fn in_bounds(s: &mut Scope<'_>, field: &str, p: Point, bounds: &Rect) {
    let [x, _, z] = p;
    let inside = (bounds.min[0]..=bounds.max[0]).contains(&x)
        && (bounds.min[1]..=bounds.max[1]).contains(&z);
    if !inside {
        s.fail(
            field,
            format!(
                "точка {p:?} вне границ уровня {:?}…{:?}",
                bounds.min, bounds.max
            ),
        );
    }
}

/// Направление не нулевое.
fn heading(s: &mut Scope<'_>, field: &str, h: Heading) {
    if !(h[0].is_finite() && h[1].is_finite() && (h[0] != 0.0 || h[1] != 0.0)) {
        s.fail(field, format!("направление {h:?} должно быть не нулевым"));
    }
}
