use bfge::math::Vec3;

use crate::world::{Aabb, StaticBox};
use crate::zone::Zone;

pub const START_POSITION: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const INITIAL_DIRECTION: Vec3 = Vec3::new(-1.0, -0.35, 0.0);
pub const CRUMBLING_WARNING_SECONDS: f32 = 1.2;

pub struct LevelBlock {
    pub geometry: StaticBox,
    pub color: [f32; 3],
}

pub struct CrumblingStep {
    pub geometry: StaticBox,
    pub color: [f32; 3],
    pub warning_color: [f32; 3],
}

const START: StaticBox = block_geometry([0.0, -0.25, 0.0], [8.0, 0.5, 8.0]);

const FLIGHT_ONE: [StaticBox; 3] = [
    block_geometry([-7.0, 0.0, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-11.0, 0.5, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-15.0, 1.0, 0.0], [3.0, 1.0, 4.0]),
];

const LANDING_ONE: StaticBox = block_geometry([-19.0, 0.75, 0.0], [5.0, 1.5, 6.0]);

const CRUMBLING_STEPS: [CrumblingStep; 3] = [
    CrumblingStep {
        geometry: block_geometry([-23.0, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.51, 0.42, 0.29],
        warning_color: [0.82, 0.34, 0.12],
    },
    CrumblingStep {
        geometry: block_geometry([-24.8, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.49, 0.40, 0.28],
        warning_color: [0.80, 0.32, 0.10],
    },
    CrumblingStep {
        geometry: block_geometry([-26.6, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.47, 0.38, 0.27],
        warning_color: [0.78, 0.30, 0.09],
    },
];

const FLIGHT_TWO: [StaticBox; 3] = [
    block_geometry([-30.0, 1.5, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-34.0, 2.0, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-38.0, 2.5, 0.0], [3.0, 1.0, 4.0]),
];

const LANDING_TWO: StaticBox = block_geometry([-42.0, 2.5, 0.0], [5.0, 1.0, 6.0]);

const FLIGHT_THREE: [StaticBox; 2] = [
    block_geometry([-48.0, 3.0, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-52.0, 3.5, 0.0], [3.0, 1.0, 4.0]),
];

const GATE_LANDING: StaticBox = block_geometry([-58.0, 3.75, 0.0], [8.0, 0.5, 8.0]);

const GATE_LEFT: StaticBox = block_geometry([-61.0, 4.0, -3.0], [1.0, 8.0, 1.0]);
const GATE_RIGHT: StaticBox = block_geometry([-61.0, 4.0, 3.0], [1.0, 8.0, 1.0]);
const GATE_LINTEL: StaticBox = block_geometry([-61.0, 7.5, 0.0], [1.0, 1.0, 7.0]);

const fn block_geometry(center: [f32; 3], size: [f32; 3]) -> StaticBox {
    StaticBox {
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
    }
}

fn level_block(geometry: StaticBox, color: [f32; 3]) -> LevelBlock {
    LevelBlock { geometry, color }
}

pub fn blocks() -> Vec<LevelBlock> {
    let stone = [0.46, 0.40, 0.31];
    let stair = [0.52, 0.43, 0.30];
    let gate = [0.59, 0.49, 0.30];
    std::iter::once(level_block(START, [0.43, 0.37, 0.27]))
        .chain(FLIGHT_ONE.map(|geometry| level_block(geometry, stair)))
        .chain(std::iter::once(level_block(LANDING_ONE, stone)))
        .chain(FLIGHT_TWO.map(|geometry| level_block(geometry, stair)))
        .chain(std::iter::once(level_block(LANDING_TWO, stone)))
        .chain(FLIGHT_THREE.map(|geometry| level_block(geometry, stair)))
        .chain([level_block(GATE_LANDING, stone)])
        .chain([
            level_block(GATE_LEFT, gate),
            level_block(GATE_RIGHT, gate),
            level_block(GATE_LINTEL, gate),
        ])
        .collect()
}

pub fn crumbling_steps() -> &'static [CrumblingStep] {
    &CRUMBLING_STEPS
}

pub fn static_colliders() -> Vec<Aabb> {
    blocks()
        .into_iter()
        .map(|block| block.geometry.bounds())
        .collect()
}

#[cfg(test)]
pub fn colliders() -> Vec<Aabb> {
    let mut colliders = static_colliders();
    colliders.extend(crumbling_steps().iter().map(|step| step.geometry.bounds()));
    colliders
}

pub const CHECKPOINT_POSITIONS: [Vec3; 1] = [Vec3::new(-19.0, 1.5, 0.0)];

const CHECKPOINT_ZONES: [Aabb; 1] = [Aabb {
    min: Vec3::new(-20.0, 1.5, -1.5),
    max: Vec3::new(-18.0, 3.5, 1.5),
}];

pub fn checkpoint_zones() -> [Zone; 1] {
    CHECKPOINT_ZONES.map(Zone::one_shot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision;

    #[test]
    fn start_is_safe_and_the_first_gap_is_short() {
        let obstacles = colliders();
        assert!(collision::has_support(START_POSITION, &obstacles));
        let start = START.bounds();
        let first = FLIGHT_ONE[0].bounds();
        let gap = start.min.x - first.max.x;
        assert!((1.0..=2.0).contains(&gap));
    }

    #[test]
    fn flights_rise_in_jumpable_steps() {
        let mut route = vec![
            START,
            FLIGHT_ONE[0],
            FLIGHT_ONE[1],
            FLIGHT_ONE[2],
            LANDING_ONE,
        ];
        route.extend(crumbling_steps().iter().map(|step| step.geometry));
        route.extend([
            FLIGHT_TWO[0],
            FLIGHT_TWO[1],
            FLIGHT_TWO[2],
            LANDING_TWO,
            FLIGHT_THREE[0],
            FLIGHT_THREE[1],
            GATE_LANDING,
        ]);
        for pair in route.windows(2) {
            let rise = pair[1].bounds().max.y - pair[0].bounds().max.y;
            assert!((0.0..=0.5).contains(&rise));
            let gap = (pair[0].bounds().min.x - pair[1].bounds().max.x).max(0.0);
            assert!(gap <= 2.0);
        }
    }

    #[test]
    fn crumbling_run_connects_two_permanent_landings() {
        let steps = crumbling_steps();
        assert!(steps.len() >= 3);
        let first_gap = LANDING_ONE.bounds().min.x - steps[0].geometry.bounds().max.x;
        assert!((0.5..=1.5).contains(&first_gap));
        for pair in steps.windows(2) {
            let gap = pair[0].geometry.bounds().min.x - pair[1].geometry.bounds().max.x;
            assert!((0.5..=1.0).contains(&gap));
        }
        let exit_gap = steps
            .last()
            .expect("есть последняя ступень")
            .geometry
            .bounds()
            .min
            .x
            - FLIGHT_TWO[0].bounds().max.x;
        assert!((1.0..=1.5).contains(&exit_gap));
    }

    #[test]
    fn gate_landing_is_reachable_and_clear_between_pillars() {
        let obstacles = colliders();
        let gate_center = Vec3::new(-58.0, 4.0, 0.0);
        assert!(collision::has_support(gate_center, &obstacles));
        let player = collision::player_bounds(gate_center);
        for gate in [GATE_LEFT, GATE_RIGHT, GATE_LINTEL] {
            let bounds = gate.bounds();
            assert!(
                !(player.min.x < bounds.max.x
                    && player.max.x > bounds.min.x
                    && player.min.y < bounds.max.y
                    && player.max.y > bounds.min.y
                    && player.min.z < bounds.max.z
                    && player.max.z > bounds.min.z)
            );
        }
    }
}
