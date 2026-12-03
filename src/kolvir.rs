use bfge::math::Vec3;

use crate::{
    collision,
    kolvir_level::{self, CRUMBLING_WARNING_SECONDS},
    world::Aabb,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPhase {
    Intact,
    Warning,
    Broken,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KolvirTick {
    pub changed: bool,
    pub rock_hit: bool,
}

struct StepState {
    triggered: bool,
    remaining: f32,
}

/// Разрушающиеся ступени и движущийся камень Колвира.
pub struct KolvirState {
    steps: Vec<StepState>,
    rock_position: Vec3,
    rock_direction: f32,
}

impl KolvirState {
    pub fn new() -> Self {
        Self {
            steps: kolvir_level::crumbling_steps()
                .iter()
                .map(|_| StepState {
                    triggered: false,
                    remaining: 0.0,
                })
                .collect(),
            rock_position: kolvir_level::ROCK_START,
            rock_direction: 1.0,
        }
    }

    pub fn colliders(&self) -> Vec<Aabb> {
        let mut colliders = kolvir_level::static_colliders();
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            if self.phase(index) != StepPhase::Broken {
                colliders.push(step.geometry.bounds());
            }
        }
        colliders
    }

    /// Обновляет ступени и камень. `changed` относится к столкновениям ступеней,
    /// `rock_hit` — к контакту с движущейся опасностью.
    pub fn update(&mut self, dt: f32, player_position: Vec3) -> KolvirTick {
        let mut changed = false;
        let dt = dt.max(0.0);
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let state = &mut self.steps[index];
            if !state.triggered {
                if collision::has_support(player_position, &[step.geometry.bounds()]) {
                    state.triggered = true;
                    state.remaining = CRUMBLING_WARNING_SECONDS;
                    changed = true;
                }
            } else if state.remaining > 0.0 {
                state.remaining = (state.remaining - dt).max(0.0);
                if state.remaining == 0.0 {
                    changed = true;
                }
            }
        }

        let mut z = self.rock_position.z + self.rock_direction * kolvir_level::ROCK_SPEED * dt;
        if z >= kolvir_level::ROCK_END.z {
            z = kolvir_level::ROCK_END.z;
            self.rock_direction = -1.0;
        } else if z <= kolvir_level::ROCK_START.z {
            z = kolvir_level::ROCK_START.z;
            self.rock_direction = 1.0;
        }
        self.rock_position = Vec3::new(kolvir_level::ROCK_START.x, kolvir_level::ROCK_START.y, z);

        let rock_bounds = Aabb {
            min: self.rock_position - kolvir_level::ROCK_SIZE * 0.5,
            max: self.rock_position + kolvir_level::ROCK_SIZE * 0.5,
        };
        KolvirTick {
            changed,
            rock_hit: collision::boxes_overlap(
                collision::player_bounds(player_position),
                rock_bounds,
            ),
        }
    }

    pub fn rock_position(&self) -> Vec3 {
        self.rock_position
    }

    pub fn phase(&self, index: usize) -> StepPhase {
        let Some(state) = self.steps.get(index) else {
            return StepPhase::Broken;
        };
        if !state.triggered {
            StepPhase::Intact
        } else if state.remaining > 0.0 {
            StepPhase::Warning
        } else {
            StepPhase::Broken
        }
    }

    pub fn reset(&mut self) {
        for state in &mut self.steps {
            state.triggered = false;
            state.remaining = 0.0;
        }
        self.rock_position = kolvir_level::ROCK_START;
        self.rock_direction = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kolvir_level;

    #[test]
    fn first_contact_starts_warning_and_repeated_contact_does_not_reset_it() {
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let step = step.geometry;
            let feet = step.center.with_y(step.bounds().max.y);
            let mut state = KolvirState::new();
            assert_eq!(state.phase(index), StepPhase::Intact);
            assert!(state.update(0.1, feet).changed);
            assert_eq!(state.phase(index), StepPhase::Warning);
            assert!(!state.update(0.2, Vec3::ZERO).changed);
            assert!(!state.update(0.5, feet).changed);
            assert!(state.update(CRUMBLING_WARNING_SECONDS, feet).changed);
            assert_eq!(state.phase(index), StepPhase::Broken);
            assert!(
                !state.colliders().iter().any(
                    |bounds| bounds.min == step.bounds().min && bounds.max == step.bounds().max
                )
            );
        }
    }

    #[test]
    fn moving_rock_reports_contact_and_resets_to_its_start() {
        let platform_y = 4.0;
        let feet = Vec3::new(
            kolvir_level::ROCK_START.x,
            platform_y,
            kolvir_level::ROCK_START.z,
        );
        let mut state = KolvirState::new();
        assert!(state.update(0.0, feet).rock_hit);
        assert!(
            !state
                .update(0.0, Vec3::new(-65.0, platform_y, 0.0))
                .rock_hit
        );
        let start = state.rock_position();
        assert!(
            !state
                .update(1.0, Vec3::new(-65.0, platform_y, 0.0))
                .rock_hit
        );
        assert_ne!(state.rock_position(), start);
        state.reset();
        assert_eq!(state.rock_position(), kolvir_level::ROCK_START);
    }

    #[test]
    fn reset_restores_every_step_and_its_collider() {
        let mut state = KolvirState::new();
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let step = step.geometry;
            let feet = step.center.with_y(step.bounds().max.y);
            state.update(0.1, feet);
            state.update(CRUMBLING_WARNING_SECONDS, feet);
            assert_eq!(state.phase(index), StepPhase::Broken);
        }
        state.reset();
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let step = step.geometry;
            assert_eq!(state.phase(index), StepPhase::Intact);
            assert!(
                state.colliders().iter().any(
                    |bounds| bounds.min == step.bounds().min && bounds.max == step.bounds().max
                )
            );
        }
    }
}
