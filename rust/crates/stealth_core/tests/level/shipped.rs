//! Поставляемые уровни: каждая папка `game/data/levels/*/` проходит загрузку и проверку на
//! поставляемых настройках. Сломанные данные уровня ловятся в CI, как и сломанные настройки.

use stealth_core::ConfigError;
use stealth_core::level::LevelData;

use crate::support::{game_data_dir, tuning};

#[test]
fn every_shipped_level_loads() {
    let tuning = tuning();
    let levels = game_data_dir().join("levels");
    let mut dirs: Vec<_> = std::fs::read_dir(&levels)
        .unwrap_or_else(|e| panic!("{} не читается: {e}", levels.display()))
        .map(|entry| entry.expect("запись папки читается").path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty(), "в {} нет уровней", levels.display());

    let failures: Vec<String> = dirs
        .iter()
        .filter_map(|dir| {
            let errors = match LevelData::load(dir, &tuning) {
                Ok(_) => return None,
                Err(ConfigError::Invalid(list)) => list,
                Err(other) => vec![other.to_string()],
            };
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            Some(format!("{name}:\n  - {}", errors.join("\n  - ")))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "уровни не прошли проверку:\n{}",
        failures.join("\n")
    );
}
