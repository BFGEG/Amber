use bfge::ViewpointState;
use bfge::math::Vec3;

use crate::world::Aabb;

const CAMERA_DISTANCE: f32 = 10.0;
const CAMERA_CLEARANCE: f32 = 0.3;
const MIN_MODEL_VIEW_DISTANCE: f32 = 1.0;
const HEIGHT_RESPONSE: f32 = 6.0;
const MAX_HEIGHT_OFFSET: f32 = 0.65;
const MAX_FRAME_DELTA: f32 = 0.1;

pub fn clamp_pitch(pitch: f32) -> f32 {
    pitch.clamp(-70.0_f32.to_radians(), 15.0_f32.to_radians())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    Normal,
    Labyrinth,
}

impl CameraMode {
    pub fn clamp_pitch(self, pitch: f32) -> f32 {
        match self {
            Self::Normal => clamp_pitch(pitch),
            Self::Labyrinth => pitch.clamp(-60.0_f32.to_radians(), -50.0_f32.to_radians()),
        }
    }

    fn distance(self) -> f32 {
        match self {
            Self::Normal => CAMERA_DISTANCE,
            Self::Labyrinth => 14.0,
        }
    }
}

pub struct FollowCamera {
    height: f32,
    mode: CameraMode,
}

impl FollowCamera {
    pub fn new(feet: Vec3) -> Self {
        Self {
            height: feet.y,
            mode: CameraMode::Normal,
        }
    }

    pub fn with_mode(self, mode: CameraMode) -> Self {
        Self { mode, ..self }
    }

    pub fn update_height(&mut self, feet: Vec3, dt: f32) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, MAX_FRAME_DELTA)
        } else {
            0.0
        };
        let blend = 1.0 - (-HEIGHT_RESPONSE * dt).exp();
        self.height += (feet.y - self.height) * blend;
        // При быстром падении персонаж остаётся рядом с центром кадра.
        self.height = self
            .height
            .clamp(feet.y - MAX_HEIGHT_OFFSET, feet.y + MAX_HEIGHT_OFFSET);
    }

    /// Размещает камеру и возвращает видимость модели Корвина с этой дистанции.
    pub fn place(
        &self,
        viewpoint: &mut ViewpointState,
        feet: Vec3,
        direction: Vec3,
        obstacles: &[Aabb],
    ) -> bool {
        let target = feet + Vec3::Y;
        let offset =
            Vec3::Y * (self.height - feet.y) - direction.normalize() * self.mode.distance();
        let backward = offset.normalize();
        let distance = clear_distance(target, backward, offset.length(), obstacles);
        viewpoint.position = target + backward * distance;
        viewpoint.direction = -backward;
        // В упоре камера оказывается у корпуса и модель перекрывает обзор.
        distance >= MIN_MODEL_VIEW_DISTANCE
    }
}

fn clear_distance(origin: Vec3, direction: Vec3, distance: f32, obstacles: &[Aabb]) -> f32 {
    obstacles.iter().fold(distance, |limit, obstacle| {
        obstacle_entry(origin, direction, limit, *obstacle).unwrap_or(limit)
    })
}

fn obstacle_entry(origin: Vec3, direction: Vec3, limit: f32, obstacle: Aabb) -> Option<f32> {
    // Запас вокруг грани оставляет ближнюю плоскость камеры перед стеной.
    let min = obstacle.min - Vec3::splat(CAMERA_CLEARANCE);
    let max = obstacle.max + Vec3::splat(CAMERA_CLEARANCE);
    let mut entry: f32 = 0.0;
    let mut exit = limit;
    for axis in 0..3 {
        if direction[axis].abs() < 1e-6 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let first = (min[axis] - origin[axis]) / direction[axis];
        let second = (max[axis] - origin[axis]) / direction[axis];
        entry = entry.max(first.min(second));
        exit = exit.min(first.max(second));
        if entry > exit {
            return None;
        }
    }
    Some(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_spiral_camera_keeps_the_next_step_and_neighboring_turn_in_view() {
        use crate::rebma_level::path_position;
        use crate::rebma_path_data::{FINAL_START, POINTS};

        let obstacles = crate::rebma_level::colliders();
        for node in FINAL_START..POINTS.len() - 1 {
            let feet = path_position(node);
            let forward = (path_position(node + 1) - feet).normalize();
            for degrees in [50.0_f32, 55.0, 60.0] {
                let pitch = -degrees.to_radians();
                let direction = forward * pitch.cos() + Vec3::Y * pitch.sin();
                let mut view = ViewpointState {
                    position: Vec3::ZERO,
                    direction,
                    roll: 0.0,
                    fov_y: 55.0_f32.to_radians(),
                };
                let camera = FollowCamera::new(feet).with_mode(CameraMode::Labyrinth);
                assert!(camera.place(&mut view, feet, direction, &obstacles));
                let transform = bfge::math::view(view.position, view.direction, view.roll);
                let mut targets = vec![path_position(node + 1)];
                if let Some(other) = (FINAL_START..POINTS.len())
                    .filter(|other| other.abs_diff(node) > 16)
                    .map(path_position)
                    .filter(|position| position.distance(feet) < 3.5)
                    .min_by(|a, b| {
                        a.distance_squared(feet)
                            .total_cmp(&b.distance_squared(feet))
                    })
                {
                    targets.push(other);
                }
                for target in targets {
                    let p = transform.transform_point3(target);
                    let half_height = -p.z * (view.fov_y * 0.5).tan();
                    assert!(
                        p.z < 0.0
                            && p.y.abs() < half_height
                            && p.x.abs() < half_height * 16.0 / 9.0,
                        "узел {node}, наклон {degrees}, точка {target:?} вне кадра"
                    );
                }
            }
        }
    }

    #[test]
    fn labyrinth_camera_shows_the_player_and_upcoming_floor_from_all_headings() {
        let feet = crate::rebma_level::START_POSITION;
        let camera = FollowCamera::new(feet).with_mode(CameraMode::Labyrinth);
        let obstacles = crate::rebma_level::colliders();
        let mut view = ViewpointState {
            position: Vec3::ZERO,
            direction: -Vec3::X,
            roll: 0.0,
            fov_y: 55.0_f32.to_radians(),
        };
        for heading in 0..8 {
            let yaw = heading as f32 * std::f32::consts::FRAC_PI_4;
            let pitch = -55.0_f32.to_radians();
            let direction = Vec3::new(
                yaw.sin() * pitch.cos(),
                pitch.sin(),
                -yaw.cos() * pitch.cos(),
            );
            assert!(camera.place(&mut view, feet, direction, &obstacles));
            assert!(
                (view.position.distance(feet + Vec3::Y) - 14.0).abs() < 0.0001,
                "heading={heading}, position={:?}",
                view.position
            );
            let forward = Vec3::new(direction.x, 0.0, direction.z).normalize();
            let right = Vec3::new(-forward.z, 0.0, forward.x);
            for (ahead, side) in [(4.0, 2.0), (8.0, -2.0), (12.0, 2.0)] {
                let floor_point = feet + forward * ahead + right * side;
                let to_point = (floor_point - view.position).normalize();
                assert!(to_point.dot(view.direction) > (view.fov_y * 0.5).cos());
            }
        }
        assert_eq!(
            CameraMode::Labyrinth.clamp_pitch(0.0),
            -50.0_f32.to_radians()
        );
        assert_eq!(
            CameraMode::Labyrinth.clamp_pitch(-2.0),
            -60.0_f32.to_radians()
        );
        assert_eq!(CameraMode::Normal.clamp_pitch(0.0), 0.0);
    }

    #[test]
    fn camera_stops_before_the_nearest_wall_and_returns_when_clear() {
        let wall = |x: f32| Aabb {
            min: Vec3::new(x, 0.0, -1.0),
            max: Vec3::new(x + 0.5, 3.0, 1.0),
        };
        let obstacles = [wall(5.0), wall(2.0)];
        let mut viewpoint = ViewpointState {
            position: Vec3::ZERO,
            direction: Vec3::X,
            roll: 0.0,
            fov_y: 55.0_f32.to_radians(),
        };
        let camera = FollowCamera::new(Vec3::ZERO);
        assert!(camera.place(&mut viewpoint, Vec3::ZERO, -Vec3::X, &obstacles));
        assert!(viewpoint.position.distance(Vec3::new(1.7, 1.0, 0.0)) < 0.00001);
        camera.place(&mut viewpoint, Vec3::Z * 2.0, -Vec3::X, &obstacles);
        assert_eq!(viewpoint.position, Vec3::new(10.0, 1.0, 2.0));
        assert_eq!(viewpoint.direction, -Vec3::X);
        assert_eq!(viewpoint.fov_y, 55.0_f32.to_radians());
    }

    #[test]
    fn second_platform_corner_shortens_the_camera_arm_when_turning() {
        let platform = crate::world::ASCENT[1].bounds();
        let feet = Vec3::new(platform.center().x, platform.max.y, platform.center().z);
        let target = feet + Vec3::Y;
        let obstacles = crate::world::course_colliders();
        let camera = FollowCamera::new(feet);
        let forward = Vec3::new(-1.0, -0.46, 0.0).normalize();
        let right = Vec3::new(0.0, -0.46, -1.0).normalize();
        let mut viewpoint = ViewpointState {
            position: Vec3::ZERO,
            direction: forward,
            roll: 0.0,
            fov_y: 55.0_f32.to_radians(),
        };
        camera.place(&mut viewpoint, feet, forward, &obstacles);
        assert!((viewpoint.position.distance(target) - CAMERA_DISTANCE).abs() < 0.00001);

        assert!(camera.place(&mut viewpoint, feet, right, &obstacles));
        let wall = crate::world::COURSE_WALLS[1].bounds();
        assert!((wall.min.z - viewpoint.position.z - CAMERA_CLEARANCE).abs() < 0.00001);

        camera.place(&mut viewpoint, feet, forward, &obstacles);
        assert!((viewpoint.position.distance(target) - CAMERA_DISTANCE).abs() < 0.00001);
    }

    #[test]
    fn camera_arm_checks_vertical_obstacles_and_ignores_walls_behind_the_target() {
        let ground = crate::world::GROUND.bounds();
        let downward = Vec3::new(1.0, -1.0, 0.0).normalize();
        let target = Vec3::Y;
        let distance = clear_distance(target, downward, CAMERA_DISTANCE, &[ground]);
        assert!((target.y + downward.y * distance - CAMERA_CLEARANCE).abs() < 0.00001);
        assert_eq!(
            clear_distance(target, -downward, CAMERA_DISTANCE, &[ground]),
            CAMERA_DISTANCE,
        );
    }

    #[test]
    fn follows_jumps_and_landings_at_the_same_rate_at_different_fps() {
        let elevated = Vec3::Y * 0.5;
        let mut slower = FollowCamera::new(Vec3::ZERO);
        let mut faster = FollowCamera::new(Vec3::ZERO);
        slower.update_height(elevated, 1.0 / 30.0);
        faster.update_height(elevated, 1.0 / 60.0);
        faster.update_height(elevated, 1.0 / 60.0);
        assert!(slower.height > 0.0 && slower.height < elevated.y);
        assert!((slower.height - faster.height).abs() < 0.00001);

        for _ in 0..120 {
            slower.update_height(elevated, 1.0 / 60.0);
        }
        assert!((slower.height - elevated.y).abs() < 0.00001);
        slower.update_height(Vec3::Y * -8.0, 1.0 / 60.0);
        assert!((slower.height + 8.0 - MAX_HEIGHT_OFFSET).abs() < 0.00001);
    }

    #[test]
    fn respawn_places_the_camera_at_the_new_target_without_using_the_old_height() {
        let start = crate::world::START_POSITION;
        let direction = Vec3::new(1.0, -0.2, 0.0).normalize();
        let mut viewpoint = ViewpointState {
            position: Vec3::ZERO,
            direction,
            roll: 0.0,
            fov_y: 55.0_f32.to_radians(),
        };
        let previous = Vec3::new(500.0, -20.0, 70.0);
        FollowCamera::new(previous).place(&mut viewpoint, previous, direction, &[]);
        FollowCamera::new(start).place(&mut viewpoint, start, direction, &[]);
        let target = viewpoint.position + viewpoint.direction * CAMERA_DISTANCE;
        assert!(target.distance(start + Vec3::Y) < 0.00001);
        assert!(viewpoint.direction.distance(direction) < 0.00001);
    }
}
