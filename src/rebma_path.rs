use bfge::math::{Vec2, Vec3};

#[cfg(test)]
use crate::rebma_path_data::HALF_WIDTH;
use crate::rebma_path_data::{
    CURVED_VEILS, FINAL_START, POINTS, SECOND_APPROACH, SECOND_VEIL_END, THIRD_APPROACH,
    THIRD_VEIL_END, VeilSpan, half_width,
};

pub const PATH_COLOR: [f32; 3] = [0.2, 1.25, 1.0];
pub const OUTSIDE_COLOR: [f32; 3] = [1.5, 0.12, 0.04];

pub struct PathState {
    segment: usize,
    inside: bool,
    anchor: usize,
    outside_time: f64,
    veil_entered: bool,
    veil_passed: bool,
    checkpoints: [bool; 2],
    second_entered: bool,
    second_passed: bool,
    third_entered: bool,
    third_passed: bool,
    pub effort: crate::rebma_effort::Effort,
}

impl PathState {
    pub fn new() -> Self {
        Self {
            segment: 0,
            inside: true,
            anchor: 0,
            outside_time: 0.0,
            veil_entered: false,
            veil_passed: false,
            checkpoints: [false; 2],
            second_entered: false,
            second_passed: false,
            third_entered: false,
            third_passed: false,
            effort: crate::rebma_effort::Effort::new(),
        }
    }

    pub fn outside(&self) -> bool {
        !self.inside
    }

    pub fn tick(&mut self, position: Vec3, dt: f32) -> bool {
        self.update(position);
        if self.inside {
            self.outside_time = 0.0;
            self.veil_entered |= self.first_resistance_at(position);
            if self.veil_entered && position.x < *crate::rebma_level::RESISTANCE_X.start() {
                self.veil_passed = true;
            }
            for anchor in [0, 9, 18, 19, 40] {
                if anchor <= self.segment {
                    self.anchor = self.anchor.max(anchor);
                }
            }
            if self.checkpoints[0] && self.segment >= SECOND_APPROACH {
                self.anchor = self.anchor.max(SECOND_APPROACH);
            }
            self.second_entered |= self.curved_resistance_at(CURVED_VEILS[0], position);
            if self.second_entered && self.segment >= SECOND_VEIL_END {
                self.second_passed = true;
            }
            if self.checkpoints[1] && self.segment >= THIRD_APPROACH {
                self.anchor = self.anchor.max(THIRD_APPROACH);
            }
            self.third_entered |= self.curved_resistance_at(CURVED_VEILS[1], position);
            if self.second_passed && self.third_entered && self.segment >= THIRD_VEIL_END {
                self.third_passed = true;
            }
        } else if dt.is_finite() {
            self.outside_time += f64::from(dt.max(0.0));
        }
        self.outside_time > 0.5 + f64::from(f32::EPSILON)
    }

    pub fn resistance_at(&self, position: Vec3) -> bool {
        self.first_resistance_at(position)
            || CURVED_VEILS
                .into_iter()
                .any(|span| self.curved_resistance_at(span, position))
    }

    fn first_resistance_at(&self, position: Vec3) -> bool {
        self.segment == 40
            && crate::rebma_level::RESISTANCE_X.contains(&position.x)
            && position.z.abs() <= half_width(40)
    }

    fn curved_resistance_at(&self, span: VeilSpan, position: Vec3) -> bool {
        let point = [position.x, position.z];
        if !(span.start - 1..=span.end).contains(&self.segment)
            || Vec2::from_array(span.clip(point)).distance_squared(Vec2::from_array(point)) > 1e-8
        {
            return false;
        }
        let (_, distance) = locate(
            &POINTS[span.start..=span.end],
            self.segment
                .saturating_sub(span.start)
                .min(span.end - span.start - 1),
            Vec2::new(position.x, position.z),
            |node| half_width(node + span.start),
        );
        distance <= 1.0 + 1e-5
    }

    pub fn energy_reading(&self) -> Option<crate::rebma_effort::EnergyReading> {
        let reading = self.effort.reading();
        (self.segment >= 39 || reading.fraction < 1.0).then_some(reading)
    }

    pub fn checkpoint_available(&self, id: usize) -> bool {
        self.inside
            && match id {
                0 => self.veil_passed && !self.checkpoints[1],
                1 => self.veil_passed && self.second_passed && self.segment >= FINAL_START - 1,
                _ => false,
            }
    }

    pub fn activate_checkpoint(&mut self, id: usize) -> bool {
        if !self.checkpoint_available(id) || self.checkpoints[id] {
            return false;
        }
        self.checkpoints[id] = true;
        self.anchor = [41, FINAL_START][id];
        true
    }

    pub fn all_veils_passed(&self) -> bool {
        self.veil_passed && self.second_passed && self.third_passed
    }

    pub fn exit_ready(&self) -> bool {
        self.inside && self.segment >= POINTS.len() - 2 && self.all_veils_passed()
    }

    pub fn recovery_pose(&self) -> (Vec3, Vec3) {
        let [x, z] = POINTS[self.anchor];
        let [next_x, next_z] = POINTS[self.anchor + 1];
        (
            Vec3::new(x, 0.0, z),
            Vec3::new(next_x - x, 0.0, next_z - z).normalize(),
        )
    }

    pub fn reset_to_anchor(&mut self) {
        self.effort.reset();
        self.segment = self.anchor;
        self.inside = true;
        self.outside_time = 0.0;
        self.veil_entered = false;
        self.veil_passed = self.checkpoints.iter().any(|active| *active);
        self.second_entered = false;
        self.second_passed = self.checkpoints[1];
        self.third_entered = false;
        self.third_passed = false;
    }

    pub fn update(&mut self, position: Vec3) {
        let (segment, distance) = locate(
            &POINTS,
            self.segment,
            Vec2::new(position.x, position.z),
            half_width,
        );
        self.inside = distance <= 1.0 + 1e-5;
        if self.inside {
            self.segment = segment;
        }
    }
}

fn locate(
    points: &[[f32; 2]],
    segment: usize,
    position: Vec2,
    width: impl Fn(usize) -> f32,
) -> (usize, f32) {
    // Проверяем только текущую часть и её соседей по маршруту, не ближайший виток зала.
    let begin = segment.saturating_sub(1);
    let end = (segment + 1).min(points.len() - 2);
    (begin..=end)
        .map(|index| {
            let a = Vec2::from_array(points[index]);
            let b = Vec2::from_array(points[index + 1]);
            let delta = b - a;
            let t = ((position - a).dot(delta) / delta.length_squared()).clamp(0.0, 1.0);
            let wa = width(index);
            let wb = width(index + 1);
            let ratio = (position.distance(a + delta * t) / (wa + (wb - wa) * t))
                .min(position.distance(a) / wa)
                .min(position.distance(b) / wb);
            (index, ratio)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((segment, f32::INFINITY))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rebma_path_data::{SECOND_VEIL_START, THIRD_VEIL_START};

    #[test]
    fn third_veil_follows_the_curve_and_clips_at_its_turned_exit() {
        let mut path = PathState::new();
        let entry = crate::rebma_level::path_position(THIRD_VEIL_START);
        assert!(!path.resistance_at(entry));
        for node in 0..=THIRD_VEIL_START {
            path.update(crate::rebma_level::path_position(node));
        }
        assert!(!path.resistance_at(entry - Vec3::X * 0.01));
        for segment in THIRD_VEIL_START..THIRD_VEIL_END {
            let a = crate::rebma_level::path_position(segment);
            let b = crate::rebma_level::path_position(segment + 1);
            for step in 0..=10 {
                let position = a.lerp(b, step as f32 / 10.0);
                path.update(position);
                assert!(!path.outside());
                assert!(
                    path.resistance_at(position),
                    "нет сопротивления в {position:?}"
                );
            }
        }
        let exit = crate::rebma_level::path_position(THIRD_VEIL_END);
        assert!(!path.resistance_at(exit - Vec3::Z * 0.01));
        path.segment = THIRD_VEIL_START;
        assert!(path.resistance_at(Vec3::new(-10.0, 0.0, -5.35)));
        assert!(!path.resistance_at(Vec3::new(-10.0, 0.0, -5.33)));
    }

    #[test]
    fn neighboring_spiral_turn_does_not_skip_to_the_last_approach() {
        let mut path = PathState::new();
        for node in 0..=117 {
            path.update(crate::rebma_level::path_position(node));
        }
        let target = crate::rebma_level::path_position(THIRD_APPROACH);
        assert!(target.distance(crate::rebma_level::path_position(117)) < 3.0);
        assert!(path.tick(target, 0.51));
        assert!(!path.resistance_at(crate::rebma_level::path_position(THIRD_VEIL_START)));
    }

    #[test]
    fn second_veil_follows_the_curve_and_stops_at_its_visible_gates() {
        let mut path = PathState::new();
        assert!(!path.resistance_at(crate::rebma_level::path_position(SECOND_VEIL_START)));
        for node in 0..=SECOND_VEIL_START {
            path.update(crate::rebma_level::path_position(node));
        }
        let entry = crate::rebma_level::path_position(SECOND_VEIL_START);
        assert!(!path.resistance_at(entry - Vec3::X * 0.01));
        for segment in SECOND_VEIL_START..SECOND_VEIL_END {
            let a = crate::rebma_level::path_position(segment);
            let b = crate::rebma_level::path_position(segment + 1);
            for step in 0..=10 {
                let position = a.lerp(b, step as f32 / 10.0);
                path.update(position);
                assert!(!path.outside(), "разрыв второй завесы в {position:?}");
                assert!(
                    path.resistance_at(position),
                    "нет сопротивления в {position:?}"
                );
            }
        }
        let exit = crate::rebma_level::path_position(SECOND_VEIL_END);
        assert!(!path.resistance_at(exit + Vec3::X * 0.01));
        path.update(Vec3::new(-22.0, 0.0, -2.8));
        assert!(path.resistance_at(Vec3::new(-22.0, 0.0, -2.2)));
        assert!(!path.resistance_at(Vec3::new(-22.0, 0.0, -2.18)));
    }

    #[test]
    fn a_cut_from_the_tight_bends_does_not_skip_to_the_second_veil() {
        let mut path = PathState::new();
        for node in 0..=60 {
            path.update(crate::rebma_level::path_position(node));
        }
        let target = crate::rebma_level::path_position(SECOND_VEIL_START);
        assert!(path.tick(target, 0.51));
        assert!(path.outside());
        assert!(!path.resistance_at(target));
    }

    #[test]
    fn veil_uses_the_visible_boundaries_and_requires_ordered_arrival() {
        let mut path = PathState::new();
        let start = *crate::rebma_level::RESISTANCE_X.end();
        let end = *crate::rebma_level::RESISTANCE_X.start();
        let width = crate::rebma_level::VEIL_HALF_WIDTH;
        assert!(!path.resistance_at(Vec3::new(start, 0.0, 0.0)));
        path.segment = 40;
        for x in [start, end] {
            assert!(path.resistance_at(Vec3::new(x, 0.0, width)));
            assert!(!path.resistance_at(Vec3::new(x, 0.0, width + 0.01)));
        }
        assert!(!path.resistance_at(Vec3::new(start + 0.01, 0.0, 0.0)));
        assert!(!path.resistance_at(Vec3::new(end - 0.01, 0.0, 0.0)));
    }

    #[test]
    fn checkpoint_requires_a_crossing_and_failed_attempts_retry_the_veil() {
        let mut path = PathState::new();
        path.segment = 40;
        path.tick(Vec3::new(-44.5, 0.0, 0.0), 0.01);
        assert!(!path.activate_checkpoint(0));
        path.tick(Vec3::new(-33.0, 0.0, 0.0), 0.01);
        assert!(!path.checkpoint_available(0));
        path.tick(Vec3::new(-42.6, 0.0, 0.0), 0.01);
        assert!(path.checkpoint_available(0));
        assert!(path.tick(Vec3::new(-42.6, 0.0, 3.0), 0.51));
        assert!(!path.activate_checkpoint(0));
        path.reset_to_anchor();
        assert_eq!(path.recovery_pose().0, Vec3::new(-32.0, 0.0, 0.0));
        assert!(!path.checkpoint_available(0));
        path.tick(Vec3::new(-33.0, 0.0, 0.0), 0.01);
        path.tick(Vec3::new(-44.5, 0.0, 0.0), 0.01);
        assert!(path.activate_checkpoint(0));
        assert!(!path.activate_checkpoint(0));
        path.reset_to_anchor();
        assert_eq!(
            path.recovery_pose().0,
            crate::rebma_level::CHECKPOINT_POSITION
        );
        assert!(path.checkpoint_available(0));
    }

    #[test]
    fn energy_display_stays_visible_until_spent_energy_recovers() {
        let mut path = PathState::new();
        assert!(path.energy_reading().is_none());
        path.effort.sample(true, true);
        path.effort.tick(true, true, 1.0);
        assert!(path.energy_reading().is_some());
        path.effort.tick(false, false, 5.0);
        assert!(path.energy_reading().is_none());
    }

    #[test]
    fn leaving_the_narrow_section_retries_it_from_the_safe_approach() {
        let mut path = PathState::new();
        for point in POINTS.iter().take(30) {
            assert!(!path.tick(Vec3::new(point[0], 0.0, point[1]), 1.0 / 60.0));
        }
        assert_eq!(path.recovery_pose().0, Vec3::new(-20.0, 0.0, 8.0));
        assert!(path.tick(Vec3::new(-25.0, 0.0, 4.0), 0.51));
        path.reset_to_anchor();
        let (position, _) = path.recovery_pose();
        assert!(!path.tick(position, 1.0 / 60.0));
        assert!(!path.resistance_at(Vec3::new(-34.0, 0.0, 0.0)));
    }

    #[test]
    fn taper_and_narrow_arc_use_the_rendered_width() {
        let mut path = PathState::new();
        path.segment = 19;
        path.update(Vec3::new(-21.0, 0.0, 8.875));
        assert!(!path.outside());
        path.update(Vec3::new(-21.0, 0.0, 8.91));
        assert!(path.outside());
        path.segment = 29;
        path.update(Vec3::new(-27.5, 0.0, 4.0));
        assert!(!path.outside());
        path.update(Vec3::new(-27.53, 0.0, 4.0));
        assert!(path.outside());
    }

    #[test]
    fn error_requires_more_than_half_a_second_continuously_outside() {
        let mut path = PathState::new();
        let outside = Vec3::new(-8.0, 0.0, 2.0);
        assert!(!path.tick(outside, 0.25));
        assert!(path.outside());
        assert!(!path.tick(outside, 0.25));
        assert!(!path.tick(outside, 0.0));
        assert!(path.tick(outside, 0.01));
        path.reset_to_anchor();
        assert!(!path.outside());
        assert!(!path.tick(outside, 0.3));
        assert!(!path.tick(Vec3::new(-8.0, 0.0, 0.0), 0.01));
        assert!(!path.tick(outside, 0.3));
        assert!(path.tick(outside, 0.21));
    }

    #[test]
    fn half_second_is_not_a_failure_at_fixed_step() {
        let mut path = PathState::new();
        for _ in 0..30 {
            assert!(!path.tick(Vec3::ZERO, 1.0 / 60.0));
        }
        assert!(path.tick(Vec3::ZERO, 1.0 / 60.0));
    }

    #[test]
    fn full_route_and_rounded_joints_have_no_false_gaps() {
        let mut path = PathState::new();
        for pair in POINTS.windows(2) {
            for index in 0..=10 {
                let a = Vec2::from_array(pair[0]);
                let p = a + (Vec2::from_array(pair[1]) - a) * (index as f32 / 10.0);
                path.update(Vec3::new(p.x, 0.0, p.y));
                assert!(!path.outside(), "gap at {p:?}");
            }
        }
        assert_eq!(path.segment, POINTS.len() - 2);
    }

    #[test]
    fn corridor_boundary_and_start_cap_use_the_visible_width() {
        let mut path = PathState::new();
        path.update(Vec3::new(-8.0, 0.0, HALF_WIDTH));
        assert!(!path.outside());
        path.update(Vec3::new(-8.0, 0.0, HALF_WIDTH + 0.02));
        assert!(path.outside());
        path.update(Vec3::new(-4.0 + HALF_WIDTH, 0.0, 0.0));
        assert!(!path.outside());
        path.update(Vec3::new(-4.0 + HALF_WIDTH + 0.02, 0.0, 0.0));
        assert!(path.outside());
    }

    #[test]
    fn a_nearby_later_turn_does_not_authorize_a_shortcut() {
        let points = [[0.0, 0.0], [8.0, 0.0], [8.0, 1.5], [0.0, 1.5]];
        let (segment, distance) = locate(&points, 0, Vec2::new(1.0, 1.5), |_| HALF_WIDTH);
        assert_eq!(segment, 0);
        assert!(distance > HALF_WIDTH);
        let (_, on_later) = locate(&points, 2, Vec2::new(1.0, 1.5), |_| HALF_WIDTH);
        assert_eq!(on_later, 0.0);
    }
}
