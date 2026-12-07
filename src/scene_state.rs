use bfge::math::Vec3;

use crate::{
    camera::{CameraMode, FollowCamera},
    input::ButtonInput,
    kolvir::{KolvirState, KolvirTick},
    pause::PauseState,
    recovery::{CheckpointPose, Recovery},
    reflection::{Reflection, ReflectionWorld, SwitchResult},
    section::SectionState,
    simulation::{FixedClock, Player},
    tir::TirState,
    world::{self, Aabb},
    zone::{Zone, ZoneEvent, ZoneId, ZoneSet},
};

const REFLECTION_SIGNAL_SECONDS: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneKind {
    Course,
    Physics,
    Reflections,
    Kolvir,
    Tir,
    Rebma,
    Demo,
}

impl SceneKind {
    pub fn camera_mode(self) -> CameraMode {
        if self == Self::Rebma {
            CameraMode::Labyrinth
        } else {
            CameraMode::Normal
        }
    }

    pub fn event_zones(self) -> Vec<Zone> {
        if self == Self::Course {
            world::event_zones().to_vec()
        } else {
            Vec::new()
        }
    }

    pub fn checkpoint_zones(self) -> Vec<Zone> {
        match self {
            Self::Course => vec![Zone::one_shot(world::CHECKPOINT_ZONE)],
            Self::Reflections => crate::reflection_level::checkpoint_zones().to_vec(),
            Self::Kolvir => crate::kolvir_level::checkpoint_zones().to_vec(),
            Self::Tir => crate::tir_level::checkpoint_zones().to_vec(),
            Self::Rebma => crate::rebma_level::checkpoint_zones().to_vec(),
            Self::Physics | Self::Demo => Vec::new(),
        }
    }

    pub fn checkpoint_position(self, id: ZoneId) -> Option<Vec3> {
        match self {
            Self::Course => (id == ZoneId(0)).then_some(world::CHECKPOINT_POSITION),
            Self::Reflections => crate::reflection_level::CHECKPOINT_POSITIONS
                .get(id.0)
                .copied(),
            Self::Kolvir => crate::kolvir_level::CHECKPOINT_POSITIONS.get(id.0).copied(),
            Self::Tir => crate::tir_level::CHECKPOINT_POSITIONS.get(id.0).copied(),
            Self::Rebma => [
                crate::rebma_level::CHECKPOINT_POSITION,
                crate::rebma_level::FINAL_CHECKPOINT_POSITION,
            ]
            .get(id.0)
            .copied(),
            Self::Physics | Self::Demo => None,
        }
    }

    pub fn hazard_zones(self) -> Vec<Zone> {
        if self == Self::Course {
            world::hazard_zones().to_vec()
        } else {
            Vec::new()
        }
    }

    pub fn section_zone(self) -> Option<Aabb> {
        (self == Self::Course).then_some(world::SECTION_EVENT_ZONE)
    }
}

/// Состояние одной загрузки сцены. Графические ID и цикл BFGE остаются у приложения.
pub struct SceneState {
    pub kind: SceneKind,
    pub timing_demo: bool,
    pub start_position: Vec3,
    pub initial_direction: Vec3,
    pub player: Player,
    pub colliders: Vec<Aabb>,
    pub recovery: Recovery,
    pub section: SectionState,
    pub zone_set: ZoneSet,
    pub checkpoint_set: ZoneSet,
    pub hazard_set: ZoneSet,
    pub follow_camera: FollowCamera,
    pub yaw: f32,
    pub pitch: f32,
    pub clock: FixedClock,
    pub pause: PauseState,
    pub jump_input: ButtonInput,
    pub return_input: ButtonInput,
    reflection_input: ButtonInput,
    reflection_world: Option<ReflectionWorld>,
    pub kolvir: Option<KolvirState>,
    checkpoint_reflection: Option<Reflection>,
    reflection_signal: f32,
    pub tir: Option<TirState>,
    pub rebma: Option<crate::rebma_path::PathState>,
    exit_input: ButtonInput,
    pub debug_pressed: bool,
    pub hazard_hold: f32,
    pub hazard_alert: Option<ZoneId>,
    pub demo_steps: usize,
    pub demo_frames: u32,
    pub demo_elapsed: f64,
}

impl SceneState {
    pub fn new(kind: SceneKind, timing_demo: bool) -> Self {
        let timing_demo = timing_demo && kind == SceneKind::Physics;
        let start_position = match kind {
            SceneKind::Reflections => crate::reflection_level::START_POSITION,
            SceneKind::Kolvir => crate::kolvir_level::START_POSITION,
            SceneKind::Tir => crate::tir_level::START_POSITION,
            SceneKind::Rebma => crate::rebma_level::START_POSITION,
            SceneKind::Demo => Vec3::ZERO,
            SceneKind::Course | SceneKind::Physics if timing_demo => world::TIMING_START_POSITION,
            SceneKind::Course | SceneKind::Physics => world::START_POSITION,
        };
        let initial_direction = if timing_demo {
            Vec3::X
        } else if kind == SceneKind::Rebma {
            crate::rebma_level::INITIAL_DIRECTION
        } else if kind == SceneKind::Tir {
            crate::tir_level::INITIAL_DIRECTION
        } else if kind == SceneKind::Kolvir {
            crate::kolvir_level::INITIAL_DIRECTION
        } else if matches!(kind, SceneKind::Reflections | SceneKind::Demo) {
            Vec3::new(-1.0, -0.26, 0.0)
        } else {
            Vec3::new(-1.0, -0.46, 0.0)
        }
        .normalize();
        let yaw = initial_direction.x.atan2(-initial_direction.z);
        let pitch = initial_direction.y.asin();
        let kolvir = (kind == SceneKind::Kolvir).then(KolvirState::new);
        let tir = (kind == SceneKind::Tir).then(TirState::new);
        Self {
            kind,
            timing_demo,
            start_position,
            initial_direction,
            player: Player::new(start_position),
            colliders: match kind {
                SceneKind::Course => world::course_colliders(),
                SceneKind::Physics => world::diagnostic_colliders(),
                SceneKind::Reflections => crate::reflection_level::blocks()
                    .into_iter()
                    .filter(|block| block.affinity.is_active(Reflection::Amber))
                    .map(|block| block.geometry.bounds())
                    .collect(),
                SceneKind::Kolvir => kolvir
                    .as_ref()
                    .map(KolvirState::colliders)
                    .unwrap_or_default(),
                SceneKind::Tir => tir.as_ref().map(TirState::colliders).unwrap_or_default(),
                SceneKind::Rebma => crate::rebma_level::colliders(),
                SceneKind::Demo => ReflectionWorld::new(world::demo_colliders()).active_colliders(),
            },
            recovery: Recovery::new(CheckpointPose {
                position: start_position,
                yaw,
                pitch,
            }),
            section: SectionState::new(kind.section_zone()),
            zone_set: ZoneSet::new(kind.event_zones()),
            checkpoint_set: ZoneSet::new(kind.checkpoint_zones()),
            hazard_set: ZoneSet::new(kind.hazard_zones()),
            follow_camera: FollowCamera::new(start_position).with_mode(kind.camera_mode()),
            yaw,
            pitch,
            clock: FixedClock::default(),
            pause: PauseState::default(),
            jump_input: ButtonInput::default(),
            return_input: ButtonInput::default(),
            reflection_input: ButtonInput::default(),
            reflection_world: matches!(kind, SceneKind::Reflections | SceneKind::Demo).then(|| {
                if kind == SceneKind::Demo {
                    return ReflectionWorld::new(world::demo_colliders());
                }
                ReflectionWorld::new(
                    crate::reflection_level::blocks()
                        .into_iter()
                        .map(crate::reflection::ReflectionBlock::collider),
                )
            }),
            kolvir,
            tir,
            rebma: (kind == SceneKind::Rebma).then(crate::rebma_path::PathState::new),
            checkpoint_reflection: None,
            reflection_signal: 0.0,
            exit_input: ButtonInput::default(),
            debug_pressed: false,
            hazard_hold: 0.0,
            hazard_alert: None,
            demo_steps: 0,
            demo_frames: 0,
            demo_elapsed: 0.0,
        }
    }

    pub fn effort_input(&mut self, allowed: bool, held: bool) {
        if let Some(path) = &mut self.rebma {
            path.effort.sample(allowed, held);
        }
    }

    pub fn fixed_update_player(
        &mut self,
        movement: Vec3,
        speed: crate::simulation::SpeedMode,
        dt: f32,
    ) -> bool {
        let jump = self.jump_input.take() && self.kind != SceneKind::Rebma;
        let multiplier = self.rebma.as_mut().map_or(1.0, |path| {
            path.effort.tick(
                path.resistance_at(self.player.position),
                movement.length_squared() > 0.0,
                dt,
            )
        });
        if multiplier < 1.0 {
            self.player.fixed_update_with_speed(
                movement,
                jump,
                speed.max_speed() * multiplier,
                dt,
                &self.colliders,
            )
        } else {
            self.player
                .fixed_update(movement, jump, speed, dt, &self.colliders)
        }
    }

    pub fn tick_rebma(&mut self, dt: f32) -> bool {
        let Some(path) = &mut self.rebma else {
            return false;
        };
        let restore = path.tick(self.player.position, dt);
        let (position, direction) = path.recovery_pose();
        if position != self.recovery.pose().position {
            self.recovery.advance(CheckpointPose {
                position,
                yaw: direction.x.atan2(-direction.z),
                pitch: self.pitch,
            });
        }
        restore
    }

    pub fn exit_available(&self) -> bool {
        let center = crate::collision::player_bounds(self.player.position).center();
        match self.kind {
            SceneKind::Course => world::exit_contains(center),
            SceneKind::Reflections => crate::reflection_level::exit_contains(center),
            SceneKind::Tir => {
                self.tir.as_ref().is_some_and(TirState::exit_ready)
                    && crate::tir_level::EXIT_ZONE.contains(center)
            }
            SceneKind::Kolvir => crate::kolvir_level::exit_contains(center),
            SceneKind::Rebma => {
                self.rebma
                    .as_ref()
                    .is_some_and(crate::rebma_path::PathState::exit_ready)
                    && crate::rebma_level::exit_contains(center)
            }
            SceneKind::Physics | SceneKind::Demo => false,
        }
    }

    pub fn exit_request(&mut self, can_interact: bool, held: bool) -> Option<SceneKind> {
        if !can_interact {
            self.exit_input.pause(held);
            return None;
        }
        self.exit_input.sample(held);
        if !self.exit_input.take() || !self.exit_available() {
            return None;
        }
        match self.kind {
            SceneKind::Reflections => Some(SceneKind::Kolvir),
            SceneKind::Kolvir => Some(SceneKind::Tir),
            SceneKind::Tir => Some(SceneKind::Rebma),
            SceneKind::Course | SceneKind::Rebma => Some(SceneKind::Demo),
            SceneKind::Physics | SceneKind::Demo => None,
        }
    }

    pub fn tick_tir(&mut self, dt: f32) -> bool {
        if let Some(tir) = &mut self.tir {
            let phase_changed = tir.update(dt);
            let touch_changed = tir.update_touch(dt, self.player.position, self.player.grounded);
            let mover_changed = tir.update_mover(dt, &mut self.player);
            let lift_changed = tir.update_lift(dt, &mut self.player);
            let gallery_visible = (0..crate::tir_level::DAWN_GALLERY.len())
                .map(|index| tir.gallery_phase(index) != crate::tir::PlatformPhase::Absent)
                .collect::<Vec<_>>();
            let expired = tir.update_timer(dt, self.player.position);
            let gallery_changed = gallery_visible.iter().enumerate().any(|(index, visible)| {
                *visible != (tir.gallery_phase(index) != crate::tir::PlatformPhase::Absent)
            });
            if phase_changed || touch_changed || mover_changed || lift_changed || gallery_changed {
                self.colliders = tir.colliders();
            }
            return expired;
        }
        false
    }

    pub fn reflection(&self) -> Option<Reflection> {
        self.reflection_world.as_ref().map(ReflectionWorld::active)
    }

    pub fn reflection_request(&mut self, can_interact: bool, held: bool) -> Option<SwitchResult> {
        if !can_interact || self.reflection_world.is_none() {
            self.reflection_input.pause(held);
            return None;
        }
        self.reflection_input.sample(held);
        if !self.reflection_input.take() {
            return None;
        }
        let world = self
            .reflection_world
            .as_mut()
            .expect("наличие мира проверено выше");
        let result = world.try_switch(self.player.position);
        if result == SwitchResult::Switched {
            self.colliders = world.active_colliders();
            self.reflection_signal = 0.0;
        } else {
            self.reflection_signal = REFLECTION_SIGNAL_SECONDS;
        }
        Some(result)
    }

    pub fn activate_checkpoint(&mut self, id: ZoneId) -> bool {
        let Some(position) = self.kind.checkpoint_position(id) else {
            return false;
        };
        if let Some(path) = &mut self.rebma
            && !path.activate_checkpoint(id.0)
        {
            return false;
        }
        let pose = CheckpointPose {
            position,
            yaw: self.yaw,
            pitch: self.pitch,
        };
        if let Some(reflection) = self.reflection() {
            let advanced = self.recovery.advance(pose);
            if advanced {
                self.checkpoint_reflection = Some(reflection);
            }
            advanced
        } else if self.kind == SceneKind::Course {
            self.recovery.activate(pose)
        } else {
            self.recovery.advance(pose)
        }
    }

    /// Недоступная срезом точка не расходует свой однократный вход.
    pub fn checkpoint_events(&mut self, center: Vec3) -> Vec<ZoneEvent> {
        if let Some(path) = &self.rebma {
            self.checkpoint_set
                .update_enabled(center, |id| path.checkpoint_available(id.0))
        } else {
            self.checkpoint_set.update(center)
        }
    }

    pub fn tick_kolvir(&mut self, dt: f32) -> KolvirTick {
        let Some(kolvir) = self.kolvir.as_mut() else {
            return KolvirTick::default();
        };
        let tick = kolvir.update(dt, self.player.position, self.player.grounded);
        if tick.changed {
            self.colliders = kolvir.colliders();
        }
        tick
    }

    pub fn restore_player(&mut self) -> CheckpointPose {
        if let Some(path) = &mut self.rebma {
            path.reset_to_anchor();
        }
        if let (Some(reflection), Some(world)) =
            (self.checkpoint_reflection, self.reflection_world.as_mut())
        {
            world.restore(reflection);
            self.colliders = world.active_colliders();
        }
        if let Some(kolvir) = &mut self.kolvir {
            kolvir.reset();
            self.colliders = kolvir.colliders();
        }
        if let Some(tir) = &mut self.tir {
            tir.reset();
            self.colliders = tir.colliders();
        }
        self.recovery
            .restore(&mut self.section, &mut self.player, &self.colliders)
    }

    pub fn reflection_signal(&self) -> bool {
        self.reflection_signal > 0.0
    }

    pub fn tick_reflection_signal(&mut self, dt: f32) {
        self.reflection_signal = (self.reflection_signal - dt.max(0.0)).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::simulation::SpeedMode;

    fn rebma_checkpoints(state: &mut SceneState) -> usize {
        let center = crate::collision::player_bounds(state.player.position).center();
        let mut activated = 0;
        for event in state.checkpoint_events(center) {
            if let ZoneEvent::Triggered(id) = event {
                activated += usize::from(state.activate_checkpoint(id));
            }
        }
        activated
    }

    fn rebma_after_first_checkpoint() -> SceneState {
        let mut state = SceneState::new(SceneKind::Rebma, false);
        for node in 0..=40 {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        for x in [-34.0, -45.0] {
            state.player.position = Vec3::new(x, 0.0, 0.0);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        assert_eq!(rebma_checkpoints(&mut state), 1);
        state
    }

    fn rebma_after_second_veil() -> SceneState {
        let mut state = rebma_after_first_checkpoint();
        for node in 42..=crate::rebma_path_data::FINAL_START {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
            rebma_checkpoints(&mut state);
        }
        state
    }

    fn rebma_at_center() -> SceneState {
        let mut state = rebma_after_second_veil();
        for node in crate::rebma_path_data::FINAL_START + 1..crate::rebma_path_data::POINTS.len() {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        state
    }

    #[test]
    fn rebma_second_checkpoint_preserves_pose_and_rejects_an_earlier_point() {
        let mut state = rebma_after_first_checkpoint();
        state.player.position = crate::rebma_level::FINAL_CHECKPOINT_POSITION;
        assert_eq!(rebma_checkpoints(&mut state), 0);
        assert!(!state.activate_checkpoint(ZoneId(1)));
        assert!(!state.activate_checkpoint(ZoneId(2)));
        state.yaw = 0.7;
        state.pitch = -0.9;
        for node in 42..=crate::rebma_path_data::FINAL_START {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
            rebma_checkpoints(&mut state);
        }
        let saved = state.recovery.pose();
        assert_eq!(
            saved.position,
            crate::rebma_level::FINAL_CHECKPOINT_POSITION
        );
        assert_eq!((saved.yaw, saved.pitch), (0.7, -0.9));
        state.yaw = -2.0;
        state.pitch = -1.0;
        assert!(!state.activate_checkpoint(ZoneId(0)));
        assert!(!state.activate_checkpoint(ZoneId(1)));
        for _ in 0..2 {
            state.player.position += Vec3::Z * 4.0;
            assert!(state.tick_rebma(0.51));
            assert_eq!(state.restore_player(), saved);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
            assert_eq!(state.recovery.pose(), saved);
        }
    }

    #[test]
    fn rebma_center_rejects_a_cut_before_the_third_veil() {
        for mut state in [
            SceneState::new(SceneKind::Rebma, false),
            rebma_after_second_veil(),
        ] {
            state.player.position = crate::rebma_level::CENTER_POSITION;
            state.tick_rebma(0.0);
            assert!(!state.rebma.as_ref().unwrap().all_veils_passed());
            assert!(!state.exit_available());
            assert_eq!(state.exit_request(true, true), None);
        }
    }

    #[test]
    fn rebma_center_waits_for_a_fresh_e_and_exits_once() {
        let mut state = rebma_after_second_veil();
        assert_eq!(state.exit_request(true, true), None);
        for node in crate::rebma_path_data::FINAL_START + 1..crate::rebma_path_data::POINTS.len() {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
            assert_eq!(state.exit_request(true, true), None);
        }
        assert!(state.exit_available());
        state.exit_request(true, false);
        state.exit_request(false, true);
        assert_eq!(state.exit_request(true, true), None);
        state.exit_request(true, false);
        state.player.position += Vec3::X * 0.9;
        assert!(!state.exit_available());
        assert_eq!(state.exit_request(true, true), None);
        state.player.position = crate::rebma_level::CENTER_POSITION;
        assert!(state.exit_available());
        assert_eq!(state.exit_request(true, true), None);
        state.exit_request(true, false);
        assert_eq!(state.exit_request(true, true), Some(SceneKind::Demo));
        assert_eq!(state.exit_request(true, true), None);
    }

    #[test]
    fn rebma_return_from_the_center_requires_repeating_only_the_last_veil() {
        let mut state = rebma_at_center();
        assert!(state.exit_available());
        let saved = state.restore_player();
        assert_eq!(
            saved.position,
            crate::rebma_level::path_position(crate::rebma_path_data::THIRD_APPROACH)
        );
        assert!(!state.rebma.as_ref().unwrap().all_veils_passed());
        assert!(!state.exit_available());
        for node in crate::rebma_path_data::THIRD_APPROACH + 1..crate::rebma_path_data::POINTS.len()
        {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        assert!(state.exit_available());
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert!(!fresh.rebma.as_ref().unwrap().all_veils_passed());
        assert!(!fresh.exit_available());
    }

    #[test]
    fn rebma_spiral_failure_preserves_the_final_start_and_a_new_load_clears_it() {
        use crate::rebma_path_data::FINAL_START;

        let mut state = rebma_after_second_veil();
        let saved = state.recovery.pose();
        assert_eq!(
            saved.position,
            crate::rebma_level::path_position(FINAL_START)
        );
        for node in FINAL_START + 1..=126 {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        state.player.position += Vec3::X * 2.0;
        assert!(state.tick_rebma(0.51));
        assert_eq!(state.restore_player(), saved);
        assert!(!state.tick_rebma(FixedClock::STEP as f32));
        assert_eq!(state.recovery.pose(), saved);
        assert!(!state.activate_checkpoint(ZoneId(0)));
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert_eq!(fresh.recovery.pose().position, fresh.start_position);
        assert!(!fresh.rebma.as_ref().unwrap().checkpoint_available(0));
    }

    #[test]
    fn rebma_final_spiral_and_veil_can_be_walked_with_effort_and_retried_locally() {
        use crate::rebma_path_data::{
            FINAL_START, POINTS, THIRD_APPROACH, THIRD_VEIL_END, THIRD_VEIL_START,
        };

        let mut state = rebma_after_second_veil();
        let dt = FixedClock::STEP as f32;
        state.effort_input(true, true);
        let mut used_effort = false;
        let mut depleted = false;
        for node in FINAL_START + 1..POINTS.len() {
            let target = crate::rebma_level::path_position(node);
            let mut reached = false;
            for _ in 0..1200 {
                let delta = target - state.player.position;
                if delta.length() < 0.12 {
                    reached = true;
                    break;
                }
                state.fixed_update_player(delta.normalize(), SpeedMode::Precise, dt);
                assert!(
                    !state.tick_rebma(dt),
                    "ложный срыв в {:?}",
                    state.player.position
                );
                let reading = state.rebma.as_ref().unwrap().effort.reading();
                if (THIRD_VEIL_START..=THIRD_VEIL_END).contains(&node) {
                    used_effort |= reading.active;
                    depleted |= reading.fraction == 0.0;
                }
            }
            assert!(reached, "недостижимый узел {node}: {target:?}");
            if node == THIRD_APPROACH {
                assert_eq!(state.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
            }
        }
        assert!(used_effort && depleted);
        assert!(state.rebma.as_ref().unwrap().effort.reading().fraction > 0.0);
        state.player.position += Vec3::Z * 3.0;
        assert!(state.tick_rebma(0.51));
        let saved = state.restore_player();
        assert_eq!(
            saved.position,
            crate::rebma_level::path_position(THIRD_APPROACH)
        );
        assert_eq!(state.player.horizontal_velocity, Vec3::ZERO);
        assert_eq!(state.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
        assert!(!state.tick_rebma(dt));
        assert_eq!(state.recovery.pose(), saved);
        assert!(!state.activate_checkpoint(ZoneId(0)));
    }

    #[test]
    fn rebma_tight_bend_failure_preserves_the_first_checkpoint() {
        let mut state = rebma_after_first_checkpoint();
        let saved = state.recovery.pose();
        for node in 42..=50 {
            state.player.position = crate::rebma_level::path_position(node);
            assert!(!state.tick_rebma(FixedClock::STEP as f32));
        }
        state.player.position += Vec3::X * 3.0;
        assert!(state.tick_rebma(0.51));
        assert_eq!(state.restore_player(), saved);
        assert_eq!(saved.position, crate::rebma_level::CHECKPOINT_POSITION);
        assert!(!state.activate_checkpoint(ZoneId(0)));
        assert!(state.rebma.as_ref().unwrap().checkpoint_available(0));
    }

    #[test]
    fn rebma_second_veil_can_be_walked_with_effort_and_retried_from_its_approach() {
        use crate::rebma_path_data::{SECOND_APPROACH, SECOND_VEIL_END, SECOND_VEIL_START};

        let mut state = rebma_after_first_checkpoint();
        let dt = FixedClock::STEP as f32;
        state.effort_input(true, true);
        let mut used_effort = false;
        let mut depleted = false;
        for node in 42..=SECOND_VEIL_END {
            let target = crate::rebma_level::path_position(node);
            let mut reached = false;
            for _ in 0..900 {
                let delta = target - state.player.position;
                if delta.length() < 0.12 {
                    reached = true;
                    break;
                }
                state.fixed_update_player(delta.normalize(), SpeedMode::Precise, dt);
                assert!(
                    !state.tick_rebma(dt),
                    "ложный срыв в {:?}",
                    state.player.position
                );
                let path = state.rebma.as_ref().unwrap();
                if node >= SECOND_VEIL_START && path.resistance_at(state.player.position) {
                    used_effort |= path.effort.reading().active;
                    depleted |= path.effort.reading().fraction == 0.0;
                }
                rebma_checkpoints(&mut state);
            }
            assert!(reached, "недостижимый узел {node}: {target:?}");
            if node == SECOND_APPROACH {
                assert_eq!(state.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
            }
        }
        assert!(used_effort && depleted);
        for _ in 0..20 {
            state.fixed_update_player(Vec3::X, SpeedMode::Precise, dt);
            assert!(!state.tick_rebma(dt));
        }
        assert!(state.rebma.as_ref().unwrap().effort.reading().fraction > 0.0);
        state.player.position += Vec3::Z * 3.0;
        assert!(state.tick_rebma(0.51));
        let pose = state.restore_player();
        assert_eq!(
            pose.position,
            crate::rebma_level::path_position(SECOND_APPROACH)
        );
        assert_eq!(state.player.horizontal_velocity, Vec3::ZERO);
        assert_eq!(state.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
        assert!(!state.activate_checkpoint(ZoneId(0)));
        assert!(!state.tick_rebma(dt));
        assert_eq!(state.recovery.pose(), pose);
    }

    fn tir_step(state: &mut SceneState, movement: Vec3, jump: bool) {
        let dt = FixedClock::STEP as f32;
        state
            .player
            .fixed_update(movement, jump, SpeedMode::Normal, dt, &state.colliders);
        assert!(!state.tick_tir(dt), "истёк локальный отсчёт");
        assert!(
            !crate::tir_level::fell_below_scene(state.player.position),
            "падение: {:?}",
            state.player.position
        );
        let center = crate::collision::player_bounds(state.player.position).center();
        for event in state.checkpoint_set.update(center) {
            if let crate::zone::ZoneEvent::Triggered(id) = event {
                state.activate_checkpoint(id);
            }
        }
    }

    fn tir_walk_x(state: &mut SceneState, target: f32, grounded: bool) {
        for _ in 0..300 {
            if state.player.position.x <= target {
                return;
            }
            tir_step(state, -Vec3::X, false);
            if grounded {
                assert!(
                    state.player.grounded,
                    "потеря опоры: {:?}, лифт {:?}, плита {:?}",
                    state.player.position,
                    state
                        .tir
                        .as_ref()
                        .map(TirState::lift_block)
                        .map(|block| block.center),
                    state
                        .tir
                        .as_ref()
                        .map(TirState::moving_block)
                        .map(|block| block.center)
                );
            }
        }
        panic!("недостижим x={target}: {:?}", state.player.position);
    }

    fn tir_wait_for_phase(state: &mut SceneState, index: usize) {
        let mut saw_absent = false;
        for _ in 0..300 {
            let phase = state.tir.as_ref().expect("сцена Тира").phase_at(index);
            saw_absent |= phase == crate::tir::PlatformPhase::Absent;
            if saw_absent && phase == crate::tir::PlatformPhase::Stable {
                return;
            }
            tir_step(state, Vec3::ZERO, false);
            assert!(state.player.grounded);
        }
        panic!("цикл фазовой опоры {index} не восстановился");
    }

    #[test]
    fn rebma_checkpoint_rejects_shortcuts_and_preserves_pose_after_crossing() {
        let mut state = SceneState::new(SceneKind::Rebma, false);
        let dt = FixedClock::STEP as f32;
        state.player.position = crate::rebma_level::CHECKPOINT_POSITION;
        assert!(!state.activate_checkpoint(ZoneId(0)));
        assert_eq!(rebma_checkpoints(&mut state), 0);
        assert_eq!(state.recovery.pose().position, state.start_position);
        for point in crate::rebma_path_data::POINTS.iter().take(41) {
            state.player.position = Vec3::new(point[0], 0.0, point[1]);
            assert!(!state.tick_rebma(dt));
        }
        state.yaw = 0.4;
        state.pitch = -0.95;
        state.effort_input(true, true);
        let mut activated = 0;
        for _ in 0..600 {
            state.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
            assert!(!state.tick_rebma(dt));
            activated += rebma_checkpoints(&mut state);
            if activated > 0 {
                break;
            }
        }
        assert_eq!(activated, 1, "ранний срез не расходует однократное событие");
        let saved = state.recovery.pose();
        assert_eq!(saved.position, crate::rebma_level::CHECKPOINT_POSITION);
        assert_eq!((saved.yaw, saved.pitch), (0.4, -0.95));
        state.yaw = -2.0;
        state.pitch = -1.0;
        state.player.position = Vec3::new(-43.5, 0.0, 0.0);
        rebma_checkpoints(&mut state);
        state.player.position = saved.position;
        assert_eq!(rebma_checkpoints(&mut state), 0);
        assert!(!state.activate_checkpoint(ZoneId(0)));
        state.tick_rebma(dt);
        assert_eq!(state.recovery.pose(), saved);
        for _ in 0..2 {
            state.player.position += Vec3::Z * 4.0;
            assert!(state.tick_rebma(0.51));
            assert_eq!(state.restore_player(), saved);
            assert_eq!(state.player.horizontal_velocity, Vec3::ZERO);
            assert_eq!(state.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
            assert!(!state.tick_rebma(dt));
        }
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert_eq!(fresh.recovery.pose().position, fresh.start_position);
        assert!(!fresh.rebma.as_ref().unwrap().checkpoint_available(0));
    }

    #[test]
    fn rebma_effort_changes_speed_and_return_requires_a_fresh_hold() {
        let mut state = SceneState::new(SceneKind::Rebma, false);
        assert!(state.rebma.as_ref().unwrap().energy_reading().is_none());
        let dt = FixedClock::STEP as f32;
        for point in crate::rebma_path_data::POINTS.iter().take(41) {
            state.player.position = Vec3::new(point[0], 0.0, point[1]);
            assert!(!state.tick_rebma(dt));
        }
        state.player.position = Vec3::new(-33.0, 0.0, 0.0);
        state.tick_rebma(dt);
        state.effort_input(true, true);
        for _ in 0..15 {
            state.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
        }
        assert!((state.player.horizontal_velocity.length() - 7.0).abs() < 0.001);
        let energy = state.rebma.as_ref().unwrap().energy_reading().unwrap();
        assert!(energy.active && energy.fraction < 1.0);
        state.effort_input(false, true);
        assert_eq!(
            state
                .pause
                .frame_steps(&mut state.clock, 10.0, false, false),
            None
        );
        assert_eq!(
            state
                .rebma
                .as_ref()
                .unwrap()
                .energy_reading()
                .unwrap()
                .fraction,
            energy.fraction
        );
        state.effort_input(true, true);
        for _ in 0..10 {
            state.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
        }
        assert!((state.player.horizontal_velocity.length() - 2.45).abs() < 0.001);
        state.restore_player();
        assert_eq!(state.player.position, Vec3::new(-32.0, 0.0, 0.0));
        assert_eq!(
            state
                .rebma
                .as_ref()
                .unwrap()
                .energy_reading()
                .unwrap()
                .fraction,
            1.0
        );
        state.player.position = Vec3::new(-33.0, 0.0, 0.0);
        state.effort_input(true, true);
        for _ in 0..10 {
            state.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
        }
        assert!(
            !state
                .rebma
                .as_ref()
                .unwrap()
                .energy_reading()
                .unwrap()
                .active
        );
        state.effort_input(true, false);
        state.effort_input(true, true);
        state.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
        assert!(
            state
                .rebma
                .as_ref()
                .unwrap()
                .energy_reading()
                .unwrap()
                .active
        );
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert!(fresh.rebma.as_ref().unwrap().energy_reading().is_none());
        assert_eq!(fresh.rebma.as_ref().unwrap().effort.reading().fraction, 1.0);
    }

    #[test]
    fn rebma_demo_depletes_energy_before_exit_and_recovers_on_the_safe_end() {
        let dt = FixedClock::STEP as f32;
        for mode in [SpeedMode::Normal, SpeedMode::Precise] {
            let mut state = SceneState::new(SceneKind::Rebma, false);
            for point in crate::rebma_path_data::POINTS.iter().take(41) {
                state.player.position = Vec3::new(point[0], 0.0, point[1]);
                assert!(!state.tick_rebma(dt));
            }
            state.effort_input(true, true);
            let mut depleted_inside = false;
            let mut slowed_after_depletion = false;
            for _ in 0..3000 {
                state.fixed_update_player(-Vec3::X, mode, dt);
                assert!(!state.tick_rebma(dt));
                let path = state.rebma.as_ref().unwrap();
                if path.resistance_at(state.player.position)
                    && path.effort.reading().fraction == 0.0
                {
                    depleted_inside = true;
                    slowed_after_depletion |= (state.player.horizontal_velocity.length()
                        - mode.max_speed() * crate::rebma_effort::RESISTED_SPEED)
                        .abs()
                        < 0.001;
                }
                if state.player.position.x <= -44.9 {
                    break;
                }
            }
            assert!(depleted_inside, "запас должен закончиться внутри зоны");
            assert!(
                slowed_after_depletion,
                "пустой запас возвращает медленный ход"
            );
            assert!(
                state.player.position.x <= -44.9,
                "безопасный конец достижим"
            );
            assert!(state.rebma.as_ref().unwrap().effort.reading().fraction > 0.0);
            assert!((state.player.horizontal_velocity.length() - mode.max_speed()).abs() < 0.001);
            assert_eq!(state.player.position.y, 0.0);
        }
    }

    #[test]
    fn resistance_slows_both_walk_modes_and_clears_after_exit_or_return() {
        let dt = FixedClock::STEP as f32;
        for mode in [SpeedMode::Normal, SpeedMode::Precise] {
            let mut state = SceneState::new(SceneKind::Rebma, false);
            for point in crate::rebma_path_data::POINTS.iter().take(41) {
                state.player.position = Vec3::new(point[0], 0.0, point[1]);
                assert!(!state.tick_rebma(dt));
            }
            state.player.position = Vec3::new(-33.0, 0.0, 0.0);
            assert!(!state.tick_rebma(dt));
            let path = state.rebma.as_ref().unwrap();
            assert!(path.resistance_at(state.player.position));
            for _ in 0..30 {
                state.fixed_update_player(-Vec3::X, mode, dt);
                assert!(!state.tick_rebma(dt));
            }
            assert!(
                (state.player.horizontal_velocity.length() - mode.max_speed() * 0.35).abs() < 0.001
            );
            assert_eq!(state.player.position.y, 0.0);
            state.player.position = Vec3::new(-42.6, 0.0, 0.0);
            assert!(!state.tick_rebma(dt));
            for _ in 0..10 {
                state.fixed_update_player(-Vec3::X, mode, dt);
            }
            assert!((state.player.horizontal_velocity.length() - mode.max_speed()).abs() < 0.001);
            state.restore_player();
            assert_eq!(state.player.position, Vec3::new(-32.0, 0.0, 0.0));
            assert!(
                !state
                    .rebma
                    .as_ref()
                    .unwrap()
                    .resistance_at(state.player.position)
            );
            assert_eq!(state.player.horizontal_velocity, Vec3::ZERO);
        }
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert!(
            !fresh
                .rebma
                .as_ref()
                .unwrap()
                .resistance_at(fresh.player.position)
        );
        let mut course = SceneState::new(SceneKind::Course, false);
        for _ in 0..15 {
            course.fixed_update_player(-Vec3::X, SpeedMode::Normal, dt);
        }
        assert!(course.player.horizontal_velocity.length() > 6.9);
    }

    #[test]
    fn rebma_route_can_be_walked_and_failure_keeps_the_last_local_anchor() {
        let mut state = SceneState::new(SceneKind::Rebma, false);
        let dt = FixedClock::STEP as f32;
        for point in crate::rebma_path_data::POINTS.iter().skip(1) {
            let target = Vec3::new(point[0], 0.0, point[1]);
            let mut reached = false;
            let slowest_speed =
                SpeedMode::Precise.max_speed() * crate::rebma_effort::RESISTED_SPEED;
            let max_steps = ((target - state.player.position).length() / (slowest_speed * dt))
                .ceil() as usize
                + 60;
            for _ in 0..max_steps {
                let delta = target - state.player.position;
                if delta.length() < 0.12 {
                    reached = true;
                    break;
                }
                state.fixed_update_player(delta.normalize(), SpeedMode::Precise, dt);
                assert!(
                    !state.tick_rebma(dt),
                    "false path failure at {:?}",
                    state.player.position
                );
                rebma_checkpoints(&mut state);
            }
            assert!(reached, "unreachable point {target:?}");
        }
        let anchor = state.recovery.pose();
        assert!(state.exit_available(), "полный проход открывает центр");
        let approach = crate::rebma_path_data::POINTS[crate::rebma_path_data::THIRD_APPROACH];
        assert_eq!(anchor.position, Vec3::new(approach[0], 0.0, approach[1]));
        state.player.position += Vec3::Z * 5.0;
        assert!(!state.tick_rebma(0.5));
        assert!(state.tick_rebma(0.01));
        let restored = state.restore_player();
        assert_eq!(restored, anchor);
        assert_eq!(state.player.position, anchor.position);
        assert!(!state.tick_rebma(dt));
        assert_eq!(state.kind.camera_mode(), CameraMode::Labyrinth);
        assert_eq!(
            SceneState::new(SceneKind::Rebma, false)
                .recovery
                .pose()
                .position,
            crate::rebma_level::START_POSITION
        );
        assert!(SceneState::new(SceneKind::Course, false).rebma.is_none());
    }

    #[test]
    fn rebma_recovery_restores_pose_and_new_scene_restores_normal_camera() {
        let mut hall = SceneState::new(SceneKind::Rebma, false);
        let start = hall.recovery.pose();
        hall.player.position += Vec3::new(-8.0, 0.0, 2.0);
        hall.jump_input.sample(true);
        let restored = hall.restore_player();
        assert_eq!(restored, start);
        assert_eq!(hall.player.position, start.position);
        assert!(hall.player.grounded);
        hall.fixed_update_player(Vec3::ZERO, SpeedMode::Normal, FixedClock::STEP as f32);
        assert_eq!(hall.player.position.y, start.position.y);
        assert_eq!(hall.kind.camera_mode(), CameraMode::Labyrinth);
        for kind in [
            SceneKind::Course,
            SceneKind::Reflections,
            SceneKind::Kolvir,
            SceneKind::Tir,
            SceneKind::Demo,
        ] {
            let loaded = SceneState::new(kind, false);
            assert_eq!(loaded.kind.camera_mode(), CameraMode::Normal);
            assert!(loaded.initial_direction.y.asin() > -50.0_f32.to_radians());
        }
    }

    #[test]
    fn rebma_walks_without_jump_and_does_not_change_other_scenes() {
        let mut hall = SceneState::new(SceneKind::Rebma, false);
        let start = hall.player.position;
        for step in 0..60 {
            hall.jump_input.sample(step % 2 == 0);
            hall.fixed_update_player(
                -Vec3::X,
                crate::simulation::SpeedMode::Normal,
                FixedClock::STEP as f32,
            );
            assert_eq!(hall.player.position.y, start.y);
            assert!(hall.player.grounded);
            assert_eq!(hall.player.vertical_velocity, 0.0);
        }
        assert!(hall.player.position.x < start.x - 3.0);
        assert!(!hall.exit_available());
        assert!(hall.reflection().is_none());
        let mut course = SceneState::new(SceneKind::Course, false);
        course.jump_input.sample(true);
        course.fixed_update_player(
            Vec3::ZERO,
            crate::simulation::SpeedMode::Normal,
            FixedClock::STEP as f32,
        );
        assert!(course.player.position.y > course.start_position.y);
        assert!(course.player.vertical_velocity > 0.0);
        let fresh = SceneState::new(SceneKind::Rebma, false);
        assert_eq!(fresh.player.position, start);
        assert_eq!(fresh.recovery.pose().position, start);
    }

    #[test]
    fn reflection_switch_is_edge_triggered_and_keeps_player_motion() {
        let mut state = SceneState::new(SceneKind::Demo, false);
        state.player.horizontal_velocity = Vec3::new(1.0, 0.0, 0.0);
        state.player.vertical_velocity = 2.0;
        assert_eq!(state.reflection(), Some(Reflection::Amber));
        assert_eq!(
            state.reflection_request(true, true),
            Some(SwitchResult::Switched)
        );
        assert_eq!(state.reflection(), Some(Reflection::Shadow));
        assert_eq!(state.reflection_request(true, true), None);
        assert_eq!(state.player.horizontal_velocity, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(state.player.vertical_velocity, 2.0);

        state.reflection_request(true, false);
        assert_eq!(
            state.reflection_request(true, true),
            Some(SwitchResult::Switched)
        );
        assert_eq!(state.reflection(), Some(Reflection::Amber));

        let mut course = SceneState::new(SceneKind::Course, false);
        assert_eq!(course.reflection(), None);
        assert_eq!(course.reflection_request(true, true), None);
    }

    #[test]
    fn reflection_switch_replaces_only_conditional_colliders() {
        let mut state = SceneState::new(SceneKind::Demo, false);
        let amber_step = Vec3::new(1.4, 0.5, -2.4);
        let shadow_step = Vec3::new(1.4, 0.5, 2.4);
        assert!(crate::collision::has_support(amber_step, &state.colliders));
        assert!(!crate::collision::has_support(
            shadow_step,
            &state.colliders
        ));
        state.reflection_request(true, true);
        assert!(!crate::collision::has_support(amber_step, &state.colliders));
        assert!(crate::collision::has_support(shadow_step, &state.colliders));
    }

    #[test]
    fn reflection_switch_is_refused_inside_a_new_obstacle() {
        let mut state = SceneState::new(SceneKind::Demo, false);
        state.player.position = Vec3::new(-7.5, 0.0, 0.0);
        assert_eq!(
            state.reflection_request(true, true),
            Some(SwitchResult::Blocked)
        );
        assert_eq!(state.reflection(), Some(Reflection::Amber));
        assert!(state.reflection_signal());
        state.tick_reflection_signal(REFLECTION_SIGNAL_SECONDS);
        assert!(!state.reflection_signal());

        state.reflection_request(true, false);
        state.player.position = Vec3::new(-5.5, 0.0, 0.0);
        assert_eq!(
            state.reflection_request(true, true),
            Some(SwitchResult::Switched)
        );
        assert_eq!(state.reflection(), Some(Reflection::Shadow));
    }

    #[test]
    fn tir_return_restores_bridge_before_spawning_player() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        let active_count = state.colliders.len();
        state.tick_tir(2.0);
        assert_eq!(state.colliders.len(), active_count - 1);
        state.player.position = Vec3::new(-12.0, -4.1, 0.0);
        let pose = state.restore_player();
        assert_eq!(pose.position, crate::tir_level::START_POSITION);
        assert_eq!(state.player.position, pose.position);
        assert_eq!(state.colliders.len(), active_count);
        assert_eq!(
            state.tir.as_ref().map(|tir| tir.phase_at(0)),
            Some(crate::tir::PlatformPhase::Stable)
        );
    }

    #[test]
    fn tir_balcony_checkpoint_restores_all_phase_groups() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        assert!(state.activate_checkpoint(ZoneId(0)));
        state.tick_tir(2.0);
        let pose = state.restore_player();
        assert_eq!(pose.position, crate::tir_level::CHECKPOINT_POSITIONS[0]);
        assert_eq!(
            state.tir.as_ref().map(|tir| tir.phase_at(0)),
            Some(crate::tir::PlatformPhase::Stable)
        );
        assert!(crate::collision::has_support(
            state.player.position,
            &state.colliders
        ));
    }

    #[test]
    fn failed_lift_boarding_returns_to_lower_balcony() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        assert!(state.activate_checkpoint(ZoneId(0)));
        assert!(state.activate_checkpoint(ZoneId(1)));
        state.player.position = Vec3::new(-86.5, -10.0, 0.0);
        state.tick_tir(2.0);
        state.restore_player();
        assert_eq!(
            state.player.position,
            crate::tir_level::CHECKPOINT_POSITIONS[1]
        );
        assert_eq!(
            state.tir.as_ref().map(|tir| tir.lift_block().center),
            Some(crate::tir_level::LIFT_START.center)
        );
        assert!(crate::collision::has_support(
            state.player.position,
            &state.colliders
        ));
    }

    #[test]
    fn tower_fall_restores_on_permanent_upper_balcony() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        for id in 0..3 {
            assert!(state.activate_checkpoint(ZoneId(id)));
        }
        state.player.position = Vec3::new(-107.25, -10.0, 0.2);
        state.tick_tir(2.0);
        state.restore_player();
        assert_eq!(
            state.player.position,
            crate::tir_level::CHECKPOINT_POSITIONS[2]
        );
        assert!(crate::collision::has_support(
            state.player.position,
            &state.colliders
        ));
    }

    #[test]
    fn expired_tir_timer_returns_to_checkpoint_before_trial() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        for id in 0..4 {
            assert!(state.activate_checkpoint(ZoneId(id)));
        }
        state.player.position = Vec3::new(-115.0, 2.5, 1.2);
        assert!(!state.tick_tir(0.25));
        assert_eq!(
            state.tir.as_ref().and_then(TirState::timer_remaining),
            Some(crate::tir_level::TIMER_SECONDS - 0.25)
        );
        assert!(state.tick_tir(crate::tir_level::TIMER_SECONDS));
        state.restore_player();
        assert_eq!(
            state.player.position,
            crate::tir_level::CHECKPOINT_POSITIONS[3]
        );
        assert_eq!(state.tir.as_ref().and_then(TirState::timer_remaining), None);
        assert!(crate::collision::has_support(
            state.player.position,
            &state.colliders
        ));
    }

    #[test]
    fn course_exit_requires_a_new_press_inside_the_circle() {
        let mut state = SceneState::new(SceneKind::Course, false);
        assert_eq!(state.exit_request(true, true), None);
        state.player.position = world::EXIT_CENTER + Vec3::new(1.8, 0.0, 1.8);
        assert!(!state.exit_available());
        state.player.position = world::EXIT_CENTER;
        assert!(state.exit_available());
        assert_eq!(state.exit_request(true, true), None);
        state.exit_request(true, false);
        state.player.position = world::EXIT_CENTER + Vec3::X * 3.0;
        assert!(!state.exit_available());
        assert_eq!(state.exit_request(true, true), None);
        state.player.position = world::EXIT_CENTER;
        assert_eq!(state.exit_request(false, true), None);
        assert_eq!(state.exit_request(true, true), None);
        state.exit_request(true, false);
        assert_eq!(state.exit_request(true, true), Some(SceneKind::Demo));
        assert_eq!(state.exit_request(true, true), None);

        let mut demo = SceneState::new(SceneKind::Demo, false);
        demo.player.position = world::EXIT_CENTER;
        assert_eq!(demo.exit_request(true, true), None);

        let mut reflections = SceneState::new(SceneKind::Reflections, false);
        reflections.player.position = crate::reflection_level::EXIT_CENTER;
        reflections.exit_request(true, false);
        assert_eq!(
            reflections.exit_request(true, true),
            Some(SceneKind::Kolvir)
        );

        let mut kolvir = SceneState::new(SceneKind::Kolvir, false);
        kolvir.player.position = crate::kolvir_level::EXIT_CENTER;
        kolvir.exit_request(true, false);
        assert_eq!(kolvir.exit_request(true, true), Some(SceneKind::Tir));
        assert_eq!(kolvir.exit_request(true, true), None);
    }

    #[test]
    fn tir_exit_waits_for_dawn_show_and_transitions_once() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        let trigger = Vec3::new(-115.0, 2.5, 1.2);
        state.player.position = trigger;
        assert!(!state.tick_tir(0.0));
        state.player.position = crate::tir_level::TIMER_FINISH.center().with_y(2.5);
        assert!(!state.tick_tir(0.0));
        state.player.position = crate::tir_level::EXIT_CENTER;
        assert!(!state.exit_available());
        assert!(state.tir.as_ref().is_some_and(TirState::completion_showing));
        assert_eq!(state.exit_request(true, true), None);
        assert!(!state.tick_tir(1.7));
        assert!(state.exit_available());
        assert_eq!(state.tir.as_ref().and_then(TirState::timer_remaining), None);
        assert!(state.tir.as_ref().is_some_and(|tir| {
            (0..crate::tir_level::DAWN_GALLERY.len())
                .all(|index| tir.gallery_phase(index) == crate::tir::PlatformPhase::Absent)
        }));
        state.exit_request(true, false);
        assert_eq!(state.exit_request(true, true), Some(SceneKind::Rebma));
        assert_eq!(state.exit_request(true, true), None);
    }

    #[test]
    fn tir_chapter_connects_all_trials_from_entrance_to_exit() {
        let mut state = SceneState::new(SceneKind::Tir, false);
        tir_walk_x(&mut state, -9.3, true);
        for (index, island_x) in [(0, -19.0), (1, -28.5), (2, -38.5)] {
            tir_wait_for_phase(&mut state, index);
            tir_walk_x(&mut state, island_x, true);
        }
        assert_eq!(
            state.recovery.pose().position,
            crate::tir_level::CHECKPOINT_POSITIONS[0]
        );
        tir_walk_x(&mut state, -43.75, true);
        let mut fell = false;
        for _ in 0..240 {
            let dt = FixedClock::STEP as f32;
            state
                .player
                .fixed_update(Vec3::ZERO, false, SpeedMode::Normal, dt, &state.colliders);
            state.tick_tir(dt);
            if crate::tir_level::fell_below_scene(state.player.position) {
                fell = true;
                state.restore_player();
                let center = crate::collision::player_bounds(state.player.position).center();
                state.checkpoint_set.reset_at(center);
                break;
            }
        }
        assert!(fell, "платформа от касания не вызвала повторную попытку");
        assert_eq!(
            state.player.position,
            crate::tir_level::CHECKPOINT_POSITIONS[0]
        );
        assert!(state.player.grounded);
        tir_walk_x(&mut state, -72.5, true);

        // Движущаяся плита приходит к отмеченному ближнему краю; посадка и
        // поездка проходят в том же состоянии главы, без перезагрузки сцены.
        let mut saw_mover_far = false;
        for _ in 0..600 {
            let x = state
                .tir
                .as_ref()
                .expect("сцена Тира")
                .moving_block()
                .center
                .x;
            saw_mover_far |= x <= crate::tir_level::MOVING_END_X;
            if saw_mover_far && (x - crate::tir_level::MOVING_START.center.x).abs() < 0.001 {
                break;
            }
            tir_step(&mut state, Vec3::ZERO, false);
        }
        tir_walk_x(&mut state, -75.7, true);
        for _ in 0..300 {
            if state
                .tir
                .as_ref()
                .expect("сцена Тира")
                .moving_block()
                .center
                .x
                <= crate::tir_level::MOVING_END_X
            {
                break;
            }
            tir_step(&mut state, Vec3::ZERO, false);
            assert!(state.player.grounded);
        }
        tir_walk_x(&mut state, -83.0, true);
        assert_eq!(
            state.recovery.pose().position,
            crate::tir_level::CHECKPOINT_POSITIONS[1]
        );

        let mut saw_lift_above = false;
        for _ in 0..600 {
            let y = state
                .tir
                .as_ref()
                .expect("сцена Тира")
                .lift_block()
                .center
                .y;
            saw_lift_above |= y > crate::tir_level::LIFT_START.center.y + 0.5;
            if saw_lift_above && (y - crate::tir_level::LIFT_START.center.y).abs() < 0.001 {
                break;
            }
            tir_step(&mut state, Vec3::ZERO, false);
        }
        tir_walk_x(&mut state, -86.5, true);
        for _ in 0..300 {
            if state.player.position.y >= 2.5 {
                break;
            }
            tir_step(&mut state, Vec3::ZERO, false);
            assert!(state.player.grounded);
        }
        assert!(state.player.position.y >= 2.5, "лифт не поднял Корвина");
        tir_walk_x(&mut state, -91.0, true);
        assert_eq!(
            state.recovery.pose().position,
            crate::tir_level::CHECKPOINT_POSITIONS[2]
        );

        for _ in 0..90 {
            if state.player.position.z <= -1.6 {
                break;
            }
            tir_step(&mut state, -Vec3::Z, false);
            assert!(state.player.grounded);
        }
        tir_wait_for_phase(&mut state, 3);
        tir_walk_x(&mut state, -92.5, true);
        tir_step(&mut state, -Vec3::X, true);
        for _ in 0..90 {
            if state.player.position.x <= -102.5 && state.player.grounded {
                break;
            }
            tir_step(&mut state, -Vec3::X, false);
        }
        assert!(
            state.player.position.x <= -102.5 && state.player.grounded,
            "первый прыжок между башнями не достиг островка: {:?}",
            state.player.position
        );
        for _ in 0..90 {
            if state.player.position.z >= -1.0 {
                break;
            }
            tir_step(&mut state, Vec3::Z, false);
            assert!(state.player.grounded);
        }
        tir_wait_for_phase(&mut state, 4);
        tir_walk_x(&mut state, -113.0, true);
        for _ in 0..90 {
            if state.player.position.z >= 1.2 {
                break;
            }
            tir_step(&mut state, Vec3::Z, false);
            assert!(state.player.grounded);
        }
        assert_eq!(
            state.recovery.pose().position,
            crate::tir_level::CHECKPOINT_POSITIONS[3]
        );

        let mut jumped = [false; 2];
        for _ in 0..600 {
            let jump = if !jumped[0] && state.player.position.x < -122.4 {
                jumped[0] = true;
                true
            } else if jumped[0] && !jumped[1] && state.player.position.x < -137.7 {
                jumped[1] = true;
                true
            } else {
                false
            };
            tir_step(&mut state, -Vec3::X, jump);
            if state.tir.as_ref().is_some_and(TirState::completion_showing) {
                break;
            }
        }
        assert!(jumped.into_iter().all(|jumped| jumped));
        assert!(state.tir.as_ref().is_some_and(TirState::completion_showing));
        assert_eq!(state.tir.as_ref().and_then(TirState::timer_remaining), None);
        for _ in 0..110 {
            // Во время показа персонаж остаётся на постоянной террасе.
            state.tick_tir(FixedClock::STEP as f32);
        }
        assert!(state.tir.as_ref().is_some_and(TirState::exit_ready));
        tir_walk_x(&mut state, crate::tir_level::EXIT_CENTER.x, true);
        assert!(state.exit_available());
        assert_eq!(state.exit_request(true, true), Some(SceneKind::Rebma));
    }

    #[test]
    fn round_trips_drop_old_checkpoint_events_pause_and_section_changes() {
        let mut loaded = SceneState::new(SceneKind::Course, false);
        for _ in 0..20 {
            loaded.recovery.activate(CheckpointPose {
                position: world::CHECKPOINT_POSITION,
                yaw: 1.0,
                pitch: -0.3,
            });
            loaded.section.update(world::SECTION_EVENT_ZONE.center());
            assert!(loaded.section.changed);
            loaded
                .checkpoint_set
                .update(crate::collision::player_bounds(world::CHECKPOINT_POSITION).center());
            loaded
                .pause
                .frame_steps(&mut loaded.clock, 0.02, true, false);
            loaded
                .pause
                .frame_steps(&mut loaded.clock, 0.02, true, true);
            assert!(loaded.pause.is_paused());
            loaded.hazard_hold = 0.15;
            loaded.hazard_alert = Some(ZoneId(0));
            loaded.return_input.sample(true);

            loaded = SceneState::new(SceneKind::Reflections, true);
            assert_eq!(
                loaded.player.position,
                crate::reflection_level::START_POSITION
            );
            assert_eq!(
                loaded.recovery.pose().position,
                crate::reflection_level::START_POSITION
            );
            assert!(!loaded.timing_demo);
            assert!(!loaded.pause.is_paused());
            assert_eq!(loaded.hazard_hold, 0.0);
            assert!(!loaded.return_input.take());
            assert!(
                loaded
                    .checkpoint_set
                    .update(world::CHECKPOINT_ZONE.center())
                    .is_empty()
            );
            assert!(
                loaded
                    .hazard_set
                    .update(world::HAZARD_AFTER_ASCENT[0].center())
                    .is_empty()
            );
            assert!(crate::collision::has_support(
                loaded.player.position,
                &loaded.colliders
            ));

            loaded = SceneState::new(SceneKind::Course, false);
            assert_eq!(loaded.recovery.pose().position, world::START_POSITION);
            assert!(!loaded.section.changed);
            assert!(!loaded.pause.is_paused());
            assert!(
                loaded
                    .checkpoint_set
                    .update(crate::collision::player_bounds(world::CHECKPOINT_POSITION).center())
                    .contains(&crate::zone::ZoneEvent::Triggered(ZoneId(0)))
            );
        }
    }

    #[test]
    fn reload_of_each_scene_starts_grounded_after_one_simulation_step() {
        for kind in [
            SceneKind::Course,
            SceneKind::Physics,
            SceneKind::Reflections,
            SceneKind::Kolvir,
            SceneKind::Demo,
            SceneKind::Tir,
            SceneKind::Rebma,
        ] {
            let mut loaded = SceneState::new(kind, false);
            loaded.player.fixed_update(
                Vec3::ZERO,
                false,
                crate::simulation::SpeedMode::Normal,
                FixedClock::STEP as f32,
                &loaded.colliders,
            );
            assert!(loaded.player.grounded);
            assert_eq!(loaded.player.position, loaded.start_position);
        }
    }

    #[test]
    fn new_load_has_no_progress_pending_input_or_hazard_delay() {
        let mut previous = SceneState::new(SceneKind::Course, false);
        previous.recovery.activate(CheckpointPose {
            position: world::CHECKPOINT_POSITION,
            yaw: 1.0,
            pitch: -0.3,
        });
        previous.section.update(world::SECTION_EVENT_ZONE.center());
        previous.jump_input.sample(true);
        previous.return_input.sample(true);
        previous.hazard_hold = 0.15;
        previous.hazard_alert = Some(ZoneId(0));
        let mut loaded = SceneState::new(SceneKind::Course, false);
        assert_eq!(loaded.recovery.pose().position, world::START_POSITION);
        assert!(!loaded.section.changed);
        assert!(!loaded.jump_input.take());
        assert!(!loaded.return_input.take());
        assert_eq!(loaded.hazard_hold, 0.0);
        assert_eq!(loaded.hazard_alert, None);
        assert!(!loaded.pause.is_paused());
        assert_eq!(loaded.player.position, world::START_POSITION);
        assert_eq!(loaded.player.horizontal_velocity, Vec3::ZERO);
        assert_eq!(loaded.player.vertical_velocity, 0.0);
    }

    #[test]
    fn diagnostic_scene_does_not_run_course_zones() {
        let mut loaded = SceneState::new(SceneKind::Physics, true);
        assert!(
            loaded
                .zone_set
                .update(world::TUTORIAL_EVENT_ZONE.center())
                .is_empty()
        );
        assert!(
            loaded
                .checkpoint_set
                .update(world::CHECKPOINT_ZONE.center())
                .is_empty()
        );
        assert!(
            loaded
                .hazard_set
                .update(world::HAZARD_AFTER_ASCENT[0].center())
                .is_empty()
        );
        loaded.section.update(world::SECTION_EVENT_ZONE.center());
        assert!(!loaded.section.changed);
        assert_eq!(
            loaded.recovery.pose().position,
            world::TIMING_START_POSITION
        );
    }

    #[test]
    fn kolvir_restore_rebuilds_a_broken_crumbling_step() {
        let mut state = SceneState::new(SceneKind::Kolvir, false);
        state.player.position = crate::kolvir_level::CHECKPOINT_POSITIONS[0];
        assert!(state.activate_checkpoint(ZoneId(0)));
        let step = crate::kolvir_level::crumbling_steps()[0].geometry;
        state.player.position = step.center.with_y(step.bounds().max.y);
        state.player.grounded = true;
        assert!(state.tick_kolvir(0.1).changed);
        assert_eq!(
            state.kolvir.as_ref().map(|kolvir| kolvir.phase(0)),
            Some(crate::kolvir::StepPhase::Warning)
        );
        assert!(
            state
                .tick_kolvir(crate::kolvir_level::CRUMBLING_TOTAL_SECONDS)
                .changed
        );
        assert_eq!(
            state.kolvir.as_ref().map(|kolvir| kolvir.phase(0)),
            Some(crate::kolvir::StepPhase::Broken)
        );
        state.restore_player();
        assert_eq!(
            state.kolvir.as_ref().map(|kolvir| kolvir.phase(0)),
            Some(crate::kolvir::StepPhase::Intact)
        );
        assert!(
            state
                .colliders
                .iter()
                .any(|bounds| bounds.min == step.bounds().min && bounds.max == step.bounds().max)
        );
    }

    #[test]
    fn kolvir_final_steps_warn_on_edge_landings_and_drop_the_player() {
        use crate::{collision, kolvir::StepPhase, kolvir_level, simulation::SpeedMode};

        for (index, step) in kolvir_level::crumbling_steps()
            .iter()
            .enumerate()
            .rev()
            .take(2)
        {
            let mut state = SceneState::new(SceneKind::Kolvir, false);
            let bounds = step.geometry.bounds();
            let edge = Vec3::new(step.geometry.center.x, bounds.max.y, bounds.max.z);
            state.player = Player::new(edge + Vec3::Y * 0.25);
            let dt = FixedClock::STEP as f32;
            let fixed_update = |state: &mut SceneState| {
                state.player.fixed_update(
                    Vec3::ZERO,
                    false,
                    SpeedMode::Normal,
                    dt,
                    &state.colliders,
                );
                state.tick_kolvir(dt)
            };
            for _ in 0..60 {
                if fixed_update(&mut state).changed {
                    break;
                }
            }
            let phase = |state: &SceneState| state.kolvir.as_ref().map(|world| world.phase(index));
            assert!(state.player.grounded);
            assert!(!collision::has_support(state.player.position, &[bounds]));
            assert_eq!(phase(&state), Some(StepPhase::Warning));
            assert!(
                state
                    .tick_kolvir(kolvir_level::CRUMBLING_TOTAL_SECONDS)
                    .changed
            );
            fixed_update(&mut state);
            assert_eq!(phase(&state), Some(StepPhase::Broken));
            assert!(!state.player.grounded);
            assert!(state.player.position.y < edge.y);
        }
    }

    #[test]
    fn kolvir_advances_to_the_second_checkpoint() {
        let mut state = SceneState::new(SceneKind::Kolvir, false);
        state.player.position = crate::kolvir_level::CHECKPOINT_POSITIONS[0];
        assert!(state.activate_checkpoint(ZoneId(0)));
        state.player.position = crate::kolvir_level::CHECKPOINT_POSITIONS[1];
        assert!(state.activate_checkpoint(ZoneId(1)));
        state.player.position = Vec3::new(-68.0, -20.0, 0.0);
        state.restore_player();
        assert_eq!(
            state.player.position,
            crate::kolvir_level::CHECKPOINT_POSITIONS[1]
        );
    }

    #[test]
    fn moving_rock_returns_to_the_gate_checkpoint_and_resets() {
        let mut state = SceneState::new(SceneKind::Kolvir, false);
        state.player.position = crate::kolvir_level::CHECKPOINT_POSITIONS[2];
        assert!(state.activate_checkpoint(crate::zone::ZoneId(2)));
        let first = crate::kolvir_level::ROCK_TRACKS[0].start;
        state.player.position = Vec3::new(first.x, 4.0, first.z);
        state.kolvir.as_mut().expect("Колвир загружен").reset();
        let start = state
            .kolvir
            .as_ref()
            .expect("Колвир загружен")
            .rock_positions();
        assert!(state.tick_kolvir(0.0).rock_hit);
        state.restore_player();
        assert_eq!(
            state.player.position,
            crate::kolvir_level::CHECKPOINT_POSITIONS[2]
        );
        assert_eq!(
            state
                .kolvir
                .as_ref()
                .expect("Колвир загружен")
                .rock_positions(),
            start
        );
    }

    #[test]
    fn checkpoint_restores_matching_reflection_repeatedly() {
        let mut state = SceneState::new(SceneKind::Reflections, false);
        state.player.position = crate::reflection_level::CHECKPOINT_POSITIONS[0];
        assert_eq!(
            state.reflection_request(true, true),
            Some(SwitchResult::Switched)
        );
        assert!(state.activate_checkpoint(ZoneId(0)));
        state.reflection_request(true, false);
        state.reflection_request(true, true);
        for _ in 0..3 {
            state.player.position = Vec3::new(-12.0, -20.0, 0.0);
            state.restore_player();
            assert_eq!(state.reflection(), Some(Reflection::Shadow));
            assert_eq!(
                state.player.position,
                crate::reflection_level::CHECKPOINT_POSITIONS[0]
            );
            assert!(crate::collision::has_support(
                state.player.position,
                &state.colliders
            ));
        }
    }

    #[test]
    fn later_checkpoint_can_store_the_other_reflection() {
        let mut state = SceneState::new(SceneKind::Reflections, false);
        state.player.position = crate::reflection_level::CHECKPOINT_POSITIONS[0];
        state.reflection_request(true, true);
        assert!(state.activate_checkpoint(ZoneId(0)));
        state.reflection_request(true, false);
        state.reflection_request(true, true);
        assert_eq!(state.reflection(), Some(Reflection::Amber));
        state.player.position = crate::reflection_level::CHECKPOINT_POSITIONS[1];
        assert!(state.activate_checkpoint(ZoneId(1)));
        state.reflection_request(true, false);
        state.reflection_request(true, true);
        state.player.position = Vec3::new(-18.0, -20.0, 0.0);
        state.restore_player();
        assert_eq!(state.reflection(), Some(Reflection::Amber));
        assert_eq!(
            state.player.position,
            crate::reflection_level::CHECKPOINT_POSITIONS[1]
        );
    }
}
