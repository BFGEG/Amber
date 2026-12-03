use bfge::math::Vec3;

use crate::{collision, tir_level, world::Aabb};

const VISIBLE_SECONDS: f32 = 2.0;
const WARNING_SECONDS: f32 = 0.5;
const ABSENT_SECONDS: f32 = 2.0;
const CYCLE_SECONDS: f32 = VISIBLE_SECONDS + ABSENT_SECONDS;
const WARNING_FLASH_SECONDS: f32 = 0.125;
const PHASE_OFFSETS: [f32; 3] = [0.0, 2.0, 0.0];
const TOUCH_COUNTDOWN_SECONDS: f32 = 1.5;
const TOUCH_ABSENT_SECONDS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformPhase {
    Stable,
    Warning,
    Absent,
}

#[derive(Clone, Copy, Debug)]
enum TouchState {
    Ready,
    Countdown(f32),
    Absent(f32),
}

pub struct TirState {
    elapsed: f32,
    touch: [TouchState; tir_level::TOUCH_PLATFORMS.len()],
}

impl TirState {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            touch: [TouchState::Ready; tir_level::TOUCH_PLATFORMS.len()],
        }
    }

    pub fn phase_at(&self, index: usize) -> PlatformPhase {
        let elapsed = (self.elapsed + PHASE_OFFSETS[index]).rem_euclid(CYCLE_SECONDS);
        if elapsed >= VISIBLE_SECONDS {
            PlatformPhase::Absent
        } else if elapsed >= VISIBLE_SECONDS - WARNING_SECONDS {
            PlatformPhase::Warning
        } else {
            PlatformPhase::Stable
        }
    }

    pub fn warning_bright_at(&self, index: usize) -> bool {
        let elapsed = (self.elapsed + PHASE_OFFSETS[index]).rem_euclid(CYCLE_SECONDS);
        self.phase_at(index) == PlatformPhase::Warning
            && (((elapsed - (VISIBLE_SECONDS - WARNING_SECONDS)) / WARNING_FLASH_SECONDS) as u32)
                .is_multiple_of(2)
    }

    pub fn touch_phase(&self, index: usize) -> PlatformPhase {
        match self.touch[index] {
            TouchState::Ready => PlatformPhase::Stable,
            TouchState::Countdown(remaining) if remaining > WARNING_SECONDS => {
                PlatformPhase::Stable
            }
            TouchState::Countdown(_) => PlatformPhase::Warning,
            TouchState::Absent(_) => PlatformPhase::Absent,
        }
    }

    pub fn touch_warning_bright(&self, index: usize) -> bool {
        let TouchState::Countdown(remaining) = self.touch[index] else {
            return false;
        };
        self.touch_phase(index) == PlatformPhase::Warning
            && (((WARNING_SECONDS - remaining) / WARNING_FLASH_SECONDS) as u32).is_multiple_of(2)
    }

    /// Первый контакт начинает отсчёт; следующие касания его не продлевают.
    pub fn update_touch(&mut self, dt: f32, player_position: Vec3, grounded: bool) -> bool {
        let mut changed = false;
        for (index, platform) in tir_level::TOUCH_PLATFORMS.iter().enumerate() {
            let state = &mut self.touch[index];
            let was_visible = !matches!(state, TouchState::Absent(_));
            *state = match *state {
                TouchState::Ready
                    if grounded
                        && collision::has_support(player_position, &[platform.bounds()]) =>
                {
                    TouchState::Countdown(TOUCH_COUNTDOWN_SECONDS)
                }
                TouchState::Countdown(remaining) if remaining <= dt => {
                    TouchState::Absent(TOUCH_ABSENT_SECONDS)
                }
                TouchState::Countdown(remaining) => TouchState::Countdown(remaining - dt),
                TouchState::Absent(remaining) if remaining <= dt => TouchState::Ready,
                TouchState::Absent(remaining) => TouchState::Absent(remaining - dt),
                ready => ready,
            };
            changed |= was_visible != !matches!(state, TouchState::Absent(_));
        }
        changed
    }

    /// Возвращает true при смене видимости или состояния платформы.
    pub fn update(&mut self, dt: f32) -> bool {
        let previous = PHASE_OFFSETS.map(|offset| {
            let elapsed = (self.elapsed + offset).rem_euclid(CYCLE_SECONDS);
            elapsed < VISIBLE_SECONDS
        });
        self.elapsed = (self.elapsed + dt).rem_euclid(CYCLE_SECONDS);
        PHASE_OFFSETS
            .iter()
            .enumerate()
            .any(|(index, _)| (self.phase_at(index) != PlatformPhase::Absent) != previous[index])
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.touch.fill(TouchState::Ready);
    }

    pub fn colliders(&self) -> Vec<Aabb> {
        let mut colliders = tir_level::colliders();
        for (index, bridge) in tir_level::PHASE_BRIDGES.iter().enumerate() {
            if self.phase_at(index) != PlatformPhase::Absent {
                colliders.push(bridge.bounds());
            }
        }
        for (index, platform) in tir_level::TOUCH_PLATFORMS.iter().enumerate() {
            if self.touch_phase(index) != PlatformPhase::Absent {
                colliders.push(platform.bounds());
            }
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
        assert_eq!(state.phase_at(0), PlatformPhase::Stable);
        state.update(1.5);
        assert_eq!(state.phase_at(0), PlatformPhase::Warning);
        assert_eq!(state.colliders().len(), count);
        state.update(0.5);
        assert_eq!(state.phase_at(0), PlatformPhase::Absent);
        assert_eq!(state.colliders().len(), count - 1);
        state.update(2.0);
        assert_eq!(state.phase_at(0), PlatformPhase::Stable);
        assert_eq!(state.colliders().len(), count);
    }

    #[test]
    fn warning_flashes_four_times_without_changing_support() {
        let mut state = TirState::new();
        state.update(1.5);
        let colliders = state.colliders().len();
        for expected in [true, false, true, false] {
            assert_eq!(state.phase_at(0), PlatformPhase::Warning);
            assert_eq!(state.warning_bright_at(0), expected);
            assert_eq!(state.colliders().len(), colliders);
            state.update(0.125);
        }
        assert_eq!(state.phase_at(0), PlatformPhase::Absent);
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
            saw_absent |= state.phase_at(0) == PlatformPhase::Absent;
            if saw_absent && state.phase_at(0) == PlatformPhase::Stable {
                break;
            }
        }
        assert!(saw_absent);
        assert_eq!(state.phase_at(0), PlatformPhase::Stable);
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

    #[test]
    fn each_phase_group_can_be_crossed_from_a_permanent_island() {
        let dt = FixedClock::STEP as f32;
        for (index, start, finish) in [(0, -10.4, -13.6), (1, -15.4, -18.6), (2, -20.4, -23.6)] {
            let mut state = TirState::new();
            let mut player = Player::new(Vec3::new(start, 0.0, 0.0));
            for _ in 0..240 {
                if state.phase_at(index) == PlatformPhase::Stable {
                    break;
                }
                state.update(dt);
            }
            assert_eq!(state.phase_at(index), PlatformPhase::Stable);
            for _ in 0..120 {
                player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
                state.update(dt);
                assert!(
                    player.grounded,
                    "провал на сегменте {index}, x={}",
                    player.position.x
                );
                if player.position.x < finish {
                    break;
                }
            }
            assert!(
                player.position.x < finish,
                "островок после сегмента {index} недостижим"
            );
        }
    }

    #[test]
    fn touch_platform_counts_from_first_landing_and_restores_after_three_seconds() {
        let mut state = TirState::new();
        let landing = Vec3::new(-28.0, 0.0, 0.0);
        let count = state.colliders().len();
        assert!(!state.update_touch(0.0, landing, false));
        assert_eq!(state.touch_phase(0), PlatformPhase::Stable);
        assert!(!state.update_touch(0.0, landing, true));
        state.update_touch(1.0, landing, true);
        assert_eq!(state.touch_phase(0), PlatformPhase::Warning);
        assert!(state.touch_warning_bright(0));
        state.update_touch(0.25, landing, true);
        assert_eq!(state.touch_phase(0), PlatformPhase::Warning);
        assert!(state.update_touch(0.25, landing, true));
        assert_eq!(state.touch_phase(0), PlatformPhase::Absent);
        assert_eq!(state.colliders().len(), count - 1);
        state.update_touch(2.9, landing, false);
        assert_eq!(state.touch_phase(0), PlatformPhase::Absent);
        assert!(state.update_touch(0.1, landing, false));
        assert_eq!(state.touch_phase(0), PlatformPhase::Stable);
        assert_eq!(state.colliders().len(), count);
        state.update_touch(0.0, landing, true);
        state.reset();
        assert_eq!(state.touch_phase(0), PlatformPhase::Stable);
    }

    #[test]
    fn touch_demonstration_reaches_the_next_permanent_landing() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-25.0, 0.0, 0.0));
        let mut triggered = false;
        for _ in 0..150 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update(dt);
            state.update_touch(dt, player.position, player.grounded);
            triggered |= matches!(state.touch[0], TouchState::Countdown(_));
            assert!(
                player.grounded,
                "провал в демонстрации на x={}",
                player.position.x
            );
            if player.position.x < -30.0 {
                assert!(triggered);
                return;
            }
        }
        panic!("постоянная опора после платформы от касания недостижима");
    }

    #[test]
    fn touch_chain_has_a_reachable_permanent_finish() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-31.0, 0.0, 0.0));
        let mut triggered = [false; 3];
        for _ in 0..180 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update(dt);
            state.update_touch(dt, player.position, player.grounded);
            for (index, seen) in triggered.iter_mut().enumerate() {
                *seen |= matches!(state.touch[index + 1], TouchState::Countdown(_));
            }
            assert!(
                player.grounded,
                "провал на цепочке, x={}",
                player.position.x
            );
            if player.position.x < -40.5 {
                assert!(triggered.into_iter().all(|seen| seen));
                return;
            }
        }
        panic!("финиш цепочки недостижим");
    }

    #[test]
    fn reset_restores_every_touch_platform_after_a_fall() {
        let mut state = TirState::new();
        for (index, platform) in tir_level::TOUCH_PLATFORMS.iter().enumerate() {
            let landing = platform.center.with_y(0.0);
            state.update_touch(0.0, landing, true);
            state.update_touch(1.5, Vec3::ZERO, false);
            assert_eq!(state.touch_phase(index), PlatformPhase::Absent);
        }
        state.reset();
        assert!(
            tir_level::TOUCH_PLATFORMS
                .iter()
                .enumerate()
                .all(|(index, platform)| {
                    state.touch_phase(index) == PlatformPhase::Stable
                        && has_support(platform.center.with_y(0.0), &state.colliders())
                })
        );
    }
}
