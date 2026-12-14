//! Тихое убийство: можно ли его выполнить прямо сейчас.

use glam::Vec3;

use crate::awareness::AwarenessState;
use crate::config::TakedownTuning;

/// Почему тихое убийство сейчас невозможно. Нужна для подсказок в интерфейсе и для отладки.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakedownBlock {
    TooFar,
    NotBehind,
    VictimAlerted,
}

impl TakedownBlock {
    pub const fn code(self) -> i64 {
        match self {
            Self::TooFar => 1,
            Self::NotBehind => 2,
            Self::VictimAlerted => 3,
        }
    }
}

/// Проверяет условия тихого убийства. `victim_forward` — куда смотрит жертва.
pub fn evaluate(
    tuning: &TakedownTuning,
    attacker: Vec3,
    victim: Vec3,
    victim_forward: Vec3,
    victim_state: AwarenessState,
) -> Result<(), TakedownBlock> {
    if attacker.distance(victim) > tuning.max_distance {
        return Err(TakedownBlock::TooFar);
    }
    if !tuning.allowed_states.contains(&victim_state) {
        return Err(TakedownBlock::VictimAlerted);
    }
    let to_attacker = flat(attacker - victim).normalize_or_zero();
    let behind = -flat(victim_forward).normalize_or_zero();
    if to_attacker == Vec3::ZERO || behind == Vec3::ZERO {
        return Err(TakedownBlock::NotBehind);
    }
    let angle = behind.angle_between(to_attacker).to_degrees();
    if angle > tuning.behind_half_angle_deg {
        return Err(TakedownBlock::NotBehind);
    }
    Ok(())
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use AwarenessState::*;

    fn tuning() -> TakedownTuning {
        TakedownTuning {
            max_distance: 1.8,
            behind_half_angle_deg: 70.0,
            duration: 1.0,
            allowed_states: vec![Unaware, Suspicious],
        }
    }

    const VICTIM: Vec3 = Vec3::ZERO;
    const FACING: Vec3 = Vec3::NEG_Z;

    #[test]
    fn allowed_from_behind_when_unaware() {
        assert_eq!(
            evaluate(&tuning(), Vec3::new(0.0, 0.0, 1.2), VICTIM, FACING, Unaware),
            Ok(())
        );
    }

    #[test]
    fn blocked_from_front() {
        let r = evaluate(
            &tuning(),
            Vec3::new(0.0, 0.0, -1.2),
            VICTIM,
            FACING,
            Unaware,
        );
        assert_eq!(r, Err(TakedownBlock::NotBehind));
    }

    #[test]
    fn blocked_when_too_far() {
        let r = evaluate(&tuning(), Vec3::new(0.0, 0.0, 3.0), VICTIM, FACING, Unaware);
        assert_eq!(r, Err(TakedownBlock::TooFar));
    }

    #[test]
    fn blocked_when_victim_is_alerted() {
        let r = evaluate(&tuning(), Vec3::new(0.0, 0.0, 1.2), VICTIM, FACING, Alerted);
        assert_eq!(r, Err(TakedownBlock::VictimAlerted));
    }
}
