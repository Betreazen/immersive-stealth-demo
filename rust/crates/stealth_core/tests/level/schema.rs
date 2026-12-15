//! Схема: чтение папки, строгий разбор.

use stealth_core::ConfigError;
use stealth_core::level::{self, LevelData};

use crate::support::{assert_valid, copy_fixture, edit, fixture_dir, minimal, tuning};

#[test]
fn minimal_fixture_loads_without_errors() {
    let raw = minimal();
    assert_eq!(raw.level.id, "minimal");
    assert_eq!(raw.buildings.len(), 1);
    assert_eq!(raw.buildings[0].levels.len(), 2);
    assert_eq!(raw.placement.guards.len(), 1);
    assert_eq!(raw.routes.routes.len(), 1);
    assert_eq!(raw.routes.sightlines.len(), 1);
    assert_valid(&raw);
    let data = LevelData::load(&fixture_dir("minimal"), &tuning())
        .unwrap_or_else(|e| panic!("уровень не загрузился: {e}"));
    assert_eq!(data.raw().level.id, "minimal");
}

/// Ошибки разбора: одна строка на файл, с именем файла.
fn read_errors(dir: &std::path::Path) -> Vec<String> {
    match level::load_dir(dir) {
        Err(ConfigError::Invalid(list)) => list,
        Ok(_) => panic!("испорченные данные прочитались"),
        Err(other) => panic!("ожидался список ошибок, а пришло: {other}"),
    }
}

#[test]
fn unknown_field_is_an_error_with_file_and_field() {
    let dir = copy_fixture("minimal");
    edit(&dir, "buildings/warehouse.toml", |t| {
        t.replace("level = 2\nside = \"north\"", "level = 2\nsid = \"north\"")
    });
    let errors = read_errors(&dir);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert!(
        errors[0].starts_with("buildings/warehouse.toml: "),
        "{errors:#?}"
    );
    assert!(errors[0].contains("sid"), "{errors:#?}");
}

#[test]
fn missing_required_field_is_an_error_with_file_and_field() {
    let dir = copy_fixture("minimal");
    edit(&dir, "placement.toml", |t| {
        t.replace("kind = \"post\"\n", "")
    });
    let errors = read_errors(&dir);
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with("placement.toml: ") && e.contains("kind")),
        "{errors:#?}"
    );
}

#[test]
fn errors_of_all_files_are_collected_in_one_list() {
    let dir = copy_fixture("minimal");
    edit(&dir, "lights.toml", |t| t.replace("preset", "presett"));
    edit(&dir, "routes.toml", |t| t.replace("visible", "visibl"));
    let errors = read_errors(&dir);
    assert_eq!(errors.len(), 2, "{errors:#?}");
    assert!(errors.iter().any(|e| e.starts_with("lights.toml: ")));
    assert!(errors.iter().any(|e| e.starts_with("routes.toml: ")));
}

#[test]
fn missing_file_is_an_error_with_its_name() {
    let dir = copy_fixture("minimal");
    std::fs::remove_file(dir.join("metrics.toml")).expect("файл удаляется");
    let errors = read_errors(&dir);
    assert!(
        errors.iter().any(|e| e.starts_with("metrics.toml: ")),
        "{errors:#?}"
    );
}

#[test]
fn building_file_name_matches_its_id() {
    let dir = copy_fixture("minimal");
    std::fs::rename(
        dir.join("buildings/warehouse.toml"),
        dir.join("buildings/store.toml"),
    )
    .expect("файл переименовывается");
    let errors = read_errors(&dir);
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with("buildings/store.toml: ") && e.contains("warehouse")),
        "{errors:#?}"
    );
}

#[test]
fn buildings_are_read_in_file_name_order() {
    let dir = copy_fixture("minimal");
    let text = std::fs::read_to_string(dir.join("buildings/warehouse.toml")).expect("читается");
    std::fs::write(
        dir.join("buildings/a_shed.toml"),
        text.replace("warehouse", "a_shed"),
    )
    .expect("пишется");
    let raw = level::load_dir(&dir).unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<_> = raw.buildings.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["a_shed", "warehouse"]);
}

/// Тексты всех файлов фикстуры: ключ — путь от папки уровня через `/`.
fn fixture_sources() -> std::collections::BTreeMap<String, String> {
    let dir = fixture_dir("minimal");
    let mut files = std::collections::BTreeMap::new();
    for name in [
        "level.toml",
        "outdoor.toml",
        "lights.toml",
        "placement.toml",
        "routes.toml",
        "mission.toml",
        "metrics.toml",
        "buildings/warehouse.toml",
    ] {
        let text = std::fs::read_to_string(dir.join(name)).expect("файл фикстуры читается");
        files.insert(name.to_owned(), text);
    }
    files
}

#[test]
fn level_loads_from_file_texts_as_from_disk() {
    let from_texts = LevelData::from_sources(&fixture_sources(), &tuning())
        .unwrap_or_else(|e| panic!("уровень не загрузился из текстов: {e}"));
    let from_disk = LevelData::load(&fixture_dir("minimal"), &tuning())
        .unwrap_or_else(|e| panic!("уровень не загрузился с диска: {e}"));
    assert_eq!(from_texts, from_disk);
}

#[test]
fn missing_and_unknown_file_texts_are_errors() {
    let mut files = fixture_sources();
    files.remove("routes.toml");
    files.insert("notes.toml".into(), String::new());
    let errors = match LevelData::from_sources(&files, &tuning()) {
        Err(ConfigError::Invalid(list)) => list,
        Ok(_) => panic!("неполный набор файлов загрузился"),
        Err(other) => panic!("ожидался список ошибок, а пришло: {other}"),
    };
    assert!(
        errors.iter().any(|e| e.starts_with("routes.toml: ")),
        "{errors:#?}"
    );
    assert!(
        errors.iter().any(|e| e.starts_with("notes.toml: ")),
        "{errors:#?}"
    );
}

#[test]
fn building_texts_are_taken_in_name_order() {
    let mut files = fixture_sources();
    let text = files["buildings/warehouse.toml"].replace("warehouse", "a_shed");
    files.insert("buildings/a_shed.toml".into(), text);
    let raw = level::load_sources(&files).unwrap_or_else(|e| panic!("{e}"));
    let ids: Vec<_> = raw.buildings.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["a_shed", "warehouse"]);
}
