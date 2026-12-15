//! Общие службы ядра: ГСЧ, планировщик, помощники тестов (ADR-0005).

pub mod rng;
pub mod scheduler;
#[cfg(test)]
pub(crate) mod test_support;
