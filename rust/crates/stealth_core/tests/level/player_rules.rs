//! Правила игрока из настроек (ADR-0001 §4): числа берутся из `game/data/tuning/`, не из кода.

use stealth_core::level::EntranceKind;

use crate::support::{assert_problem, assert_valid, building, minimal, tuning};

/// Наименьший проём, в который пролезает присевшее тело, как его считает ядро (Р52): по ширине —
/// диаметр тела с запасом минус зазор касания, по высоте — рост в приседе с `mantle.clearance` и
/// подъёмом ступней на `ledge.surface_skin`. При поставляемых настройках ≈ 0,88 × 1,28 м.
fn minimum_opening() -> [f32; 2] {
    let t = tuning();
    let skin = t.abilities.ledge.surface_skin;
    [
        2.0 * t.player.body.radius + t.abilities.mantle.opening_width_margin - skin,
        t.player.body.crouch_height + t.abilities.mantle.clearance + skin,
    ]
}

#[test]
fn window_smaller_than_the_body_opening_is_refused() {
    let [w, h] = minimum_opening();
    for size in [[w - 0.01, h + 0.1], [w + 0.1, h - 0.01]] {
        let mut raw = minimal();
        building(&mut raw, "warehouse").entrances[1].size = size;
        assert_problem(&raw, &["entrances[1]", "warehouse.v2", "size", "Р52"]);
    }
}

#[test]
fn window_of_bare_body_size_is_refused_because_feet_are_lifted() {
    let mut raw = minimal();
    building(&mut raw, "warehouse").entrances[1].size = [0.9, 1.26];
    assert_problem(&raw, &["entrances[1]", "size", "Р52"]);
}

#[test]
fn crawl_smaller_than_the_body_opening_is_refused() {
    let [w, h] = minimum_opening();
    let mut raw = minimal();
    let e = &mut building(&mut raw, "warehouse").entrances[1];
    e.kind = EntranceKind::Crawl;
    e.size = [w - 0.1, h];
    assert_problem(&raw, &["entrances[1]", "size", "Р52"]);
}

#[test]
fn window_of_exactly_the_minimum_opening_passes() {
    let mut raw = minimal();
    building(&mut raw, "warehouse").entrances[1].size = minimum_opening();
    assert_valid(&raw);
}

#[test]
fn door_is_not_held_to_the_crawl_minimum() {
    let mut raw = minimal();
    building(&mut raw, "warehouse").entrances[0].size = [0.5, 1.0];
    assert_valid(&raw);
}

// TODO(М8): ждёт поля в player.toml — глубина ниши окна (Р52, «стена ≥ 0,5», ниша > 0,45 м).
#[test]
#[ignore = "ждёт поля глубины ниши окна в player.toml (Р52); число в код не вводится"]
fn window_wall_is_not_thinner_than_the_niche_depth() {
    let mut raw = minimal();
    building(&mut raw, "warehouse").shell.wall_thickness = 0.1;
    assert_problem(
        &raw,
        &["buildings/warehouse.toml", "wall_thickness", "warehouse.v2"],
    );
}

// TODO(М8): ждёт поля в player.toml — коридор высоты подоконника над полом комнаты (0,6–1,5 м).
#[test]
#[ignore = "ждёт коридора высоты подоконника в player.toml; числа в код не вводятся"]
fn window_sill_is_within_the_corridor_above_the_room_floor() {
    for sill in [4.1, 5.8] {
        let mut raw = minimal();
        building(&mut raw, "warehouse").entrances[1].base[1] = sill;
        assert_problem(
            &raw,
            &["entrances[1]", "warehouse.v2", "base", "warehouse.loft"],
        );
    }
}
