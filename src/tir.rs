use bfge::math::Vec3;

use crate::{
    collision,
    simulation::Player,
    tir_level,
    world::{Aabb, StaticBox},
};

const VISIBLE_SECONDS: f32 = 2.0;
const WARNING_SECONDS: f32 = 0.5;
const ABSENT_SECONDS: f32 = 2.0;
const CYCLE_SECONDS: f32 = VISIBLE_SECONDS + ABSENT_SECONDS;
const WARNING_FLASH_SECONDS: f32 = 0.125;
const PHASE_OFFSETS: [f32; tir_level::PHASE_BRIDGES.len()] = [0.0, 2.0, 0.0, 1.0, 3.0, 0.0, 2.0];
const TOUCH_COUNTDOWN_SECONDS: f32 = 1.5;
const TOUCH_ABSENT_SECONDS: f32 = 3.0;
const MOVING_END_WAIT_SECONDS: f32 = 0.75;
const LIFT_END_WAIT_SECONDS: f32 = 1.0;
const COMPLETION_SECONDS: f32 = 1.7;
const COMPLETION_SEGMENT_SECONDS: f32 = 0.3;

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

#[derive(Clone, Copy, Debug)]
struct MovingState {
    x: f32,
    direction: f32,
    wait: f32,
}

impl MovingState {
    fn new() -> Self {
        Self {
            x: tir_level::MOVING_START.center.x,
            direction: -1.0,
            wait: MOVING_END_WAIT_SECONDS,
        }
    }

    fn advance(&mut self, dt: f32) -> f32 {
        if self.wait > 0.0 {
            self.wait = (self.wait - dt).max(0.0);
            return 0.0;
        }
        let previous = self.x;
        self.x += self.direction * tir_level::MOVING_SPEED * dt;
        if self.x <= tir_level::MOVING_END_X {
            self.x = tir_level::MOVING_END_X;
            self.direction = 1.0;
            self.wait = MOVING_END_WAIT_SECONDS;
        } else if self.x >= tir_level::MOVING_START.center.x {
            self.x = tir_level::MOVING_START.center.x;
            self.direction = -1.0;
            self.wait = MOVING_END_WAIT_SECONDS;
        }
        self.x - previous
    }
}

#[derive(Clone, Copy, Debug)]
struct LiftState {
    y: f32,
    direction: f32,
    wait: f32,
}

impl LiftState {
    fn new() -> Self {
        Self {
            y: tir_level::LIFT_START.center.y,
            direction: 1.0,
            wait: LIFT_END_WAIT_SECONDS,
        }
    }

    fn advance(&mut self, dt: f32) -> f32 {
        if self.wait > 0.0 {
            self.wait = (self.wait - dt).max(0.0);
            return 0.0;
        }
        let previous = self.y;
        self.y += self.direction * tir_level::LIFT_SPEED * dt;
        if self.y >= tir_level::LIFT_END_Y {
            self.y = tir_level::LIFT_END_Y;
            self.direction = -1.0;
            self.wait = LIFT_END_WAIT_SECONDS;
        } else if self.y <= tir_level::LIFT_START.center.y {
            self.y = tir_level::LIFT_START.center.y;
            self.direction = 1.0;
            self.wait = LIFT_END_WAIT_SECONDS;
        }
        self.y - previous
    }
}

pub struct TirState {
    elapsed: f32,
    touch: [TouchState; tir_level::TOUCH_PLATFORMS.len()],
    moving: MovingState,
    lift: LiftState,
    timer_remaining: Option<f32>,
    timer_finished: bool,
    gallery_elapsed: f32,
    completion_elapsed: f32,
}

impl TirState {
    pub fn new() -> Self {
        Self {
            elapsed: 0.0,
            touch: [TouchState::Ready; tir_level::TOUCH_PLATFORMS.len()],
            moving: MovingState::new(),
            lift: LiftState::new(),
            timer_remaining: None,
            timer_finished: false,
            gallery_elapsed: 0.0,
            completion_elapsed: 0.0,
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

    pub fn moving_block(&self) -> StaticBox {
        StaticBox {
            center: tir_level::MOVING_START.center.with_x(self.moving.x),
            ..tir_level::MOVING_START
        }
    }

    /// Переносит стоящего игрока вместе с опорой до следующего шага физики.
    pub fn update_mover(&mut self, dt: f32, player: &mut Player) -> bool {
        let carried = player.grounded
            && collision::has_support(player.position, &[self.moving_block().bounds()]);
        let delta_x = self.moving.advance(dt);
        if carried {
            player.position.x += delta_x;
        }
        delta_x != 0.0
    }

    pub fn lift_block(&self) -> StaticBox {
        StaticBox {
            center: tir_level::LIFT_START.center.with_y(self.lift.y),
            ..tir_level::LIFT_START
        }
    }

    pub fn update_lift(&mut self, dt: f32, player: &mut Player) -> bool {
        let carried = player.grounded
            && collision::has_support(player.position, &[self.lift_block().bounds()]);
        let delta_y = self.lift.advance(dt);
        if carried {
            // Совпадение стопы с верхом лифта не должно накапливать ошибку округления.
            player.position.y = self.lift_block().bounds().max.y;
        }
        delta_y != 0.0
    }

    pub fn timer_remaining(&self) -> Option<f32> {
        self.timer_remaining
    }

    pub fn completion_showing(&self) -> bool {
        self.timer_finished && self.completion_elapsed < COMPLETION_SECONDS
    }

    pub fn exit_ready(&self) -> bool {
        self.timer_finished && self.completion_elapsed >= COMPLETION_SECONDS
    }

    pub fn dawn_progress(&self, player_position: Vec3) -> f32 {
        // Город начинает светлеть по мере продвижения, а локальный отсчёт
        // галереи продолжает тот же переход без скачка в момент запуска.
        const APPROACH_DAWN: f32 = 0.45;
        const EXIT_DAWN: f32 = 0.94;
        let approach = (-player_position.x / 115.0).clamp(0.0, 1.0) * APPROACH_DAWN;
        if self.timer_remaining.is_none() && !self.timer_finished {
            return approach;
        }
        let gallery_distance = -(tir_level::TIMER_FINISH.max.x + 115.0);
        let route_progress = ((-player_position.x - 115.0) / gallery_distance).clamp(0.0, 1.0);
        let time_progress = (self.gallery_elapsed / tir_level::TIMER_SECONDS).clamp(0.0, 1.0);
        let gallery =
            APPROACH_DAWN + (EXIT_DAWN - APPROACH_DAWN) * route_progress.max(time_progress);
        if self.timer_finished {
            gallery
                + (1.0 - gallery) * (self.completion_elapsed / COMPLETION_SECONDS).clamp(0.0, 1.0)
        } else {
            gallery
        }
    }

    pub fn gallery_phase(&self, index: usize) -> PlatformPhase {
        let deadline = tir_level::DAWN_DISAPPEAR_AT[index];
        let finale_deadline = (index + 1) as f32 * COMPLETION_SEGMENT_SECONDS;
        if self.gallery_elapsed >= deadline
            || (self.timer_finished && self.completion_elapsed >= finale_deadline)
        {
            PlatformPhase::Absent
        } else if self.gallery_elapsed >= deadline - tir_level::DAWN_WARNING_SECONDS
            || (self.timer_finished && self.completion_elapsed >= finale_deadline - 0.15)
        {
            PlatformPhase::Warning
        } else {
            PlatformPhase::Stable
        }
    }

    pub fn gallery_warning_bright(&self, index: usize) -> bool {
        let deadline = tir_level::DAWN_DISAPPEAR_AT[index];
        self.gallery_phase(index) == PlatformPhase::Warning
            && (((self.gallery_elapsed - (deadline - tir_level::DAWN_WARNING_SECONDS))
                / WARNING_FLASH_SECONDS) as u32)
                .is_multiple_of(2)
    }

    /// Истечение отрезка запрашивает обычный возврат к активному чекпоинту.
    pub fn update_timer(&mut self, dt: f32, player_position: Vec3) -> bool {
        if self.timer_finished {
            self.completion_elapsed += dt;
            return false;
        }
        let center = collision::player_bounds(player_position).center();
        if self.timer_remaining.is_none() && tir_level::TIMER_TRIGGER.contains(center) {
            self.timer_remaining = Some(tir_level::TIMER_SECONDS);
        }
        let Some(remaining) = self.timer_remaining else {
            return false;
        };
        if tir_level::TIMER_FINISH.contains(center) {
            self.timer_remaining = None;
            self.timer_finished = true;
            return false;
        }
        let remaining = (remaining - dt).max(0.0);
        self.timer_remaining = Some(remaining);
        self.gallery_elapsed += dt;
        remaining == 0.0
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
        self.moving = MovingState::new();
        self.lift = LiftState::new();
        self.timer_remaining = None;
        self.timer_finished = false;
        self.gallery_elapsed = 0.0;
        self.completion_elapsed = 0.0;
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
        colliders.push(self.moving_block().bounds());
        colliders.push(self.lift_block().bounds());
        for (index, platform) in tir_level::DAWN_GALLERY.iter().enumerate() {
            if self.gallery_phase(index) != PlatformPhase::Absent {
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
        for (index, start, finish) in [(0, -10.4, -18.5), (1, -20.0, -28.0), (2, -29.5, -38.0)] {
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
        let landing = Vec3::new(-43.75, 0.0, 0.0);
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
        let mut player = Player::new(Vec3::new(-38.5, 0.0, 0.0));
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
            if player.position.x < -48.5 {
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
        let mut player = Player::new(Vec3::new(-49.0, 0.0, 0.0));
        let mut triggered = [false; 3];
        for _ in 0..300 {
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
            if player.position.x < -72.0 {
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
            state.update_touch(TOUCH_COUNTDOWN_SECONDS, Vec3::ZERO, false);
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

    #[test]
    fn moving_platform_carries_an_idle_player_through_both_turns() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(tir_level::MOVING_START.center.with_y(0.0));
        let mut saw_far_end = false;
        let mut saw_return = false;
        for _ in 0..500 {
            player.fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_mover(dt, &mut player);
            assert!(
                player.grounded,
                "потеря опоры в точке x={}",
                player.position.x
            );
            assert!((player.position.x - state.moving.x).abs() < 0.0001);
            assert_eq!(player.position.y, 0.0);
            saw_far_end |= state.moving.x <= tir_level::MOVING_END_X;
            saw_return |= saw_far_end && state.moving.x >= tir_level::MOVING_START.center.x;
        }
        assert!(saw_far_end && saw_return);
        state.reset();
        assert_eq!(state.moving_block().center, tir_level::MOVING_START.center);
    }

    #[test]
    fn moving_platform_allows_a_jump_and_the_far_landing() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(tir_level::MOVING_START.center.with_y(0.0));
        for _ in 0..240 {
            player.fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_mover(dt, &mut player);
            if state.moving.x <= tir_level::MOVING_END_X {
                break;
            }
        }
        assert_eq!(state.moving.x, tir_level::MOVING_END_X);
        let jump_origin = player.position.x;
        player.fixed_update(Vec3::ZERO, true, SpeedMode::Normal, dt, &state.colliders());
        state.update_mover(dt, &mut player);
        assert!(!player.grounded);
        assert!((player.position.x - jump_origin).abs() < 0.0001);

        player.respawn(
            Vec3::new(tir_level::MOVING_END_X, 0.0, 0.0),
            &state.colliders(),
        );
        for _ in 0..90 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_mover(dt, &mut player);
            assert!(
                player.grounded,
                "сход с площадки неустойчив, x={}",
                player.position.x
            );
            if player.position.x < -82.0 {
                return;
            }
        }
        panic!("дальний балкон недостижим с движущейся площадки");
    }

    #[test]
    fn player_can_board_the_moving_platform_from_the_waiting_terrace() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-72.5, 0.0, 0.0));
        for _ in 0..90 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_mover(dt, &mut player);
            assert!(
                player.grounded,
                "посадка сорвалась при x={}",
                player.position.x
            );
            if player.position.x < -75.7 {
                assert!(has_support(
                    player.position,
                    &[state.moving_block().bounds()]
                ));
                return;
            }
        }
        panic!("площадка не достижима с постоянной террасы");
    }

    #[test]
    fn air_lift_carries_an_idle_player_and_has_a_reachable_upper_exit() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(tir_level::LIFT_START.center.with_y(0.0));
        for _ in 0..300 {
            player.fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_lift(dt, &mut player);
            assert!(
                player.grounded,
                "потеря опоры на высоте {}",
                player.position.y
            );
            assert!((player.position.y - state.lift_block().bounds().max.y).abs() < 0.0001);
            if state.lift.y >= tir_level::LIFT_END_Y {
                break;
            }
        }
        assert_eq!(state.lift.y, tir_level::LIFT_END_Y);
        for _ in 0..90 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_lift(dt, &mut player);
            assert!(
                player.grounded,
                "сход с лифта сорвался при x={}",
                player.position.x
            );
            if player.position.x < -89.5 {
                assert!((player.position.y - 2.5).abs() < 0.0001);
                return;
            }
        }
        panic!("верхний балкон недостижим с лифта");
    }

    #[test]
    fn air_lift_can_be_boarded_and_reset_after_failed_boarding() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-83.0, 0.0, 0.0));
        let mut boarded = false;
        for _ in 0..90 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_lift(dt, &mut player);
            assert!(
                player.grounded,
                "посадка сорвалась при x={}",
                player.position.x
            );
            if player.position.x < -86.5 {
                boarded = has_support(player.position, &[state.lift_block().bounds()]);
                break;
            }
        }
        assert!(boarded);
        let before_jump = player.position.y;
        player.fixed_update(Vec3::ZERO, true, SpeedMode::Normal, dt, &state.colliders());
        state.update_lift(dt, &mut player);
        assert!(!player.grounded);
        assert!(player.position.y > before_jump);
        state.reset();
        assert_eq!(state.lift_block().center, tir_level::LIFT_START.center);
    }

    #[test]
    fn jump_near_lift_top_lands_on_upper_balcony() {
        let dt = FixedClock::STEP as f32;
        let mut state = TirState::new();
        let mut player = Player::new(tir_level::LIFT_START.center.with_y(0.0));
        for _ in 0..300 {
            player.fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_lift(dt, &mut player);
            if state.lift.y >= tir_level::LIFT_END_Y {
                break;
            }
        }
        assert_eq!(state.lift.y, tir_level::LIFT_END_Y);
        player.fixed_update(-Vec3::X, true, SpeedMode::Normal, dt, &state.colliders());
        state.update_lift(dt, &mut player);
        assert!(!player.grounded);
        for _ in 0..150 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &state.colliders());
            state.update_lift(dt, &mut player);
            if player.position.x < -90.0 && player.grounded {
                assert!((player.position.y - 2.5).abs() < 0.0001);
                return;
            }
        }
        panic!("прыжок с лифта не достиг верхнего балкона");
    }

    #[test]
    fn tower_crossing_uses_a_permanent_island_between_two_phase_groups() {
        let dt = FixedClock::STEP as f32;
        for (index, start, finish) in [
            (3, Vec3::new(-92.5, 2.5, -1.6), -102.0),
            (4, Vec3::new(-102.5, 2.5, -0.6), -112.5),
        ] {
            let mut state = TirState::new();
            let mut player = Player::new(start);
            assert!(has_support(start, &state.colliders()));
            let mut saw_absent = false;
            for _ in 0..300 {
                saw_absent |= state.phase_at(index) == PlatformPhase::Absent;
                if saw_absent && state.phase_at(index) == PlatformPhase::Stable {
                    break;
                }
                state.update(dt);
            }
            assert!(saw_absent);
            let mut jumped = false;
            for _ in 0..120 {
                let jump = index == 3 && !jumped;
                jumped |= jump;
                player.fixed_update(-Vec3::X, jump, SpeedMode::Normal, dt, &state.colliders());
                state.update(dt);
                assert!(
                    player.position.y >= 1.0,
                    "провал между башнями, группа {index}, x={}, y={}",
                    player.position.x,
                    player.position.y
                );
                if index == 4 {
                    assert!(player.grounded, "потеря опоры на втором мосту");
                }
                if player.position.x < finish && player.grounded {
                    break;
                }
            }
            assert!(
                player.position.x < finish && player.grounded,
                "островок после группы {index} недостижим"
            );
        }
        assert!(has_support(
            Vec3::new(-102.5, 2.5, -1.8),
            &tir_level::colliders()
        ));
    }

    #[test]
    fn first_tower_bridge_requires_a_jump() {
        let state = TirState::new();
        let mut player = Player::new(Vec3::new(-92.5, 2.5, -1.6));
        for _ in 0..60 {
            player.fixed_update(
                -Vec3::X,
                false,
                SpeedMode::Normal,
                FixedClock::STEP as f32,
                &state.colliders(),
            );
            if player.position.y < 2.0 {
                assert!(player.position.x > tir_level::PHASE_BRIDGES[3].bounds().min.x);
                return;
            }
        }
        panic!("к первой плите можно пройти без прыжка");
    }

    #[test]
    fn local_timer_starts_once_stops_at_finish_and_resets_on_return() {
        let mut state = TirState::new();
        let trigger = Vec3::new(-115.0, 2.5, 1.2);
        let finish = tir_level::TIMER_FINISH.center().with_y(2.5);
        assert_eq!(state.timer_remaining(), None);
        assert!(!state.update_timer(0.25, trigger));
        assert_eq!(
            state.timer_remaining(),
            Some(tir_level::TIMER_SECONDS - 0.25)
        );
        assert!(!state.update_timer(0.25, trigger));
        assert_eq!(
            state.timer_remaining(),
            Some(tir_level::TIMER_SECONDS - 0.5)
        );
        assert!(!state.update_timer(0.0, finish));
        assert_eq!(state.timer_remaining(), None);
        assert!(!state.update_timer(1.0, trigger));
        assert_eq!(state.timer_remaining(), None);
        state.reset();
        assert!(!state.update_timer(0.0, trigger));
        assert_eq!(state.timer_remaining(), Some(tir_level::TIMER_SECONDS));
    }

    #[test]
    fn dawn_gallery_warns_then_disappears_in_order_and_resets() {
        let mut state = TirState::new();
        let trigger = Vec3::new(-115.0, 2.5, 1.2);
        let initial_colliders = state.colliders().len();
        assert_eq!(state.dawn_progress(Vec3::ZERO), 0.0);
        assert!(!state.update_timer(6.0, trigger));
        assert!((state.dawn_progress(trigger) - 0.5676).abs() < 0.001);
        assert_eq!(state.gallery_phase(0), PlatformPhase::Warning);
        assert_eq!(state.colliders().len(), initial_colliders);
        assert!(!state.update_timer(1.0, trigger));
        assert_eq!(state.gallery_phase(0), PlatformPhase::Absent);
        assert_eq!(state.gallery_phase(1), PlatformPhase::Stable);
        assert_eq!(state.colliders().len(), initial_colliders - 1);
        assert!(!state.update_timer(16.0, trigger));
        assert!(
            tir_level::DAWN_GALLERY
                .iter()
                .enumerate()
                .all(|(index, _)| state.gallery_phase(index) == PlatformPhase::Absent)
        );
        assert_eq!(
            state.colliders().len(),
            initial_colliders - tir_level::DAWN_GALLERY.len()
        );
        assert!(state.dawn_progress(trigger) > 0.8);
        assert!(state.update_timer(2.0, trigger));
        state.reset();
        assert_eq!(state.dawn_progress(Vec3::ZERO), 0.0);
        assert_eq!(state.timer_remaining(), None);
        assert_eq!(state.colliders().len(), initial_colliders);
    }

    #[test]
    fn dawn_follows_route_without_waiting_and_finishes_smoothly() {
        let mut state = TirState::new();
        let start = tir_level::START_POSITION;
        let bridge = tir_level::CHECKPOINT_POSITIONS[0];
        let lift = tir_level::CHECKPOINT_POSITIONS[1];
        let trigger = Vec3::new(-115.0, 2.5, 1.2);
        let finish = tir_level::TIMER_FINISH.center().with_y(2.5);

        assert_eq!(state.dawn_progress(start), 0.0);
        assert!(state.dawn_progress(bridge) > 0.0);
        assert!(state.dawn_progress(lift) > state.dawn_progress(bridge));
        let waiting_dawn = state.dawn_progress(bridge);
        state.update(10.0);
        assert_eq!(state.dawn_progress(bridge), waiting_dawn);
        let before_timer = state.dawn_progress(trigger);
        assert!(!state.update_timer(0.0, trigger));
        assert_eq!(state.dawn_progress(trigger), before_timer);
        assert!(!state.update_timer(6.0, trigger));
        assert!(state.dawn_progress(Vec3::new(-132.0, 2.5, 1.2)) > state.dawn_progress(trigger));
        let before_finish = state.dawn_progress(finish);
        assert!(1.0 - before_finish < 0.07);
        assert!(!state.update_timer(0.0, finish));
        assert_eq!(state.dawn_progress(finish), before_finish);
        assert!(!state.update_timer(COMPLETION_SECONDS * 0.5, finish));
        assert!(state.dawn_progress(finish) > before_finish);
        assert!(state.dawn_progress(finish) < 1.0);
        assert!(!state.update_timer(COMPLETION_SECONDS * 0.5, finish));
        assert_eq!(state.dawn_progress(finish), 1.0);
    }

    #[test]
    fn dawn_gallery_two_gaps_are_reachable_before_deadline() {
        let mut state = TirState::new();
        let mut player = Player::new(Vec3::new(-115.0, 2.5, 1.2));
        let dt = FixedClock::STEP as f32;
        let mut jumped = [false; 2];
        for _ in 0..600 {
            let jump = if !jumped[0] && player.position.x < -122.4 {
                jumped[0] = true;
                true
            } else if jumped[0] && !jumped[1] && player.position.x < -137.7 {
                jumped[1] = true;
                true
            } else {
                false
            };
            player.fixed_update(-Vec3::X, jump, SpeedMode::Normal, dt, &state.colliders());
            assert!(
                !tir_level::fell_below_scene(player.position),
                "падение на x={}, y={}",
                player.position.x,
                player.position.y
            );
            assert!(!state.update_timer(dt, player.position), "истёк таймер");
            if state.timer_remaining().is_none() && jumped[1] {
                assert!(player.grounded, "финиш без посадки");
                return;
            }
        }
        panic!("выход не достигнут: x={}", player.position.x);
    }

    #[test]
    fn dawn_gallery_cannot_be_crossed_by_running_straight() {
        let state = TirState::new();
        let mut player = Player::new(Vec3::new(-115.0, 2.5, 1.2));
        let colliders = state.colliders();
        for _ in 0..180 {
            player.fixed_update(
                -Vec3::X,
                false,
                SpeedMode::Normal,
                FixedClock::STEP as f32,
                &colliders,
            );
            if player.position.y < 0.0 {
                assert!(player.position.x > tir_level::DAWN_GALLERY[1].bounds().min.x);
                return;
            }
        }
        panic!("галерею удалось пробежать без прыжка");
    }

    #[test]
    fn disappearing_platforms_cannot_be_skipped_with_a_full_speed_jump() {
        let dt = FixedClock::STEP as f32;
        let platforms = tir_level::PHASE_BRIDGES
            .iter()
            .chain(tir_level::TOUCH_PLATFORMS.iter())
            .chain(tir_level::DAWN_GALLERY.iter());
        for platform in platforms {
            let bounds = platform.bounds();
            let source = StaticBox {
                center: platform.center.with_x(bounds.max.x + 1.5),
                size: platform.size.with_x(3.0),
            };
            let destination = StaticBox {
                center: platform.center.with_x(bounds.min.x - 1.5),
                size: platform.size.with_x(3.0),
            };
            let colliders = [source.bounds(), destination.bounds()];
            let mut player =
                Player::new(Vec3::new(source.center.x, bounds.max.y, platform.center.z));
            for _ in 0..60 {
                if player.position.x <= bounds.max.x + 0.35 {
                    break;
                }
                player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &colliders);
            }
            assert!(
                player.grounded,
                "разбег перед плитой x={}",
                platform.center.x
            );
            player.fixed_update(-Vec3::X, true, SpeedMode::Normal, dt, &colliders);
            let mut landed_beyond = false;
            for _ in 0..120 {
                player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &colliders);
                landed_beyond |= player.grounded && player.position.x < bounds.min.x;
                if player.position.y < bounds.max.y - 2.0 {
                    break;
                }
            }
            assert!(
                !landed_beyond,
                "плиту x={} можно перепрыгнуть при исчезновении",
                platform.center.x
            );
        }
    }
}
