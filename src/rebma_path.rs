use bfge::math::{Vec2, Vec3};

use crate::rebma_path_data::{HALF_WIDTH, POINTS};

pub const PATH_COLOR: [f32; 3] = [0.2, 1.25, 1.0];
pub const OUTSIDE_COLOR: [f32; 3] = [1.5, 0.12, 0.04];

pub struct PathState {
    segment: usize,
    inside: bool,
}

impl PathState {
    pub fn new() -> Self {
        Self {
            segment: 0,
            inside: true,
        }
    }

    pub fn outside(&self) -> bool {
        !self.inside
    }

    pub fn update(&mut self, position: Vec3) {
        let (segment, distance) = locate(&POINTS, self.segment, Vec2::new(position.x, position.z));
        self.inside = distance <= HALF_WIDTH + 1e-5;
        if self.inside {
            self.segment = segment;
        }
    }
}

fn locate(points: &[[f32; 2]], segment: usize, position: Vec2) -> (usize, f32) {
    // Проверяем только текущую часть и её соседей по маршруту, не ближайший виток зала.
    let begin = segment.saturating_sub(1);
    let end = (segment + 1).min(points.len() - 2);
    (begin..=end)
        .map(|index| {
            let a = Vec2::from_array(points[index]);
            let b = Vec2::from_array(points[index + 1]);
            let delta = b - a;
            let t = ((position - a).dot(delta) / delta.length_squared()).clamp(0.0, 1.0);
            (index, position.distance(a + delta * t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((segment, f32::INFINITY))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let (segment, distance) = locate(&points, 0, Vec2::new(1.0, 1.5));
        assert_eq!(segment, 0);
        assert!(distance > HALF_WIDTH);
        let (_, on_later) = locate(&points, 2, Vec2::new(1.0, 1.5));
        assert_eq!(on_later, 0.0);
    }
}
