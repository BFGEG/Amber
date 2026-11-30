use bfge::math::Vec3;

use crate::{
    world::{Aabb, StaticBox},
    zone::Zone,
};

pub const START_POSITION: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const INITIAL_DIRECTION: Vec3 = Vec3::new(-1.0, -0.28, 0.0);

#[derive(Clone, Copy)]
pub struct LevelBlock {
    pub geometry: StaticBox,
    pub color: [f32; 3],
}

const fn block(center: [f32; 3], size: [f32; 3]) -> StaticBox {
    StaticBox {
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
    }
}

const STONE: [f32; 3] = [0.48, 0.53, 0.63];
const LIGHT_STONE: [f32; 3] = [0.61, 0.66, 0.75];
const TRIM: [f32; 3] = [0.90, 0.68, 0.32];

// Торцы опор касаются точно. Наложенных горизонтальных граней нет.
const ENTRANCE: StaticBox = block([0.0, -0.5, 0.0], [10.0, 1.0, 8.0]);
const STONE_BRIDGE: StaticBox = block([-6.5, -0.35, 0.0], [3.0, 0.7, 3.0]);
const WAITING_TERRACE: StaticBox = block([-9.5, -0.5, 0.0], [3.0, 1.0, 6.0]);
pub const PHASE_BRIDGES: [StaticBox; 5] = [
    block([-14.25, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-23.75, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-33.25, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-97.5, 2.15, -1.6], [7.0, 0.7, 3.0]),
    block([-107.25, 2.15, 0.2], [6.5, 0.7, 3.0]),
];
const ISLANDS: [StaticBox; 2] = [
    block([-19.0, -0.5, 0.0], [3.0, 1.0, 4.5]),
    block([-28.5, -0.5, 0.0], [3.0, 1.0, 4.5]),
];
const BALCONY: StaticBox = block([-38.5, -0.5, 0.0], [4.0, 1.0, 6.0]);
pub const TOUCH_PLATFORM: StaticBox = block([-43.75, -0.35, 0.0], [6.5, 0.7, 3.0]);
const TOUCH_LANDING: StaticBox = block([-49.0, -0.5, 0.0], [4.0, 1.0, 6.0]);
pub const TOUCH_PLATFORMS: [StaticBox; 4] = [
    TOUCH_PLATFORM,
    block([-54.25, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-60.75, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-67.25, -0.35, 0.0], [6.5, 0.7, 3.0]),
];
const TOUCH_FINISH: StaticBox = block([-72.5, -0.5, 0.0], [4.0, 1.0, 6.0]);
pub const MOVING_START: StaticBox = block([-75.5, -0.35, 0.0], [2.0, 0.7, 3.0]);
pub const MOVING_END_X: f32 = -80.0;
pub const MOVING_SPEED: f32 = 1.5;
const MOVING_LANDING: StaticBox = block([-83.0, -0.5, 0.0], [4.0, 1.0, 6.0]);
pub const LIFT_START: StaticBox = block([-86.5, -0.35, 0.0], [3.0, 0.7, 3.0]);
pub const LIFT_END_Y: f32 = 2.15;
pub const LIFT_SPEED: f32 = 1.0;
const UPPER_BALCONY: StaticBox = block([-90.5, 2.0, 0.0], [5.0, 1.0, 6.0]);
const TOWER_ISLAND: StaticBox = block([-102.5, 2.0, -1.8], [3.0, 1.0, 5.0]);
const SECOND_TOWER: StaticBox = block([-113.5, 2.0, 1.2], [6.0, 1.0, 6.0]);
pub const DAWN_GALLERY: [StaticBox; 4] = [
    block([-119.75, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-128.55, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-135.05, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-143.85, 2.15, 1.2], [6.5, 0.7, 4.0]),
];
pub const DAWN_DISAPPEAR_AT: [f32; 4] = [7.0, 11.0, 15.0, 19.0];
pub const DAWN_WARNING_SECONDS: f32 = 1.0;
const EXIT_TERRACE: StaticBox = block([-150.1, 2.0, 1.2], [6.0, 1.0, 8.0]);
pub const EXIT_CENTER: Vec3 = Vec3::new(-151.4, 2.5, 1.2);
pub const EXIT_RADIUS: f32 = 0.9;
pub const EXIT_ZONE: Aabb = Aabb {
    min: Vec3::new(-152.4, 2.5, 0.2),
    max: Vec3::new(-150.4, 4.5, 2.2),
};
pub const TIMER_SECONDS: f32 = 25.0;
pub const TIMER_TRIGGER: Aabb = Aabb {
    min: Vec3::new(-116.0, 2.5, -0.5),
    max: Vec3::new(-114.5, 4.5, 3.0),
};
pub const TIMER_FINISH: Aabb = Aabb {
    min: Vec3::new(-149.6, 2.5, -0.5),
    max: Vec3::new(-148.1, 4.5, 3.0),
};
pub const PHASE_COLOR: [f32; 3] = [0.38, 0.80, 0.92];
pub const WARNING_COLOR: [f32; 3] = [0.98, 0.56, 0.18];
pub const WARNING_FLASH_COLOR: [f32; 3] = [1.0, 0.94, 0.58];
pub const EDGE_COLOR: [f32; 3] = [0.87, 0.98, 1.0];
pub const TOUCH_COLOR: [f32; 3] = [0.73, 0.49, 0.87];
pub const TOUCH_WARNING_COLOR: [f32; 3] = [1.0, 0.46, 0.49];
pub const TOUCH_FLASH_COLOR: [f32; 3] = [1.0, 0.86, 0.67];
pub const MOVING_COLOR: [f32; 3] = [0.93, 0.72, 0.35];
pub const LIFT_COLOR: [f32; 3] = [0.52, 0.88, 0.64];
pub const DAWN_COLOR: [f32; 3] = [0.89, 0.78, 0.59];
pub const DAWN_WARNING_COLOR: [f32; 3] = [1.0, 0.42, 0.27];

pub fn phase_edges(bridge: StaticBox) -> [StaticBox; 4] {
    let center = bridge.center;
    let half_x = bridge.size.x * 0.5;
    let half_z = bridge.size.z * 0.5;
    let top = center.y + bridge.size.y * 0.5 + 0.035;
    [
        block(
            [center.x - half_x + 0.07, top, center.z],
            [0.14, 0.07, bridge.size.z],
        ),
        block(
            [center.x + half_x - 0.07, top, center.z],
            [0.14, 0.07, bridge.size.z],
        ),
        block(
            [center.x, top, center.z - half_z + 0.07],
            [bridge.size.x, 0.07, 0.14],
        ),
        block(
            [center.x, top, center.z + half_z - 0.07],
            [bridge.size.x, 0.07, 0.14],
        ),
    ]
}

// Ограда ограничивает только боковые и дальнюю кромку, проход по оси свободен.
const RAILS: [StaticBox; 17] = [
    block([0.0, 0.35, -4.0], [10.0, 0.7, 0.25]),
    block([0.0, 0.35, 4.0], [10.0, 0.7, 0.25]),
    block([-38.5, 0.35, -3.0], [4.0, 0.7, 0.25]),
    block([-38.5, 0.35, 3.0], [4.0, 0.7, 0.25]),
    block([-49.0, 0.35, -3.0], [4.0, 0.7, 0.25]),
    block([-49.0, 0.35, 3.0], [4.0, 0.7, 0.25]),
    block([-72.5, 0.35, -3.0], [4.0, 0.7, 0.25]),
    block([-72.5, 0.35, 3.0], [4.0, 0.7, 0.25]),
    block([-83.0, 0.35, -3.0], [4.0, 0.7, 0.25]),
    block([-83.0, 0.35, 3.0], [4.0, 0.7, 0.25]),
    block([-90.5, 2.85, -3.0], [5.0, 0.7, 0.25]),
    block([-90.5, 2.85, 3.0], [5.0, 0.7, 0.25]),
    block([-113.5, 2.85, -1.8], [6.0, 0.7, 0.25]),
    block([-113.5, 2.85, 4.2], [6.0, 0.7, 0.25]),
    block([-150.1, 2.85, -2.8], [6.0, 0.7, 0.25]),
    block([-150.1, 2.85, 5.2], [6.0, 0.7, 0.25]),
    block([-153.1, 2.85, 1.2], [0.25, 0.7, 8.0]),
];
const BACKGROUND_TOWERS: [StaticBox; 2] = [
    block([-31.0, -15.0, -21.0], [4.0, 36.0, 4.0]),
    block([-38.0, -15.0, 22.0], [5.0, 38.0, 5.0]),
];

pub const CHECKPOINT_POSITIONS: [Vec3; 4] = [
    Vec3::new(-38.5, 0.0, 0.0),
    Vec3::new(-83.0, 0.0, 0.0),
    Vec3::new(-91.0, 2.5, 0.0),
    Vec3::new(-113.0, 2.5, 1.2),
];
pub const CHECKPOINT_ZONES: [Aabb; 4] = [
    Aabb {
        min: Vec3::new(-39.5, 0.0, -1.5),
        max: Vec3::new(-37.5, 2.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-84.0, 0.0, -1.5),
        max: Vec3::new(-82.0, 2.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-92.0, 2.5, -1.5),
        max: Vec3::new(-90.0, 4.5, 1.5),
    },
    Aabb {
        min: Vec3::new(-114.0, 2.5, 0.0),
        max: Vec3::new(-112.0, 4.5, 2.4),
    },
];

pub fn checkpoint_zones() -> [Zone; 4] {
    CHECKPOINT_ZONES.map(Zone::one_shot)
}

pub fn blocks() -> Vec<LevelBlock> {
    [
        (ENTRANCE, STONE),
        (STONE_BRIDGE, LIGHT_STONE),
        (WAITING_TERRACE, STONE),
        (ISLANDS[0], LIGHT_STONE),
        (ISLANDS[1], LIGHT_STONE),
        (BALCONY, STONE),
        (TOUCH_LANDING, STONE),
        (TOUCH_FINISH, STONE),
        (MOVING_LANDING, STONE),
        (UPPER_BALCONY, LIGHT_STONE),
        (TOWER_ISLAND, STONE),
        (SECOND_TOWER, LIGHT_STONE),
        (EXIT_TERRACE, STONE),
    ]
    .into_iter()
    .chain(RAILS.map(|rail| (rail, LIGHT_STONE)))
    .map(|(geometry, color)| LevelBlock { geometry, color })
    .collect()
}

pub fn decoration() -> Vec<LevelBlock> {
    let surface_marks = [
        (block([-4.4, 0.025, 0.0], [0.12, 0.05, 3.0]), TRIM),
        (block([-6.5, 0.025, 0.0], [2.75, 0.05, 0.12]), TRIM),
        (block([-10.82, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-17.68, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-20.32, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-27.18, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-29.82, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-36.68, 0.03, 0.0], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-40.32, 0.03, 0.0], [0.16, 0.06, 3.0]), TOUCH_COLOR),
        (block([-47.18, 0.03, 0.0], [0.16, 0.06, 3.0]), TOUCH_COLOR),
        (block([-50.82, 0.03, 0.0], [0.16, 0.06, 3.0]), TOUCH_COLOR),
        (block([-70.68, 0.03, 0.0], [0.16, 0.06, 3.0]), TOUCH_COLOR),
        (block([-74.32, 0.03, 0.0], [0.16, 0.06, 3.0]), MOVING_COLOR),
        (block([-81.18, 0.03, 0.0], [0.16, 0.06, 3.0]), MOVING_COLOR),
        (block([-84.82, 0.03, 0.0], [0.16, 0.06, 3.0]), LIFT_COLOR),
        (block([-88.18, 2.53, 0.0], [0.16, 0.06, 3.0]), LIFT_COLOR),
        (block([-92.82, 2.53, -1.6], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-101.18, 2.53, -1.6], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-103.82, 2.53, 0.2], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-110.68, 2.53, 0.2], [0.16, 0.06, 3.0]), PHASE_COLOR),
        (block([-114.5, 2.53, 1.2], [0.18, 0.06, 3.0]), TRIM),
        (block([-148.1, 2.53, 1.2], [0.18, 0.06, 4.0]), LIFT_COLOR),
    ];
    let foundations = [
        block([0.0, -7.0, 0.0], [5.0, 12.0, 5.0]),
        block([-9.5, -7.0, 0.0], [1.8, 12.0, 1.8]),
        block([-19.0, -7.0, 0.0], [1.8, 12.0, 1.8]),
        block([-28.5, -7.0, 0.0], [1.8, 12.0, 1.8]),
        block([-38.5, -7.0, 0.0], [2.5, 12.0, 2.5]),
        block([-49.0, -7.0, 0.0], [2.5, 12.0, 2.5]),
        block([-72.5, -7.0, 0.0], [2.5, 12.0, 2.5]),
        block([-83.0, -7.0, 0.0], [2.5, 12.0, 2.5]),
        block([-90.5, -5.0, 0.0], [2.5, 12.0, 2.5]),
        block([-102.5, -5.0, -1.8], [1.8, 12.0, 1.8]),
        block([-113.5, -5.0, 1.2], [2.5, 12.0, 2.5]),
        block([-150.1, -5.0, 1.2], [2.5, 12.0, 2.5]),
    ];
    surface_marks
        .into_iter()
        .map(|(geometry, color)| LevelBlock { geometry, color })
        .chain(foundations.map(|geometry| LevelBlock {
            geometry,
            color: [0.34, 0.40, 0.51],
        }))
        .chain(BACKGROUND_TOWERS.map(|geometry| LevelBlock {
            geometry,
            color: [0.28, 0.34, 0.45],
        }))
        .collect()
}

pub fn colliders() -> Vec<Aabb> {
    blocks()
        .into_iter()
        .map(|block| block.geometry.bounds())
        .collect()
}

pub fn fell_below_scene(position: Vec3) -> bool {
    position.y < -4.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        collision::has_support,
        simulation::{FixedClock, Player, SpeedMode},
    };

    #[test]
    fn straight_route_has_safe_waiting_place_and_balcony() {
        let colliders = colliders();
        for x in [0.0, -5.0, -6.5, -8.0, -9.5, -10.5, -19.0, -28.5] {
            assert!(has_support(Vec3::new(x, 0.0, 0.0), &colliders), "x={x}");
        }
        let mut player = Player::new(START_POSITION);
        for _ in 0..200 {
            player.fixed_update(
                -Vec3::X,
                false,
                SpeedMode::Normal,
                FixedClock::STEP as f32,
                &colliders,
            );
            assert!(player.grounded, "провал на x={}", player.position.x);
            if player.position.x < -9.5 {
                return;
            }
        }
        panic!("площадка ожидания недостижима");
    }

    #[test]
    fn remote_towers_cannot_be_mistaken_for_next_landing() {
        assert!(BACKGROUND_TOWERS[0].bounds().min.z < -15.0);
        assert!(BACKGROUND_TOWERS[1].bounds().max.z > 15.0);
        assert!(fell_below_scene(Vec3::new(-12.0, -4.1, 0.0)));
        assert!(!fell_below_scene(START_POSITION));
    }

    #[test]
    fn moving_platform_gap_cannot_be_jump_skipped() {
        let colliders = [TOUCH_FINISH.bounds(), MOVING_LANDING.bounds()];
        let mut player = Player::new(TOUCH_FINISH.center.with_y(0.0));
        let dt = FixedClock::STEP as f32;
        for _ in 0..60 {
            if player.position.x <= TOUCH_FINISH.bounds().min.x + 0.8 {
                break;
            }
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &colliders);
        }
        assert!(player.grounded);
        player.fixed_update(-Vec3::X, true, SpeedMode::Normal, dt, &colliders);
        let mut landed = false;
        for _ in 0..120 {
            player.fixed_update(-Vec3::X, false, SpeedMode::Normal, dt, &colliders);
            landed |= player.grounded && player.position.x <= MOVING_LANDING.bounds().max.x;
            if player.position.y < -2.0 {
                break;
            }
        }
        assert!(!landed, "дальний берег достижим без движущейся плиты");
    }
}
