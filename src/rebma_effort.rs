const MAX_ENERGY: f32 = 0.3;
const DRAIN_PER_SECOND: f32 = 0.3;
const RECOVERY_PER_SECOND: f32 = 0.2;
pub const RESISTED_SPEED: f32 = 0.35;

#[derive(Clone, Copy)]
pub struct EnergyReading {
    pub fraction: f32,
    pub active: bool,
}

/// Энергия расходуется только при движении с усилием в сопротивлении.
pub struct Effort {
    energy: f32,
    requested: bool,
    blocked_until_release: bool,
    active: bool,
}

impl Effort {
    pub fn new() -> Self {
        Self {
            energy: MAX_ENERGY,
            requested: false,
            blocked_until_release: false,
            active: false,
        }
    }

    pub fn sample(&mut self, allowed: bool, held: bool) {
        if !allowed {
            self.blocked_until_release = held;
            self.requested = false;
            self.active = false;
        } else {
            if !held {
                self.blocked_until_release = false;
            }
            self.requested = held && !self.blocked_until_release;
        }
    }

    pub fn tick(&mut self, resistance: bool, moving: bool, dt: f32) -> f32 {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.active = resistance && moving && self.requested && self.energy > 0.0;
        if self.active {
            self.energy = (self.energy - DRAIN_PER_SECOND * dt).max(0.0);
            self.active = self.energy > 0.0;
        } else if !resistance {
            self.energy = (self.energy + RECOVERY_PER_SECOND * dt).min(MAX_ENERGY);
        }
        if resistance && !self.active {
            RESISTED_SPEED
        } else {
            1.0
        }
    }

    pub fn reading(&self) -> EnergyReading {
        EnergyReading {
            fraction: self.energy / MAX_ENERGY,
            active: self.active,
        }
    }

    pub fn reset(&mut self) {
        self.blocked_until_release |= self.requested;
        self.requested = false;
        self.active = false;
        self.energy = MAX_ENERGY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_drains_only_for_movement_with_effort_and_recovers_only_outside() {
        let mut effort = Effort::new();
        effort.sample(true, true);
        assert_eq!(effort.tick(true, false, 1.0), RESISTED_SPEED);
        assert_eq!(effort.reading().fraction, 1.0);
        assert_eq!(effort.tick(true, true, 0.25), 1.0);
        assert!((effort.reading().fraction - 0.75).abs() < 0.0001);
        effort.sample(true, false);
        effort.tick(true, true, 1.0);
        assert!((effort.reading().fraction - 0.75).abs() < 0.0001);
        effort.tick(false, false, 0.15);
        assert!((effort.reading().fraction - 0.85).abs() < 0.0001);
    }

    #[test]
    fn depletion_disables_boost_without_negative_energy_or_automatic_failure() {
        let mut effort = Effort::new();
        effort.sample(true, true);
        assert_eq!(effort.tick(true, true, 4.0), RESISTED_SPEED);
        assert_eq!(effort.reading().fraction, 0.0);
        assert!(!effort.reading().active);
        assert_eq!(effort.tick(true, true, 10.0), RESISTED_SPEED);
        effort.tick(false, false, 2.0);
        assert_eq!(effort.tick(true, true, 0.1), 1.0);
    }

    #[test]
    fn pause_and_recovery_require_releasing_an_old_held_key() {
        let mut effort = Effort::new();
        effort.sample(true, true);
        effort.tick(true, true, 0.25);
        let energy = effort.reading().fraction;
        effort.sample(false, true);
        assert_eq!(effort.reading().fraction, energy);
        effort.sample(true, true);
        assert_eq!(effort.tick(true, true, 0.1), RESISTED_SPEED);
        effort.sample(true, false);
        effort.sample(true, true);
        assert_eq!(effort.tick(true, true, 0.1), 1.0);
        effort.reset();
        assert_eq!(effort.reading().fraction, 1.0);
        effort.sample(true, true);
        assert_eq!(effort.tick(true, true, 0.1), RESISTED_SPEED);
        effort.sample(true, false);
        effort.sample(true, true);
        assert_eq!(effort.tick(true, true, 0.1), 1.0);
    }

    #[test]
    fn elapsed_time_is_independent_of_update_rate() {
        for fps in [30, 60, 144] {
            let mut effort = Effort::new();
            effort.sample(true, true);
            for _ in 0..fps / 2 {
                effort.tick(true, true, 1.0 / fps as f32);
            }
            assert!((effort.reading().fraction - 0.5).abs() < 0.0001);
            let before = effort.reading().fraction;
            effort.tick(true, true, f32::NAN);
            assert_eq!(effort.reading().fraction, before);
        }
    }
}
