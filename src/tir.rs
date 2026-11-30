use crate::{tir_level, world::Aabb};

const VISIBLE_SECONDS: f32 = 2.0;
const WARNING_SECONDS: f32 = 0.5;
const ABSENT_SECONDS: f32 = 2.0;
const CYCLE_SECONDS: f32 = VISIBLE_SECONDS + ABSENT_SECONDS;
const WARNING_FLASH_SECONDS: f32 = 0.125;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformPhase {
    Stable,
    Warning,
    Absent,
}

pub struct TirState {
    elapsed: f32,
}

impl TirState {
    pub fn new() -> Self {
        Self { elapsed: 0.0 }
    }

    pub fn phase(&self) -> PlatformPhase {
        if self.elapsed >= VISIBLE_SECONDS {
            PlatformPhase::Absent
        } else if self.elapsed >= VISIBLE_SECONDS - WARNING_SECONDS {
            PlatformPhase::Warning
        } else {
            PlatformPhase::Stable
        }
    }

    pub fn warning_bright(&self) -> bool {
        self.phase() == PlatformPhase::Warning
            && (((self.elapsed - (VISIBLE_SECONDS - WARNING_SECONDS)) / WARNING_FLASH_SECONDS)
                as u32)
                .is_multiple_of(2)
    }

    /// Возвращает true при смене видимости или состояния платформы.
    pub fn update(&mut self, dt: f32) -> bool {
        let previous = self.phase();
        self.elapsed = (self.elapsed + dt).rem_euclid(CYCLE_SECONDS);
        self.phase() != previous
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }

    pub fn colliders(&self) -> Vec<Aabb> {
        let mut colliders = tir_level::colliders();
        if self.phase() != PlatformPhase::Absent {
            colliders.push(tir_level::PHASE_BRIDGE.bounds());
        }
        colliders
    }
}

#[cfg(test)]
mod tests {
    use bfge::math::Vec3;

    use super::*;
    use crate::{
        collision::has_support,
        simulation::{FixedClock, Player, SpeedMode},
    };

    #[test]
    fn color_and_collision_follow_one_two_second_cycle() {
        let mut state = TirState::new();
        let count = state.colliders().len();
        assert_eq!(state.phase(), PlatformPhase::Stable);
        state.update(1.5);
        assert_eq!(state.phase(), PlatformPhase::Warning);
        assert_eq!(state.colliders().len(), count);
        state.update(0.5);
        assert_eq!(state.phase(), PlatformPhase::Absent);
        assert_eq!(state.colliders().len(), count - 1);
        state.update(2.0);
        assert_eq!(state.phase(), PlatformPhase::Stable);
        assert_eq!(state.colliders().len(), count);
    }

    #[test]
    fn warning_flashes_four_times_without_changing_support() {
        let mut state = TirState::new();
        state.update(1.5);
        let colliders = state.colliders().len();
        for expected in [true, false, true, false] {
            assert_eq!(state.phase(), PlatformPhase::Warning);
            assert_eq!(state.warning_bright(), expected);
            assert_eq!(state.colliders().len(), colliders);
            state.update(0.125);
        }
        assert_eq!(state.phase(), PlatformPhase::Absent);
        assert_eq!(state.colliders().len(), colliders - 1);
    }

    #[test]
    fn bridge_can_be_crossed_from_the_waiting_terrace_without_a_jump() {
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-9.5, 0.0, 0.0));
        for _ in 0..65 {
            player.fixed_update(
                -Vec3::X,
                false,
                SpeedMode::Normal,
                FixedClock::STEP as f32,
                &state.colliders(),
            );
            state.update(FixedClock::STEP as f32);
            assert!(player.grounded, "провал на x={}", player.position.x);
            if player.position.x < -14.0 {
                return;
            }
        }
        panic!("балкон недостижим за время видимости платформы");
    }

    #[test]
    fn route_from_spawn_can_wait_for_a_fresh_cycle_and_reach_balcony() {
        let mut state = TirState::new();
        let mut player = Player::new(tir_level::START_POSITION);
        let dt = FixedClock::STEP as f32;
        for _ in 0..100 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update(dt);
            assert!(player.grounded, "провал до площадки ожидания");
            if player.position.x < -9.3 {
                break;
            }
        }
        for _ in 0..30 {
            player.fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders());
            state.update(dt);
            assert!(player.grounded, "площадка ожидания не удержала персонажа");
        }
        let mut saw_absent = false;
        for _ in 0..300 {
            state.update(dt);
            saw_absent |= state.phase() == PlatformPhase::Absent;
            if saw_absent && state.phase() == PlatformPhase::Stable {
                break;
            }
        }
        assert!(saw_absent);
        assert_eq!(state.phase(), PlatformPhase::Stable);
        for _ in 0..90 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update(dt);
            assert!(
                player.grounded,
                "провал после ожидания на x={}",
                player.position.x
            );
            if player.position.x < -14.0 {
                return;
            }
        }
        panic!("балкон недостижим после ожидания нового цикла");
    }

    #[test]
    fn empty_span_drops_player_but_waiting_terrace_remains_safe() {
        let mut state = TirState::new();
        state.update(2.0);
        assert!(!has_support(Vec3::new(-12.0, 0.0, 0.0), &state.colliders()));
        assert!(has_support(Vec3::new(-10.0, 0.0, 0.0), &state.colliders()));
        let mut player = Player::new(Vec3::new(-12.0, 0.0, 0.0));
        for _ in 0..60 {
            player.fixed_update(
                Vec3::ZERO,
                false,
                SpeedMode::Normal,
                FixedClock::STEP as f32,
                &state.colliders(),
            );
            if tir_level::fell_below_scene(player.position) {
                return;
            }
        }
        panic!("падение не вызвало возврат");
    }
}
