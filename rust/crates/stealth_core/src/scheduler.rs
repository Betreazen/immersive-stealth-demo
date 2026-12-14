//! Бюджет восприятия: какие наблюдатели обновляются на этом кадре.
//!
//! Охраннику не нужно «смотреть» 60 раз в секунду. Планировщик распределяет обновления по кадрам по
//! кругу так, чтобы каждый наблюдатель обновлялся примерно `sensor_update_hz` раз в секунду, но не
//! больше `max_sensor_updates_per_tick` за кадр. Нагрузка ровная и не зависит от частоты кадров.

use crate::config::PerceptionBudget;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoundRobinScheduler {
    cursor: usize,
    credit: f32,
}

impl RoundRobinScheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Индексы наблюдателей для обновления на этом кадре.
    pub fn plan(&mut self, budget: &PerceptionBudget, count: usize, dt: f32) -> Vec<usize> {
        if count == 0 {
            self.cursor = 0;
            self.credit = 0.0;
            return Vec::new();
        }
        let count_f = count as f32;
        self.credit = (self.credit + count_f * budget.sensor_update_hz * dt).min(count_f);
        let allowed = (budget.max_sensor_updates_per_tick as usize).min(count);
        let n = (self.credit.floor() as usize).min(allowed);
        self.credit -= n as f32;

        let start = self.cursor % count;
        self.cursor = (start + n) % count;
        (0..n).map(|i| (start + i) % count).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(hz: f32, max: u32) -> PerceptionBudget {
        PerceptionBudget {
            sensor_update_hz: hz,
            max_sensor_updates_per_tick: max,
        }
    }

    #[test]
    fn each_sensor_updates_at_target_rate() {
        let mut s = RoundRobinScheduler::new();
        let mut counts = [0usize; 5];
        for _ in 0..60 {
            for i in s.plan(&budget(10.0, 100), 5, 1.0 / 60.0) {
                counts[i] += 1;
            }
        }
        for c in counts {
            assert!(
                (9..=11).contains(&c),
                "за секунду ~10 обновлений, получили {c}"
            );
        }
    }

    #[test]
    fn respects_per_tick_cap() {
        let mut s = RoundRobinScheduler::new();
        let planned = s.plan(&budget(1000.0, 3), 50, 1.0);
        assert_eq!(planned.len(), 3);
    }

    #[test]
    fn empty_world_plans_nothing() {
        let mut s = RoundRobinScheduler::new();
        assert!(s.plan(&budget(10.0, 4), 0, 1.0).is_empty());
    }
}
