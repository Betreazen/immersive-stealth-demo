//! Ошибки ядра.

use thiserror::Error;

pub type ConfigResult<T> = Result<T, ConfigError>;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    #[error("не удалось прочитать настройки «{domain}»: {reason}")]
    Read { domain: String, reason: String },

    #[error("ошибка в файле настроек «{domain}»: {reason}")]
    Parse { domain: String, reason: String },

    #[error("недопустимые настройки:\n  - {}", .0.join("\n  - "))]
    Invalid(Vec<String>),

    #[error("неизвестный {kind}: «{id}»")]
    UnknownId { kind: &'static str, id: String },
}
