//! Эталон текстов ошибок настроек (М9а).
//!
//! Каждый случай портит одну строку поставляемого TOML (в памяти) и сверяет полный текст ошибки с
//! константой, снятой на коде до разбиения `config.rs` на модули доменов. Тексты — часть интерфейса
//! для геймдизайнера: перенос кода и замена ручных проверок помощниками `Scope` их не меняют.

use crate::config::GameTuning;
use crate::error::ConfigError;
use crate::test_support::{shipped_tuning_dir, tuning};

/// Одна порча: в файле домена `domain` первое вхождение `from` заменяется на `to`.
struct Case {
    name: &'static str,
    domain: &'static str,
    from: &'static str,
    to: &'static str,
    expected: &'static str,
}

const fn case(
    name: &'static str,
    domain: &'static str,
    from: &'static str,
    to: &'static str,
    expected: &'static str,
) -> Case {
    Case {
        name,
        domain,
        from,
        to,
        expected,
    }
}

fn read_shipped(domain: &str) -> String {
    std::fs::read_to_string(shipped_tuning_dir().join(format!("{domain}.toml"))).unwrap()
}

/// Текст ошибки загрузки, если в домене `domain` заменить `from` на `to`.
fn error_text(domain: &str, from: &str, to: &str) -> String {
    let result = GameTuning::load_with(|d| {
        let text = read_shipped(d);
        if d != domain {
            return Ok(text);
        }
        assert!(text.contains(from), "в {domain}.toml нет «{from}»");
        Ok(text.replacen(from, to, 1))
    });
    match result {
        Ok(_) => panic!("{domain}: «{from}» → «{to}»: ожидалась ошибка"),
        Err(e) => e.to_string(),
    }
}

/// Ошибки разбора: неизвестное поле, нет поля, не число, неизвестное значение перечисления.
const PARSE: &[Case] = &[
    case(
        "неизвестное поле",
        "simulation",
        "max_sensor_updates_per_tick = 8",
        "max_sensor_updates_per_tick = 8\nsensor_upadte_hz = 3.0",
        "ошибка в файле настроек «simulation»: TOML parse error at line 6, column 1\n  |\n6 | sensor_upadte_hz = 3.0     # потолок обновлений за один физический кадр\n  | ^^^^^^^^^^^^^^^^\nunknown field `sensor_upadte_hz`, expected `sensor_update_hz` or `max_sensor_updates_per_tick`\n",
    ),
    case(
        "нет поля",
        "player",
        "\nwalk_speed = 4.0",
        "\n",
        "ошибка в файле настроек «player»: TOML parse error at line 12, column 1\n   |\n12 | [locomotion]\n   | ^^^^^^^^^^^^\nmissing field `walk_speed`\n",
    ),
    case(
        "не число",
        "player",
        "\nwalk_speed = 4.0",
        "\nwalk_speed = \"быстро\"",
        "ошибка в файле настроек «player»: TOML parse error at line 15, column 14\n   |\n15 | walk_speed = \"быстро\"              # обычный ход: режим по умолчанию, без кнопок\n   |              ^^^^^^^^^^^^^^\ninvalid type: string \"быстро\", expected f32\n",
    ),
    case(
        "дробное вместо целого",
        "simulation",
        "max_sensor_updates_per_tick = 8",
        "max_sensor_updates_per_tick = 8.5",
        "ошибка в файле настроек «simulation»: TOML parse error at line 5, column 31\n  |\n5 | max_sensor_updates_per_tick = 8.5     # потолок обновлений за один физический кадр\n  |                               ^^^\ninvalid type: floating point `8.5`, expected u32\n",
    ),
    case(
        "неизвестный класс угрозы",
        "noise",
        "footstep = \"minor\"",
        "footstep = \"tiny\"",
        "ошибка в файле настроек «noise»: TOML parse error at line 38, column 12\n   |\n38 | footstep = \"tiny\"\n   |            ^^^^^^\nunknown variant `tiny`, expected `minor` or `major`\n",
    ),
];

/// Ошибки проверки диапазонов внутри домена.
const RANGES: &[Case] = &[
    case(
        "positive",
        "simulation",
        "sensor_update_hz = 12.0",
        "sensor_update_hz = 0.0",
        "недопустимые настройки:\n  - simulation.perception.sensor_update_hz: должно быть > 0, сейчас 0",
    ),
    case(
        "non_negative",
        "player",
        "coyote_time = 0.12",
        "coyote_time = -0.1",
        "недопустимые настройки:\n  - player.locomotion.coyote_time: должно быть ≥ 0, сейчас -0.1",
    ),
    case(
        "unit",
        "noise",
        "occlusion_factor = 0.45",
        "occlusion_factor = 1.5",
        "недопустимые настройки:\n  - noise.propagation.occlusion_factor: должно быть в [0, 1], сейчас 1.5",
    ),
    case(
        "open_unit",
        "player",
        "landing_brake = 0.4",
        "landing_brake = 1.0",
        "недопустимые настройки:\n  - player.locomotion.landing_brake: должно быть в (0, 1), сейчас 1",
    ),
    case(
        "angle",
        "player",
        "fov_deg = 85.0",
        "fov_deg = 400.0",
        "недопустимые настройки:\n  - player.camera.fov_deg: угол должен быть в (0, 179]°, сейчас 400",
    ),
    case(
        "less",
        "player",
        "ground_accel_rate = 10.0",
        "ground_accel_rate = 8.0",
        "недопустимые настройки:\n  - player.locomotion.ground_accel_rate: должно быть > ground_friction (8 ≥ 8)",
    ),
    case(
        "ordered",
        "abilities",
        "max_rise = 5.0",
        "max_rise = 0.5",
        "недопустимые настройки:\n  - abilities.blink.max_rise: должно быть ≥ max_air_rise (1 > 0.5)",
    ),
    case(
        "угол в [0, 180]",
        "player",
        "max_steer_deg = 45.0",
        "max_steer_deg = 200.0",
        "недопустимые настройки:\n  - player.slide.max_steer_deg: должно быть в [0, 180]°, сейчас 200",
    ),
    case(
        "множитель в (0, 1]",
        "player",
        "\nwalk_side = 0.7",
        "\nwalk_side = 1.5",
        "недопустимые настройки:\n  - player.direction.walk_side: должно быть в (0, 1], сейчас 1.5",
    ),
    case(
        "конечное число",
        "player",
        "crouch_fov_add_deg = -2.0",
        "crouch_fov_add_deg = nan",
        "недопустимые настройки:\n  - player.view.crouch_fov_add_deg: должно быть конечным числом",
    ),
    case(
        "степень рывка ≥ 1",
        "abilities",
        "travel_ease_power = 3.0",
        "travel_ease_power = 0.5",
        "недопустимые настройки:\n  - abilities.blink.travel_ease_power: должно быть ≥ 1, сейчас 0.5",
    ),
    case(
        "степень рывка не NaN",
        "abilities",
        "travel_ease_power = 3.0",
        "travel_ease_power = nan",
        "недопустимые настройки:\n  - abilities.blink.travel_ease_power: должно быть ≥ 1, сейчас NaN",
    ),
    case(
        "степень подъёма ≥ 1",
        "abilities",
        "rise_ease_power = 2.5",
        "rise_ease_power = 0.5",
        "недопустимые настройки:\n  - abilities.mantle.rise_ease_power: должно быть ≥ 1, сейчас 0.5",
    ),
    case(
        "степень подтягивания ≥ 1",
        "abilities",
        "snap_ease_power = 2.0",
        "snap_ease_power = 0.5",
        "недопустимые настройки:\n  - abilities.takedown.snap_ease_power: должно быть ≥ 1, сейчас 0.5",
    ),
    case(
        "замедление проёма ≥ 1",
        "abilities",
        "low_opening_duration_scale = 1.5",
        "low_opening_duration_scale = 0.5",
        "недопустимые настройки:\n  - abilities.mantle.low_opening_duration_scale: должно быть ≥ 1, сейчас 0.5",
    ),
    case(
        "замедление проёма конечно",
        "abilities",
        "low_opening_duration_scale = 1.5",
        "low_opening_duration_scale = inf",
        "недопустимые настройки:\n  - abilities.mantle.low_opening_duration_scale: должно быть ≥ 1, сейчас inf",
    ),
    case(
        "допуск высоты против зазора",
        "abilities",
        "height_tolerance = 0.005",
        "height_tolerance = 0.02",
        "недопустимые настройки:\n  - abilities.mantle.height_tolerance: должно быть < ledge.surface_skin (0.02 ≥ 0.02)",
    ),
    case(
        "пустой список состояний",
        "abilities",
        "allowed_states = [\"unaware\", \"suspicious\"]",
        "allowed_states = []",
        "недопустимые настройки:\n  - abilities.takedown.allowed_states: список пуст: тихое убийство станет невозможным",
    ),
    case(
        "целое ≥ 1",
        "simulation",
        "max_sensor_updates_per_tick = 8",
        "max_sensor_updates_per_tick = 0",
        "недопустимые настройки:\n  - simulation.perception.max_sensor_updates_per_tick: должно быть ≥ 1",
    ),
    case(
        "нет точек цели",
        "perception",
        "samples = { Torso = 1.0 }",
        "samples = {}",
        "недопустимые настройки:\n  - perception.targets.body.samples: нужна хотя бы одна точка",
    ),
    case(
        "вес точки цели",
        "perception",
        "samples = { Torso = 1.0 }",
        "samples = { Torso = 0.0 }",
        "недопустимые настройки:\n  - perception.targets.body.samples.Torso: должно быть > 0, сейчас 0",
    ),
    case(
        "нет радиуса события",
        "noise",
        "shout = 28.0",
        "",
        "недопустимые настройки:\n  - noise.events: нет радиуса для события «shout»",
    ),
    case(
        "нет класса угрозы",
        "noise",
        "footstep = \"minor\"",
        "",
        "недопустимые настройки:\n  - noise.threat: нет класса угрозы для шума «footstep»",
    ),
    case(
        "неизвестный шум",
        "noise",
        "body_fall = \"major\"",
        "body_fal = \"major\"",
        "недопустимые настройки:\n  - noise.threat: нет класса угрозы для шума «body_fall»\n  - noise.threat: неизвестный шум «body_fal»",
    ),
    case(
        "минорный потолок ниже тревоги",
        "perception",
        "minor_cap = 0.6 ",
        "minor_cap = 1.0 ",
        "недопустимые настройки:\n  - perception.profiles.guard.hearing.awareness.alert_threshold: должно быть > minor_cap (1 ≥ 1)",
    ),
];

/// Ошибки связей между доменами и ссылок на профили.
const LINKS: &[Case] = &[
    case(
        "ступень ниже уступа",
        "player",
        "max_height = 0.5 ",
        "max_height = 0.6 ",
        "недопустимые настройки:\n  - player.steps.snap_down: должно быть ≥ max_height (0.6 > 0.55)\n  - player.steps.abilities.mantle.min_height: должно быть > max_height (0.6 ≥ 0.55)",
    ),
    case(
        "прыжок без шума приземления",
        "noise",
        "min_fall_height = 2.5",
        "min_fall_height = 1.5",
        "недопустимые настройки:\n  - noise.landing.min_fall_height: должно быть > player.locomotion.jump_apex (1.9763333 ≥ 1.5)",
    ),
    case(
        "перемахивание рывком",
        "abilities",
        "vault_min_speed = 5.0",
        "vault_min_speed = 9.0",
        "недопустимые настройки:\n  - abilities.mantle.player.locomotion.run_speed: должно быть ≥ vault_min_speed (9 > 6.6)",
    ),
    case(
        "перемахивание не ходом",
        "abilities",
        "vault_min_speed = 5.0",
        "vault_min_speed = 3.0",
        "недопустимые настройки:\n  - abilities.mantle.vault_min_speed: должно быть > player.locomotion.walk_speed (4 ≥ 3)",
    ),
    case(
        "поза убийства против капсул",
        "abilities",
        "pose_distance = 0.9",
        "pose_distance = 0.5",
        "недопустимые настройки:\n  - abilities.takedown.pose_distance: должно быть ≥ 2·player.body.radius + abilities.ledge.surface_skin (0.82 > 0.5)",
    ),
    case(
        "нет профиля восприятия",
        "guards",
        "perception = \"guard\"",
        "perception = \"ghost\"",
        "недопустимые настройки:\n  - guards.archetypes.guard.perception: нет профиля восприятия «ghost»",
    ),
    case(
        "нет профиля поведения",
        "guards",
        "behaviour = \"guard\"",
        "behaviour = \"ghost\"",
        "недопустимые настройки:\n  - guards.archetypes.guard.behaviour: нет профиля поведения «ghost»",
    ),
];

fn check(cases: &[Case]) {
    let mismatches: Vec<String> = cases
        .iter()
        .filter_map(|c| {
            let actual = error_text(c.domain, c.from, c.to);
            (actual != c.expected).then(|| format!("{}: {actual:?}", c.name))
        })
        .collect();
    assert!(
        mismatches.is_empty(),
        "тексты ошибок изменились:\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn parse_error_texts_are_stable() {
    check(PARSE);
}

#[test]
fn range_error_texts_are_stable() {
    check(RANGES);
}

#[test]
fn link_error_texts_are_stable() {
    check(LINKS);
}

#[test]
fn unknown_id_and_read_error_texts_are_stable() {
    let t = tuning();
    let texts = [
        t.archetype("ghost").unwrap_err().to_string(),
        t.perception_profile("ghost").unwrap_err().to_string(),
        t.behaviour_profile("ghost").unwrap_err().to_string(),
        t.target_profile("ghost").unwrap_err().to_string(),
    ];
    assert_eq!(
        texts,
        [
            "неизвестный архетип охранника: «ghost»",
            "неизвестный профиль восприятия: «ghost»",
            "неизвестный профиль поведения: «ghost»",
            "неизвестный профиль цели восприятия: «ghost»",
        ]
    );

    let read = GameTuning::load_with(|d| {
        if d == "noise" {
            Err("нет файла".to_owned())
        } else {
            Ok(read_shipped(d))
        }
    });
    assert!(matches!(read, Err(ConfigError::Read { .. })));
    assert_eq!(
        read.unwrap_err().to_string(),
        "не удалось прочитать настройки «noise»: нет файла"
    );
}
