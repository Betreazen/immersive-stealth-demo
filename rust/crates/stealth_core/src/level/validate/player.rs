//! Правила игрока из настроек (ADR-0001 §4): проверка данных уровня и настроек вместе. Числа — только
//! из `GameTuning`.

use super::{at, building_file};
use crate::config::{GameTuning, Validator};
use crate::level::schema::{EntranceKind, RawLevel};
use crate::traversal::{BodyShape, TraversalRules};

pub(super) fn check(raw: &RawLevel, tuning: &GameTuning, v: &mut Validator) {
    let [min_width, min_height] = minimum_opening(tuning);
    for b in &raw.buildings {
        let file = building_file(&b.id);
        for (i, e) in b.entrances.iter().enumerate() {
            if !matches!(e.kind, EntranceKind::Window | EntranceKind::Crawl) {
                continue;
            }
            let [w, h] = e.size;
            if w < min_width || h < min_height {
                v.scope(&at(&file, "entrances", i, &e.id)).fail(
                    "size",
                    format!(
                        "проём {w:.2} × {h:.2} меньше наименьшего проёма тела {min_width:.2} × \
                         {min_height:.2} (Р52)"
                    ),
                );
            }
        }
        // TODO(М8): ждёт поля в player.toml — глубина ниши окна: у здания с окнами-входами
        // `shell.wall_thickness` не меньше её (Р52).
        // TODO(М8): ждёт поля в player.toml — коридор высоты подоконника: низ окна-входа выше
        // `floor_y` комнаты `leads_to` на величину из коридора (сейчас в документах 0,6–1,5 м).
    }
}

/// Наименьший проём `[ширина, высота]`, в который пролезает присевшее тело, — тем же расчётом,
/// что у перемещений ядра ([`TraversalRules::opening_body`], Р52), с теми же поправками, что в
/// проверке стойки ядра: по ширине допускается один зазор `ledge.surface_skin` (касание косяков —
/// не пересечение), а по высоте он добавляется, потому что ядро поднимает ступни на него перед
/// проверкой места. При поставляемых настройках — 0,88 × 1,28 м.
fn minimum_opening(tuning: &GameTuning) -> [f32; 2] {
    let body = &tuning.player.body;
    let rules = TraversalRules {
        blink: &tuning.abilities.blink,
        ledge: &tuning.abilities.ledge,
        mantle: &tuning.abilities.mantle,
        body: BodyShape {
            radius: body.radius,
            height: body.stand_height,
        },
        crouch_height: body.crouch_height,
    };
    let opening = rules.opening_body();
    let skin = tuning.abilities.ledge.surface_skin;
    [2.0 * opening.radius - skin, opening.height + skin]
}
