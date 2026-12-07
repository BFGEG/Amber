use bfge::math::{Vec2, Vec3};

#[cfg(test)]
use crate::rebma_path_data::HALF_WIDTH;
use crate::rebma_path_data::{
    POINTS, SECOND_APPROACH, SECOND_VEIL_END, SECOND_VEIL_START, half_width,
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
    checkpoint_active: bool,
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
            checkpoint_active: false,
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
            if self.checkpoint_active && self.segment >= SECOND_APPROACH {
                self.anchor = self.anchor.max(SECOND_APPROACH);
            }
        } else if dt.is_finite() {
            self.outside_time += f64::from(dt.max(0.0));
        }
        self.outside_time > 0.5 + f64::from(f32::EPSILON)
    }

    pub fn resistance_at(&self, position: Vec3) -> bool {
        self.first_resistance_at(position) || self.second_resistance_at(position)
    }

    fn first_resistance_at(&self, position: Vec3) -> bool {
        self.segment == 40
            && crate::rebma_level::RESISTANCE_X.contains(&position.x)
            && position.z.abs() <= half_width(40)
    }

    fn second_resistance_at(&self, position: Vec3) -> bool {
        if !(SECOND_VEIL_START - 1..=SECOND_VEIL_END).contains(&self.segment)
            || !(POINTS[SECOND_VEIL_START][0]..=POINTS[SECOND_VEIL_END][0]).contains(&position.x)
        {
            return false;
        }
        let (_, distance) = locate(
            &POINTS[SECOND_VEIL_START..=SECOND_VEIL_END],
            self.segment
                .saturating_sub(SECOND_VEIL_START)
                .min(SECOND_VEIL_END - SECOND_VEIL_START - 1),
            Vec2::new(position.x, position.z),
            |node| half_width(node + SECOND_VEIL_START),
        );
        distance <= 1.0 + 1e-5
    }

    pub fn energy_reading(&self) -> Option<crate::rebma_effort::EnergyReading> {
        let reading = self.effort.reading();
        (self.segment >= 39 || reading.fraction < 1.0).then_some(reading)
    }

    pub fn checkpoint_available(&self) -> bool {
        self.inside && self.veil_passed
    }

    pub fn activate_checkpoint(&mut self) -> bool {
        if self.checkpoint_active || !self.checkpoint_available() {
            return false;
        }
        self.checkpoint_active = true;
        self.anchor = 41;
        true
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
        self.veil_passed = self.checkpoint_active;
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
        assert!(!path.activate_checkpoint());
        path.tick(Vec3::new(-33.0, 0.0, 0.0), 0.01);
        assert!(!path.checkpoint_available());
        path.tick(Vec3::new(-42.6, 0.0, 0.0), 0.01);
        assert!(path.checkpoint_available());
        assert!(path.tick(Vec3::new(-42.6, 0.0, 3.0), 0.51));
        assert!(!path.activate_checkpoint());
        path.reset_to_anchor();
        assert_eq!(path.recovery_pose().0, Vec3::new(-32.0, 0.0, 0.0));
        assert!(!path.checkpoint_available());
        path.tick(Vec3::new(-33.0, 0.0, 0.0), 0.01);
        path.tick(Vec3::new(-44.5, 0.0, 0.0), 0.01);
        assert!(path.activate_checkpoint());
        assert!(!path.activate_checkpoint());
        path.reset_to_anchor();
        assert_eq!(
            path.recovery_pose().0,
            crate::rebma_level::CHECKPOINT_POSITION
        );
        assert!(path.checkpoint_available());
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
