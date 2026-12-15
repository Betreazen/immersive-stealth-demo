//! Слух: услышал ли слушатель шум и насколько громко.

use glam::Vec3;

use crate::config::{HearingTuning, PropagationTuning};
use crate::noise::Noise;

/// Интенсивность услышанного шума в (0, 1]: 1 у самого источника, к краю радиуса падает до нуля.
/// `None`, если шум не слышен. `occluded` сообщает движок: есть ли стена между источником и ухом.
pub fn perceived_intensity(
    propagation: &PropagationTuning,
    hearing: &HearingTuning,
    listener: Vec3,
    noise: &Noise,
    occluded: bool,
) -> Option<f32> {
    let occlusion = if occluded {
        propagation.occlusion_factor
    } else {
        1.0
    };
    let effective_radius = noise.radius * hearing.sensitivity * occlusion;
    if effective_radius <= 0.0 {
        return None;
    }
    let distance = listener.distance(noise.position);
    (distance <= effective_radius).then(|| (1.0 - distance / effective_radius).max(f32::EPSILON))
}

/// Максимальная дистанция, на которой слушатель вообще может услышать шум. Нужна движку, чтобы не
/// пускать лучи заглушения к заведомо далёким слушателям.
pub fn audible_distance(hearing: &HearingTuning, noise: &Noise) -> f32 {
    noise.radius * hearing.sensitivity
}

/// Сколько подозрения добавляет услышанный шум.
pub fn suspicion_from(hearing: &HearingTuning, intensity: f32) -> f32 {
    hearing.gain * intensity
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::NoiseMeaning;

    const PROP: PropagationTuning = PropagationTuning {
        occlusion_factor: 0.5,
    };
    const EAR: HearingTuning = HearingTuning {
        sensitivity: 1.0,
        gain: 0.6,
        minor_cap: 0.6,
        refocus_interval: 1.5,
        minor_search_extension: 5.0,
    };

    fn noise(radius: f32) -> Noise {
        Noise {
            position: Vec3::ZERO,
            radius,
            meaning: NoiseMeaning::Suspicious {
                threat: crate::noise::NoiseThreat::Major,
            },
        }
    }

    #[test]
    fn hears_inside_radius_with_falloff() {
        let near = perceived_intensity(&PROP, &EAR, Vec3::new(1.0, 0.0, 0.0), &noise(10.0), false);
        let far = perceived_intensity(&PROP, &EAR, Vec3::new(9.0, 0.0, 0.0), &noise(10.0), false);
        assert!(near.unwrap() > far.unwrap());
    }

    #[test]
    fn does_not_hear_outside_radius() {
        assert!(
            perceived_intensity(&PROP, &EAR, Vec3::new(11.0, 0.0, 0.0), &noise(10.0), false)
                .is_none()
        );
    }

    #[test]
    fn wall_shrinks_radius() {
        let at = Vec3::new(6.0, 0.0, 0.0);
        assert!(perceived_intensity(&PROP, &EAR, at, &noise(10.0), false).is_some());
        assert!(perceived_intensity(&PROP, &EAR, at, &noise(10.0), true).is_none());
    }

    #[test]
    fn silent_noise_is_never_heard() {
        assert!(perceived_intensity(&PROP, &EAR, Vec3::ZERO, &noise(0.0), false).is_none());
    }
}
