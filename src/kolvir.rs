use bfge::math::Vec3;

use crate::{collision, kolvir_level, world::Aabb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepPhase {
    Intact,
    Warning,
    Collapsing,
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

/// Разрушающиеся ступени и циклический камнепад Колвира.
pub struct KolvirState {
    steps: Vec<StepState>,
    rock_elapsed: f32,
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
            rock_elapsed: 0.0,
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
    pub fn update(&mut self, dt: f32, player_position: Vec3, grounded: bool) -> KolvirTick {
        let mut changed = false;
        let dt = dt.max(0.0);
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let state = &mut self.steps[index];
            if !state.triggered {
                if grounded
                    && collision::has_partial_support(player_position, &[step.geometry.bounds()])
                {
                    state.triggered = true;
                    state.remaining = kolvir_level::CRUMBLING_TOTAL_SECONDS;
                    changed = true;
                }
            } else if state.remaining > 0.0 {
                state.remaining = (state.remaining - dt).max(0.0);
                if state.remaining == 0.0 {
                    changed = true;
                }
            }
        }

        self.rock_elapsed += dt;
        let player = collision::player_bounds(player_position);
        let rock_hit = self.rock_positions().into_iter().any(|position| {
            let bounds = Aabb {
                min: position - kolvir_level::ROCK_SIZE * 0.5,
                max: position + kolvir_level::ROCK_SIZE * 0.5,
            };
            collision::boxes_overlap(player, bounds)
        });
        KolvirTick { changed, rock_hit }
    }

    pub fn rock_positions(&self) -> Vec<Vec3> {
        kolvir_level::ROCK_TRACKS
            .iter()
            .map(|track| {
                let phase = (self.rock_elapsed / track.period + track.phase).rem_euclid(1.0);
                let progress = if phase <= 0.5 {
                    phase * 2.0
                } else {
                    (1.0 - phase) * 2.0
                };
                track.start + (track.end - track.start) * progress
            })
            .collect()
    }

    pub fn phase(&self, index: usize) -> StepPhase {
        let Some(state) = self.steps.get(index) else {
            return StepPhase::Broken;
        };
        if !state.triggered {
            StepPhase::Intact
        } else if state.remaining > kolvir_level::CRUMBLING_COLLAPSE_SECONDS {
            StepPhase::Warning
        } else if state.remaining > 0.0 {
            StepPhase::Collapsing
        } else {
            StepPhase::Broken
        }
    }

    /// 0 во время предупреждения, 0..1 перед обрушением, 1 после.
    pub fn collapse_progress(&self, index: usize) -> f32 {
        let Some(state) = self.steps.get(index) else {
            return 1.0;
        };
        if !state.triggered || state.remaining > kolvir_level::CRUMBLING_COLLAPSE_SECONDS {
            0.0
        } else if state.remaining <= 0.0 {
            1.0
        } else {
            1.0 - state.remaining / kolvir_level::CRUMBLING_COLLAPSE_SECONDS
        }
    }

    pub fn reset(&mut self) {
        for state in &mut self.steps {
            state.triggered = false;
            state.remaining = 0.0;
        }
        self.rock_elapsed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kolvir_level::{self, CRUMBLING_COLLAPSE_SECONDS, CRUMBLING_WARNING_SECONDS};

    #[test]
    fn first_contact_starts_warning_and_repeated_contact_does_not_reset_it() {
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let step = step.geometry;
            let feet = step.center.with_y(step.bounds().max.y);
            let mut state = KolvirState::new();
            assert_eq!(state.phase(index), StepPhase::Intact);
            assert!(state.update(0.1, feet, true).changed);
            assert_eq!(state.phase(index), StepPhase::Warning);
            assert!(!state.update(0.2, Vec3::ZERO, false).changed);
            assert!(
                !state
                    .update(CRUMBLING_WARNING_SECONDS + 0.1, feet, true)
                    .changed
            );
            assert_eq!(state.phase(index), StepPhase::Collapsing);
            assert!(state.collapse_progress(index) > 0.0);
            assert!(state.update(CRUMBLING_COLLAPSE_SECONDS, feet, true).changed);
            assert_eq!(state.phase(index), StepPhase::Broken);
            assert!(
                !state.colliders().iter().any(
                    |bounds| bounds.min == step.bounds().min && bounds.max == step.bounds().max
                )
            );
        }
    }

    #[test]
    fn landing_on_any_fragile_edge_starts_the_timer_but_flying_past_does_not() {
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let bounds = step.geometry.bounds();
            let center = step.geometry.center.with_y(bounds.max.y);
            for edge in [
                center.with_x(bounds.min.x),
                center.with_x(bounds.max.x),
                center.with_z(bounds.min.z),
                center.with_z(bounds.max.z),
            ] {
                let mut state = KolvirState::new();
                let (feet, contact) =
                    collision::move_vertical(edge + Vec3::Y, -2.0, &[bounds], false);
                assert_eq!(contact, Some(collision::VerticalContact::Ground));
                assert!(!collision::has_support(feet, &[bounds]));
                assert!(!state.update(0.0, feet, false).changed);
                assert!(state.update(0.0, feet, true).changed);
                assert_eq!(state.phase(index), StepPhase::Warning);
                assert!(
                    state
                        .update(kolvir_level::CRUMBLING_TOTAL_SECONDS, feet, true)
                        .changed
                );
                assert!(!collision::has_partial_support(feet, &state.colliders()));
            }
        }
    }

    #[test]
    fn moving_rocks_report_contact_and_reset_to_the_start_phase() {
        let platform_y = 4.0;
        let first = kolvir_level::ROCK_TRACKS[0].start;
        let feet = Vec3::new(first.x, platform_y, first.z);
        let mut state = KolvirState::new();
        assert!(state.update(0.0, feet, true).rock_hit);
        let start = state.rock_positions();
        assert_eq!(start.len(), kolvir_level::ROCK_TRACKS.len());
        assert!(
            !state
                .update(0.5, Vec3::new(-65.0, platform_y, 0.0), true)
                .rock_hit
        );
        assert_ne!(state.rock_positions(), start);
        state.reset();
        assert_eq!(state.rock_positions(), start);
    }

    #[test]
    fn reset_restores_every_step_and_its_collider() {
        let mut state = KolvirState::new();
        for (index, step) in kolvir_level::crumbling_steps().iter().enumerate() {
            let step = step.geometry;
            let feet = step.center.with_y(step.bounds().max.y);
            state.update(0.1, feet, true);
            state.update(
                CRUMBLING_WARNING_SECONDS + CRUMBLING_COLLAPSE_SECONDS,
                feet,
                true,
            );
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
