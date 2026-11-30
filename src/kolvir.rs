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

struct StepState {
    triggered: bool,
    remaining: f32,
}

/// Разрушающиеся ступени Колвира. Состояние живёт вместе с загрузкой сцены.
pub struct KolvirState {
    steps: Vec<StepState>,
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

    /// Возвращает true, когда изменилось состояние, влияющее на столкновения
    /// или внешний вид ступени.
    pub fn update(&mut self, dt: f32, player_position: Vec3) -> bool {
        let mut changed = false;
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let state = &mut self.steps[index];
            if !state.triggered {
                if collision::has_support(player_position, &[step.geometry.bounds()]) {
                    state.triggered = true;
                    state.remaining = CRUMBLING_WARNING_SECONDS;
                    changed = true;
                }
            } else if state.remaining > 0.0 {
                state.remaining = (state.remaining - dt.max(0.0)).max(0.0);
                if state.remaining == 0.0 {
                    changed = true;
                }
            }
        }
        changed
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
            assert!(state.update(0.1, feet));
            assert_eq!(state.phase(index), StepPhase::Warning);
            assert!(!state.update(0.2, Vec3::ZERO));
            assert!(!state.update(0.5, feet));
            assert!(state.update(CRUMBLING_WARNING_SECONDS, feet));
            assert_eq!(state.phase(index), StepPhase::Broken);
            assert!(
                !state.colliders().iter().any(
                    |bounds| bounds.min == step.bounds().min && bounds.max == step.bounds().max
                )
            );
        }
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
