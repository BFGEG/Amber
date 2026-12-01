use bfge::math::Vec3;

use crate::world::{Aabb, StaticBox};
use crate::zone::Zone;

pub const START_POSITION: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const INITIAL_DIRECTION: Vec3 = Vec3::new(-1.0, -0.35, 0.0);
pub const CRUMBLING_WARNING_SECONDS: f32 = 0.8;
pub const CRUMBLING_COLLAPSE_SECONDS: f32 = 0.4;
pub const CRUMBLING_TOTAL_SECONDS: f32 = CRUMBLING_WARNING_SECONDS + CRUMBLING_COLLAPSE_SECONDS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Stair,
    Rock,
    Terrace,
    Ledge,
    Gate,
    Mountain,
}

#[derive(Clone, Copy)]
pub struct LevelBlock {
    pub geometry: StaticBox,
    pub color: [f32; 3],
    pub surface: Surface,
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

const LANDING_ONE: StaticBox = block_geometry([-20.0, 0.75, 0.0], [5.0, 1.5, 6.0]);

const CRUMBLING_STEPS: [CrumblingStep; 5] = [
    CrumblingStep {
        geometry: block_geometry([-23.8, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.51, 0.42, 0.29],
        warning_color: [2.8, 0.55, 0.06],
    },
    CrumblingStep {
        geometry: block_geometry([-25.6, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.49, 0.40, 0.28],
        warning_color: [2.6, 0.50, 0.05],
    },
    CrumblingStep {
        geometry: block_geometry([-27.4, 0.75, 0.0], [1.0, 1.5, 3.0]),
        color: [0.47, 0.38, 0.27],
        warning_color: [2.7, 0.52, 0.05],
    },
    CrumblingStep {
        geometry: block_geometry([-118.0, 6.5, 0.0], [1.2, 0.5, 2.5]),
        color: [0.48, 0.39, 0.28],
        warning_color: [2.6, 0.50, 0.05],
    },
    CrumblingStep {
        geometry: block_geometry([-120.0, 6.75, 0.0], [1.2, 0.5, 2.5]),
        color: [0.46, 0.37, 0.26],
        warning_color: [2.7, 0.52, 0.05],
    },
];

const FLIGHT_TWO: [StaticBox; 3] = [
    block_geometry([-30.0, 1.5, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-34.0, 2.0, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-38.0, 2.5, 0.0], [3.0, 1.0, 4.0]),
];

const LANDING_TWO: StaticBox = block_geometry([-43.0, 2.5, 0.0], [5.0, 1.0, 6.0]);

const FLIGHT_THREE: [StaticBox; 2] = [
    block_geometry([-47.5, 3.0, 0.0], [3.0, 1.0, 4.0]),
    block_geometry([-52.0, 3.5, 0.0], [3.0, 1.0, 4.0]),
];

const ROCKFALL: StaticBox = block_geometry([-48.0, 4.5, 0.0], [4.0, 2.0, 5.0]);

const SIDE_ROUTE: [StaticBox; 4] = [
    block_geometry([-43.0, 2.75, 4.5], [3.0, 0.5, 2.0]),
    block_geometry([-47.5, 3.25, 4.5], [3.0, 0.5, 2.0]),
    block_geometry([-52.0, 3.75, 4.5], [3.0, 0.5, 2.0]),
    block_geometry([-56.5, 3.75, 7.0], [3.0, 0.5, 2.0]),
];

const GATE_LANDING: StaticBox = block_geometry([-58.0, 3.75, 0.0], [8.0, 0.5, 10.0]);

const ROCKFALL_ENTRY: StaticBox = block_geometry([-65.0, 3.75, 0.0], [4.0, 0.5, 10.0]);
const ROCKFALL_CROSSING_A: StaticBox = block_geometry([-69.5, 3.75, 0.0], [3.0, 0.5, 10.0]);
const ROCKFALL_ISLAND: StaticBox = block_geometry([-73.0, 3.75, 0.0], [2.5, 0.5, 10.0]);
const ROCKFALL_CROSSING_B: StaticBox = block_geometry([-76.5, 3.75, 0.0], [2.5, 0.5, 10.0]);
const ROCKFALL_EXIT: StaticBox = block_geometry([-80.5, 3.75, 0.0], [3.0, 0.5, 10.0]);

const BROKEN_FLIGHTS: [StaticBox; 4] = [
    block_geometry([-85.0, 4.25, 2.0], [3.0, 0.5, 4.0]),
    block_geometry([-89.5, 4.75, -2.0], [3.0, 0.5, 4.0]),
    block_geometry([-94.0, 5.25, 2.0], [3.0, 0.5, 4.0]),
    block_geometry([-98.5, 5.75, -1.5], [3.5, 0.5, 4.0]),
];

const BROKEN_LANDING: StaticBox = block_geometry([-104.0, 5.75, 0.0], [5.0, 0.5, 6.0]);

const FINAL_SAFE: StaticBox = block_geometry([-109.5, 5.75, 0.0], [4.0, 0.5, 6.0]);
const FINAL_LEDGE: StaticBox = block_geometry([-114.5, 6.25, 0.0], [2.5, 0.5, 3.0]);
const FINAL_LANDING: StaticBox = block_geometry([-124.0, 7.0, 0.0], [4.0, 0.5, 5.0]);

pub const EXIT_CENTER: Vec3 = Vec3::new(-130.0, 7.5, 0.0);
pub const EXIT_RADIUS: f32 = 2.0;

const GATE_TERRACE: StaticBox = block_geometry([-130.0, 7.25, 0.0], [6.0, 0.5, 12.0]);
const GATE_LEFT: StaticBox = block_geometry([-132.0, 11.5, -3.5], [1.0, 8.0, 1.0]);
const GATE_RIGHT: StaticBox = block_geometry([-132.0, 11.5, 3.5], [1.0, 8.0, 1.0]);
const GATE_LINTEL: StaticBox = block_geometry([-132.0, 14.5, 0.0], [1.0, 1.0, 8.0]);

pub struct RockTrack {
    pub start: Vec3,
    pub end: Vec3,
    pub period: f32,
    pub phase: f32,
}

pub const ROCK_SIZE: Vec3 = Vec3::new(1.4, 1.6, 1.4);

/// Три камня идут по видимым канавкам с разным периодом и фазой.
pub const ROCK_TRACKS: [RockTrack; 3] = [
    RockTrack {
        start: Vec3::new(-70.3, 4.8, -4.0),
        end: Vec3::new(-70.3, 4.8, 4.0),
        period: 3.0,
        phase: 0.0,
    },
    RockTrack {
        start: Vec3::new(-69.0, 4.8, 4.0),
        end: Vec3::new(-69.0, 4.8, -4.0),
        period: 3.2,
        phase: 0.35,
    },
    RockTrack {
        start: Vec3::new(-76.4, 4.8, -4.0),
        end: Vec3::new(-76.4, 4.8, 4.0),
        period: 2.8,
        phase: 0.7,
    },
];

const fn block_geometry(center: [f32; 3], size: [f32; 3]) -> StaticBox {
    StaticBox {
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
    }
}

fn level_block(geometry: StaticBox, color: [f32; 3]) -> LevelBlock {
    level_block_s(geometry, color, Surface::Stair)
}

fn level_block_s(geometry: StaticBox, color: [f32; 3], surface: Surface) -> LevelBlock {
    LevelBlock {
        geometry,
        color,
        surface,
    }
}

pub fn blocks() -> Vec<LevelBlock> {
    let stone = [0.46, 0.40, 0.31];
    let stair = [0.52, 0.43, 0.30];
    let gate = [0.59, 0.49, 0.30];
    std::iter::once(level_block_s(START, [0.43, 0.37, 0.27], Surface::Terrace))
        .chain(FLIGHT_ONE.map(|geometry| level_block(geometry, stair)))
        .chain(std::iter::once(level_block_s(
            LANDING_ONE,
            stone,
            Surface::Terrace,
        )))
        .chain(FLIGHT_TWO.map(|geometry| level_block(geometry, stair)))
        .chain(std::iter::once(level_block_s(
            LANDING_TWO,
            stone,
            Surface::Terrace,
        )))
        .chain(FLIGHT_THREE.map(|geometry| level_block(geometry, stair)))
        .chain(
            SIDE_ROUTE.map(|geometry| level_block_s(geometry, [0.39, 0.35, 0.30], Surface::Ledge)),
        )
        .chain([level_block_s(ROCKFALL, [0.30, 0.27, 0.24], Surface::Rock)])
        .chain([level_block_s(GATE_LANDING, stone, Surface::Terrace)])
        .chain([
            level_block_s(ROCKFALL_ENTRY, [0.42, 0.37, 0.30], Surface::Terrace),
            level_block_s(ROCKFALL_CROSSING_A, [0.39, 0.35, 0.29], Surface::Terrace),
            level_block_s(ROCKFALL_ISLAND, [0.44, 0.39, 0.31], Surface::Terrace),
            level_block_s(ROCKFALL_CROSSING_B, [0.39, 0.35, 0.29], Surface::Terrace),
            level_block_s(ROCKFALL_EXIT, [0.42, 0.37, 0.30], Surface::Terrace),
        ])
        .chain(BROKEN_FLIGHTS.map(|geometry| level_block(geometry, stair)))
        .chain([level_block_s(BROKEN_LANDING, stone, Surface::Terrace)])
        .chain([
            level_block_s(FINAL_SAFE, stone, Surface::Terrace),
            level_block(FINAL_LEDGE, stair),
            level_block_s(FINAL_LANDING, stone, Surface::Terrace),
        ])
        .chain([level_block_s(GATE_TERRACE, stone, Surface::Terrace)])
        .chain([
            level_block_s(GATE_LEFT, gate, Surface::Gate),
            level_block_s(GATE_RIGHT, gate, Surface::Gate),
            level_block_s(GATE_LINTEL, gate, Surface::Gate),
        ])
        .collect()
}

pub fn decorative_blocks() -> Vec<LevelBlock> {
    let rock = [0.30, 0.27, 0.25];
    let silhouette = [0.28, 0.22, 0.16];
    let mountain_block =
        |center, size| level_block_s(block_geometry(center, size), rock, Surface::Mountain);
    let arch_block =
        |center, size| level_block_s(block_geometry(center, size), silhouette, Surface::Gate);
    let silhouette_block =
        |center, size| level_block_s(block_geometry(center, size), silhouette, Surface::Gate);
    vec![
        // Отдельные высокополигональные пики: разная высота и смещение по сторонам.
        mountain_block([-18.0, 7.0, -34.0], [30.0, 22.0, 20.0]),
        mountain_block([-52.0, 13.0, -40.0], [26.0, 34.0, 18.0]),
        mountain_block([-88.0, 17.0, -36.0], [24.0, 42.0, 16.0]),
        mountain_block([-122.0, 10.0, -38.0], [28.0, 28.0, 18.0]),
        mountain_block([-156.0, 6.0, -34.0], [24.0, 20.0, 16.0]),
        mountain_block([-34.0, 10.0, 36.0], [24.0, 28.0, 18.0]),
        mountain_block([-70.0, 16.0, 42.0], [28.0, 40.0, 18.0]),
        mountain_block([-104.0, 9.0, 38.0], [26.0, 26.0, 16.0]),
        mountain_block([-140.0, 13.0, 44.0], [22.0, 34.0, 16.0]),
        // Дальний ряд мелких пиков.
        mountain_block([-48.0, 6.0, -72.0], [18.0, 18.0, 14.0]),
        mountain_block([-96.0, 7.0, -76.0], [20.0, 20.0, 14.0]),
        mountain_block([-66.0, 6.0, 74.0], [18.0, 16.0, 14.0]),
        mountain_block([-118.0, 7.0, 76.0], [20.0, 18.0, 14.0]),
        silhouette_block([-170.0, 22.0, 0.0], [12.0, 36.0, 16.0]),
        silhouette_block([-170.0, 18.0, -13.0], [7.0, 28.0, 7.0]),
        silhouette_block([-170.0, 18.0, 13.0], [7.0, 28.0, 7.0]),
        arch_block([-11.0, 3.0, -3.5], [0.8, 4.0, 0.8]),
        arch_block([-11.0, 3.0, 3.5], [0.8, 4.0, 0.8]),
        arch_block([-11.0, 5.2, 0.0], [0.8, 0.7, 7.8]),
    ]
}

pub fn crumbling_steps() -> &'static [CrumblingStep] {
    &CRUMBLING_STEPS
}

fn aabb_at(center: Vec3, size: [f32; 3]) -> Aabb {
    let half = Vec3::new(size[0] * 0.5, size[1] * 0.5, size[2] * 0.5);
    Aabb {
        min: center - half,
        max: center + half,
    }
}

/// Коллайдеры алтарей и кайрнов у контрольных точек, чтобы Корвин не
/// проходил сквозь декоративные модели.
pub fn decor_colliders() -> Vec<Aabb> {
    let mut colliders = Vec::new();
    for (index, position) in CHECKPOINT_POSITIONS.iter().enumerate() {
        let near = position.z + 2.3;
        for (offset, size) in [
            (0.25_f32, [1.2, 0.5, 1.2]),
            (0.70, [0.9, 0.4, 0.9]),
            (1.05, [0.6, 0.3, 0.6]),
        ] {
            colliders.push(aabb_at(
                Vec3::new(position.x, position.y + offset, near),
                size,
            ));
        }
        colliders.push(aabb_at(
            Vec3::new(position.x, position.y + 0.5, position.z - 2.3),
            [0.65, 1.0, 0.65],
        ));
        if index % 2 == 0 {
            colliders.push(aabb_at(
                Vec3::new(position.x, position.y + 2.0, near + 0.8),
                [0.16, 3.2, 0.16],
            ));
        }
    }
    colliders
}

pub fn static_colliders() -> Vec<Aabb> {
    let mut colliders: Vec<Aabb> = blocks()
        .into_iter()
        .map(|block| block.geometry.bounds())
        .collect();
    colliders.extend(decor_colliders());
    colliders
}

#[cfg(test)]
pub fn colliders() -> Vec<Aabb> {
    let mut colliders = static_colliders();
    colliders.extend(crumbling_steps().iter().map(|step| step.geometry.bounds()));
    colliders
}

pub const CHECKPOINT_POSITIONS: [Vec3; 4] = [
    Vec3::new(-20.0, 1.5, 0.0),
    Vec3::new(-43.0, 3.0, 0.0),
    Vec3::new(-58.0, 4.0, 0.0),
    Vec3::new(-109.5, 6.0, 0.0),
];

const CHECKPOINT_ZONES: [Aabb; 4] = [
    Aabb {
        min: Vec3::new(-21.0, 1.5, -1.5),
        max: Vec3::new(-19.0, 3.5, 1.5),
    },
    Aabb {
        min: Vec3::new(-44.0, 3.0, -1.5),
        max: Vec3::new(-42.0, 5.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-59.0, 4.0, -1.5),
        max: Vec3::new(-57.0, 6.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-110.5, 6.0, -1.5),
        max: Vec3::new(-108.5, 8.0, 1.5),
    },
];

pub fn checkpoint_zones() -> [Zone; 4] {
    CHECKPOINT_ZONES.map(Zone::one_shot)
}

pub fn exit_contains(point: Vec3) -> bool {
    let offset = point - EXIT_CENTER;
    (0.0..=3.0).contains(&offset.y)
        && offset.x * offset.x + offset.z * offset.z <= EXIT_RADIUS * EXIT_RADIUS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision;

    #[test]
    fn checkpoint_decor_is_solid_but_keeps_the_center_free() {
        assert!(!decor_colliders().is_empty());
        for position in CHECKPOINT_POSITIONS {
            assert!(
                !decor_colliders()
                    .iter()
                    .any(|collider| collider.contains(position))
            );
        }
    }

    #[test]
    fn fragile_steps_have_a_bright_warning_color() {
        for step in &CRUMBLING_STEPS {
            assert!(step.warning_color[0] > 2.0);
            assert!(step.warning_color[0] > step.color[0] * 4.0);
            assert!(step.warning_color[0] > step.warning_color[2] * 20.0);
        }
    }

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
        route.extend(crumbling_steps()[..3].iter().map(|step| step.geometry));
        route.extend([FLIGHT_TWO[0], FLIGHT_TWO[1], FLIGHT_TWO[2], LANDING_TWO]);
        for pair in route.windows(2) {
            let rise = pair[1].bounds().max.y - pair[0].bounds().max.y;
            assert!((0.0..=0.5).contains(&rise));
            let gap = (pair[0].bounds().min.x - pair[1].bounds().max.x).max(0.0);
            assert!(gap <= 2.0);
        }
    }

    #[test]
    fn crumbling_run_connects_two_permanent_landings() {
        let steps = &crumbling_steps()[..3];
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
        assert!((0.5..=1.5).contains(&exit_gap));
    }

    #[test]
    fn rockfall_blocks_the_main_ascent_and_side_ledge_bypasses_it() {
        let rock = ROCKFALL.bounds();
        let step = FLIGHT_THREE[0];
        let player = collision::player_bounds(step.center.with_y(step.bounds().max.y));
        assert!(player.min.x < rock.max.x && player.max.x > rock.min.x);
        assert!(player.min.y < rock.max.y && player.max.y > rock.min.y);
        assert!(player.min.z < rock.max.z && player.max.z > rock.min.z);
        assert!(rock.max.y > LANDING_TWO.bounds().max.y + 1.33);

        let side = [
            LANDING_TWO,
            SIDE_ROUTE[0],
            SIDE_ROUTE[1],
            SIDE_ROUTE[2],
            SIDE_ROUTE[3],
            GATE_LANDING,
        ];
        for pair in side.windows(2) {
            let a = pair[0].bounds();
            let b = pair[1].bounds();
            let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
            let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
            assert!(dx.hypot(dz) <= 2.0);
            let rise = b.max.y - a.max.y;
            assert!((0.0..=0.5).contains(&rise));
            assert!(pair[0].size.z >= 2.0 && pair[1].size.z >= 2.0);
        }
    }

    #[test]
    fn rockfall_route_has_waiting_platforms_and_visible_gaps() {
        let route = [
            GATE_LANDING,
            ROCKFALL_ENTRY,
            ROCKFALL_CROSSING_A,
            ROCKFALL_ISLAND,
            ROCKFALL_CROSSING_B,
            ROCKFALL_EXIT,
        ];
        for pair in route.windows(2) {
            let a = pair[0].bounds();
            let b = pair[1].bounds();
            let gap = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
            assert!((0.5..=2.0).contains(&gap));
            assert_eq!(a.max.y, b.max.y);
        }
        let obstacles = colliders();
        for position in [-65.0, -73.0, -80.5] {
            assert!(collision::has_support(
                Vec3::new(position, 4.0, 0.0),
                &obstacles
            ));
        }
    }

    #[test]
    fn moving_rock_paths_stay_over_the_crossing_platforms() {
        assert_eq!(ROCK_TRACKS.len(), 3);
        for (index, track) in ROCK_TRACKS.iter().enumerate() {
            let platform = if index < 2 {
                ROCKFALL_CROSSING_A.bounds()
            } else {
                ROCKFALL_CROSSING_B.bounds()
            };
            for point in [track.start, track.end] {
                assert!(point.x >= platform.min.x && point.x <= platform.max.x);
                assert!(point.z >= platform.min.z && point.z <= platform.max.z);
                assert!(point.y > platform.max.y);
            }
        }
    }

    #[test]
    fn broken_flights_alternate_sides_with_visible_jumpable_gaps() {
        let route = [
            ROCKFALL_EXIT,
            BROKEN_FLIGHTS[0],
            BROKEN_FLIGHTS[1],
            BROKEN_FLIGHTS[2],
            BROKEN_FLIGHTS[3],
            BROKEN_LANDING,
        ];
        for pair in route.windows(2) {
            let a = pair[0].bounds();
            let b = pair[1].bounds();
            let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
            let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
            assert!((0.8..=2.0).contains(&dx.hypot(dz)));
            assert!((0.0..=0.5).contains(&(b.max.y - a.max.y)));
        }
        for pair in BROKEN_FLIGHTS.windows(2) {
            assert_ne!(pair[0].center.z.signum(), pair[1].center.z.signum());
        }
    }

    #[test]
    fn final_stair_combines_narrow_ledges_and_crumbling_steps() {
        let route = [
            BROKEN_LANDING,
            FINAL_SAFE,
            FINAL_LEDGE,
            crumbling_steps()[3].geometry,
            crumbling_steps()[4].geometry,
            FINAL_LANDING,
            GATE_TERRACE,
        ];
        for pair in route.windows(2) {
            let a = pair[0].bounds();
            let b = pair[1].bounds();
            let gap = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
            assert!((0.5..=2.0).contains(&gap));
            assert!((0.0..=0.5).contains(&(b.max.y - a.max.y)));
        }
        assert!(FINAL_LEDGE.bounds().size().z < BROKEN_LANDING.bounds().size().z);
        assert!(collision::has_support(
            Vec3::new(-109.5, 6.0, 0.0),
            &colliders()
        ));
    }

    #[test]
    fn all_route_gaps_are_visible_and_within_jump_reach() {
        let route = vec![
            START,
            FLIGHT_ONE[0],
            FLIGHT_ONE[1],
            FLIGHT_ONE[2],
            LANDING_ONE,
            crumbling_steps()[0].geometry,
            crumbling_steps()[1].geometry,
            crumbling_steps()[2].geometry,
            FLIGHT_TWO[0],
            FLIGHT_TWO[1],
            FLIGHT_TWO[2],
            LANDING_TWO,
            SIDE_ROUTE[0],
            SIDE_ROUTE[1],
            SIDE_ROUTE[2],
            SIDE_ROUTE[3],
            GATE_LANDING,
            ROCKFALL_ENTRY,
            ROCKFALL_CROSSING_A,
            ROCKFALL_ISLAND,
            ROCKFALL_CROSSING_B,
            ROCKFALL_EXIT,
            BROKEN_FLIGHTS[0],
            BROKEN_FLIGHTS[1],
            BROKEN_FLIGHTS[2],
            BROKEN_FLIGHTS[3],
            BROKEN_LANDING,
            FINAL_SAFE,
            FINAL_LEDGE,
            crumbling_steps()[3].geometry,
            crumbling_steps()[4].geometry,
            FINAL_LANDING,
            GATE_TERRACE,
        ];
        for pair in route.windows(2) {
            let a = pair[0].bounds();
            let b = pair[1].bounds();
            let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0.0);
            let dz = (a.min.z - b.max.z).max(b.min.z - a.max.z).max(0.0);
            assert!((0.5..=2.0).contains(&dx.hypot(dz)));
            assert!((0.0..=0.5).contains(&(b.max.y - a.max.y)));
        }
    }

    #[test]
    fn decorations_do_not_add_colliders_and_frame_a_distant_amber_silhouette() {
        let decorations = decorative_blocks();
        assert!(!decorations.is_empty());
        let colliders = static_colliders();
        for block in &decorations {
            let bounds = block.geometry.bounds();
            assert!(
                !colliders
                    .iter()
                    .any(|collider| collider.min == bounds.min && collider.max == bounds.max)
            );
        }
        let far: Vec<_> = decorations
            .iter()
            .filter(|block| block.geometry.center.x < -160.0)
            .collect();
        assert!(far.len() >= 3);
        for tower in far {
            assert!(tower.geometry.center.distance(EXIT_CENTER) > 30.0);
            assert!(tower.geometry.bounds().max.y > GATE_LINTEL.bounds().max.y);
        }
    }

    #[test]
    fn chapter_checkpoints_are_ordered_supported_and_lead_to_the_exit() {
        let obstacles = colliders();
        for pair in CHECKPOINT_POSITIONS.windows(2) {
            assert!(pair[1].x < pair[0].x);
        }
        for (index, zone) in CHECKPOINT_ZONES.iter().enumerate() {
            let position = CHECKPOINT_POSITIONS[index];
            assert!(zone.contains(position));
            assert!(collision::has_support(position, &obstacles));
        }
        assert!(EXIT_CENTER.x < CHECKPOINT_POSITIONS[3].x);
        assert!(exit_contains(EXIT_CENTER));
    }

    #[test]
    fn gate_terrace_is_reachable_and_clear_between_pillars() {
        let obstacles = colliders();
        assert!(collision::has_support(EXIT_CENTER, &obstacles));
        let player = collision::player_bounds(EXIT_CENTER);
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
        assert!(exit_contains(EXIT_CENTER));
        assert!(!exit_contains(EXIT_CENTER + Vec3::X * (EXIT_RADIUS + 0.1)));
    }
}
