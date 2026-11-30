use bfge::math::Vec3;

use crate::{
    reflection::{Affinity, ReflectionBlock},
    world::{Aabb, StaticBox},
    zone::Zone,
};

pub const START_POSITION: Vec3 = Vec3::new(18.0, 0.0, 0.0);

const INTRO_START: ReflectionBlock = block(
    [16.0, -0.25, 0.0],
    [6.0, 0.5, 8.0],
    [0.48, 0.40, 0.27],
    Affinity::Common,
);

const INTRO_PATH: ReflectionBlock = block(
    [9.0, -0.25, 0.0],
    [8.0, 0.5, 6.0],
    [0.44, 0.37, 0.25],
    Affinity::Common,
);

const INTRO_OBSTACLE: ReflectionBlock = block(
    [9.0, 0.25, 0.0],
    [1.0, 0.5, 3.0],
    [0.58, 0.50, 0.36],
    Affinity::Common,
);

const COMMON_START: ReflectionBlock = block(
    [0.0, -0.25, 0.0],
    [7.0, 0.5, 6.0],
    [0.46, 0.38, 0.26],
    Affinity::Common,
);

const AMBER_MARKER: ReflectionBlock = block(
    [0.0, 0.25, 2.4],
    [1.0, 0.5, 1.0],
    [0.65, 0.42, 0.18],
    Affinity::Amber,
);

const SHADOW_LANDING: ReflectionBlock = block(
    [-7.0, -0.25, 0.0],
    [4.5, 0.5, 5.0],
    [0.24, 0.32, 0.46],
    Affinity::Shadow,
);

const COMMON_EXIT: ReflectionBlock = block(
    [-12.0, -0.25, 0.0],
    [4.0, 0.5, 6.0],
    [0.46, 0.38, 0.26],
    Affinity::Common,
);

const CHECKPOINT_PATH: ReflectionBlock = block(
    [-17.0, -0.25, 0.0],
    [6.0, 0.5, 6.0],
    [0.40, 0.36, 0.29],
    Affinity::Common,
);

const SHADOW_BRIDGE: ReflectionBlock = block(
    [-23.5, -0.25, 0.0],
    [7.0, 0.5, 3.5],
    [0.22, 0.30, 0.45],
    Affinity::Shadow,
);

const BRIDGE_FAR_BANK: ReflectionBlock = block(
    [-29.0, -0.25, 0.0],
    [4.0, 0.5, 7.0],
    [0.44, 0.37, 0.25],
    Affinity::Common,
);

const AMBER_CLIFF: ReflectionBlock = block(
    [-34.0, 1.75, 0.0],
    [1.0, 4.0, 7.0],
    [0.52, 0.34, 0.20],
    Affinity::Amber,
);

const SHADOW_LEDGES: [ReflectionBlock; 3] = [
    block(
        [-33.0, 0.25, 0.0],
        [3.0, 0.5, 4.0],
        [0.25, 0.34, 0.48],
        Affinity::Shadow,
    ),
    block(
        [-36.0, 0.75, 1.2],
        [3.2, 0.5, 4.0],
        [0.23, 0.32, 0.46],
        Affinity::Shadow,
    ),
    block(
        [-39.0, 1.25, -0.8],
        [3.2, 0.5, 4.0],
        [0.21, 0.30, 0.44],
        Affinity::Shadow,
    ),
];

const LEDGE_SUMMIT: ReflectionBlock = block(
    [-43.0, 1.75, 0.0],
    [5.0, 0.5, 7.0],
    [0.43, 0.38, 0.30],
    Affinity::Common,
);

const AMBER_GORGE_PLATFORM: ReflectionBlock = block(
    [-48.0, 1.75, -0.8],
    [3.0, 0.5, 4.0],
    [0.62, 0.40, 0.20],
    Affinity::Amber,
);

const SHADOW_GORGE_PLATFORM: ReflectionBlock = block(
    [-52.0, 1.75, 0.8],
    [3.0, 0.5, 4.0],
    [0.22, 0.31, 0.47],
    Affinity::Shadow,
);

const GORGE_EXIT: ReflectionBlock = block(
    [-57.0, 1.75, 0.0],
    [5.0, 0.5, 7.0],
    [0.43, 0.38, 0.30],
    Affinity::Common,
);

const DIRECT_ROUTE_WALL: ReflectionBlock = block(
    [-61.0, 2.75, 0.0],
    [1.0, 2.0, 7.0],
    [0.38, 0.34, 0.30],
    Affinity::Common,
);

const SHADOW_SIDE_ROUTE: [ReflectionBlock; 2] = [
    block(
        [-60.0, 1.75, 4.5],
        [4.0, 0.5, 3.0],
        [0.23, 0.32, 0.46],
        Affinity::Shadow,
    ),
    block(
        [-64.0, 1.75, 5.5],
        [4.0, 0.5, 3.0],
        [0.21, 0.30, 0.44],
        Affinity::Shadow,
    ),
];

const SIDE_ROUTE_EXIT: ReflectionBlock = block(
    [-68.0, 1.75, 2.5],
    [6.0, 0.5, 6.0],
    [0.43, 0.38, 0.30],
    Affinity::Common,
);

const TOWER_FINALE: [ReflectionBlock; 5] = [
    block(
        [-73.0, 1.75, 2.5],
        [3.0, 0.5, 4.0],
        [0.62, 0.40, 0.20],
        Affinity::Amber,
    ),
    block(
        [-76.5, 2.25, 2.5],
        [3.0, 0.5, 4.0],
        [0.58, 0.36, 0.18],
        Affinity::Amber,
    ),
    block(
        [-80.0, 2.75, 2.5],
        [4.0, 0.5, 5.0],
        [0.44, 0.39, 0.31],
        Affinity::Common,
    ),
    block(
        [-84.0, 3.25, 1.0],
        [3.5, 0.5, 4.0],
        [0.22, 0.31, 0.47],
        Affinity::Shadow,
    ),
    block(
        [-88.0, 3.75, 2.5],
        [5.0, 0.5, 6.0],
        [0.45, 0.40, 0.32],
        Affinity::Common,
    ),
];

const OVERLOOK: ReflectionBlock = block(
    [-94.0, 3.75, 2.5],
    [7.0, 0.5, 10.0],
    [0.46, 0.41, 0.33],
    Affinity::Common,
);

const AMBER_SILHOUETTE: [ReflectionBlock; 3] = [
    block(
        [-120.0, 8.0, 2.5],
        [5.0, 12.0, 8.0],
        [0.32, 0.22, 0.15],
        Affinity::Common,
    ),
    block(
        [-119.0, 7.0, -4.5],
        [3.0, 10.0, 3.0],
        [0.28, 0.19, 0.14],
        Affinity::Common,
    ),
    block(
        [-119.0, 7.0, 9.5],
        [3.0, 10.0, 3.0],
        [0.28, 0.19, 0.14],
        Affinity::Common,
    ),
];

pub const EXIT_CENTER: Vec3 = Vec3::new(-95.0, 4.0, 2.5);
pub const EXIT_RADIUS: f32 = 2.0;

pub const CHECKPOINT_POSITIONS: [Vec3; 4] = [
    Vec3::new(-12.0, 0.0, 0.0),
    Vec3::new(-18.0, 0.0, 0.0),
    Vec3::new(-43.0, 2.0, 0.0),
    Vec3::new(-68.0, 2.0, 2.5),
];

const CHECKPOINT_ZONES: [Aabb; 4] = [
    Aabb {
        min: Vec3::new(-13.0, 0.0, -1.5),
        max: Vec3::new(-11.0, 2.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-19.0, 0.0, -1.5),
        max: Vec3::new(-17.0, 2.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-44.0, 2.0, -1.5),
        max: Vec3::new(-42.0, 4.0, 1.5),
    },
    Aabb {
        min: Vec3::new(-69.0, 2.0, 1.0),
        max: Vec3::new(-67.0, 4.0, 4.0),
    },
];

const fn block(
    center: [f32; 3],
    size: [f32; 3],
    color: [f32; 3],
    affinity: Affinity,
) -> ReflectionBlock {
    ReflectionBlock {
        geometry: StaticBox {
            center: Vec3::from_array(center),
            size: Vec3::from_array(size),
        },
        color,
        affinity,
    }
}

pub fn blocks() -> Vec<ReflectionBlock> {
    vec![
        INTRO_START,
        INTRO_PATH,
        INTRO_OBSTACLE,
        COMMON_START,
        AMBER_MARKER,
        SHADOW_LANDING,
        COMMON_EXIT,
        CHECKPOINT_PATH,
        SHADOW_BRIDGE,
        BRIDGE_FAR_BANK,
        AMBER_CLIFF,
    ]
    .into_iter()
    .chain(SHADOW_LEDGES)
    .chain([
        LEDGE_SUMMIT,
        AMBER_GORGE_PLATFORM,
        SHADOW_GORGE_PLATFORM,
        GORGE_EXIT,
        DIRECT_ROUTE_WALL,
    ])
    .chain(SHADOW_SIDE_ROUTE)
    .chain([SIDE_ROUTE_EXIT])
    .chain(TOWER_FINALE)
    .chain([OVERLOOK])
    .chain(AMBER_SILHOUETTE)
    .collect()
}

pub fn exit_contains(point: Vec3) -> bool {
    let offset = point - EXIT_CENTER;
    (0.0..=3.0).contains(&offset.y)
        && offset.x * offset.x + offset.z * offset.z <= EXIT_RADIUS * EXIT_RADIUS
}

pub fn checkpoint_zones() -> [Zone; 4] {
    CHECKPOINT_ZONES.map(Zone::one_shot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{collision, reflection::Reflection, simulation};

    #[test]
    fn destination_support_exists_only_in_shadow() {
        let mut world = crate::reflection::ReflectionWorld::new(
            blocks().into_iter().map(ReflectionBlock::collider),
        );
        let landing = SHADOW_LANDING.geometry.center.with_y(0.0);
        assert!(!collision::has_support(landing, &world.active_colliders()));
        assert_eq!(
            world.try_switch(START_POSITION),
            crate::reflection::SwitchResult::Switched
        );
        assert!(collision::has_support(landing, &world.active_colliders()));
    }

    #[test]
    fn switching_in_air_preserves_position_and_velocity_and_allows_landing() {
        let mut world = crate::reflection::ReflectionWorld::new(
            blocks().into_iter().map(ReflectionBlock::collider),
        );
        let mut player = simulation::Player::new(Vec3::new(1.5, 0.0, 0.0));
        player.fixed_update(
            Vec3::ZERO,
            false,
            simulation::SpeedMode::Normal,
            simulation::FixedClock::STEP as f32,
            &world.active_colliders(),
        );
        let mut jumped = false;
        let mut switched = false;
        for _ in 0..150 {
            let jump = !jumped && player.position.x < -1.5;
            player.fixed_update(
                -Vec3::X,
                jump,
                simulation::SpeedMode::Normal,
                simulation::FixedClock::STEP as f32,
                &world.active_colliders(),
            );
            jumped |= jump;
            if jumped && !switched && player.position.x < -3.0 {
                let position = player.position;
                let horizontal_velocity = player.horizontal_velocity;
                let vertical_velocity = player.vertical_velocity;
                assert_eq!(
                    world.try_switch(player.position),
                    crate::reflection::SwitchResult::Switched
                );
                assert_eq!(player.position, position);
                assert_eq!(player.horizontal_velocity, horizontal_velocity);
                assert_eq!(player.vertical_velocity, vertical_velocity);
                switched = true;
            }
            if switched && player.grounded && player.position.x < -5.0 {
                assert_eq!(world.active(), Reflection::Shadow);
                assert!(player.position.x > SHADOW_LANDING.geometry.bounds().min.x);
                return;
            }
        }
        panic!("персонаж не приземлился на опору другого Отражения");
    }

    #[test]
    fn chapter_checkpoints_are_ordered_and_exit_follows_the_last() {
        for pair in CHECKPOINT_POSITIONS.windows(2) {
            assert!(pair[1].x < pair[0].x);
        }
        let last = CHECKPOINT_POSITIONS
            .last()
            .expect("в главе есть контрольные точки");
        assert!(EXIT_CENTER.x < last.x);
        for (index, zone) in CHECKPOINT_ZONES.iter().enumerate() {
            assert!(zone.contains(CHECKPOINT_POSITIONS[index]));
        }
    }

    #[test]
    fn both_checkpoint_positions_have_common_support() {
        for position in CHECKPOINT_POSITIONS {
            for reflection in [Reflection::Amber, Reflection::Shadow] {
                let mut world = crate::reflection::ReflectionWorld::new(
                    blocks().into_iter().map(ReflectionBlock::collider),
                );
                world.restore(reflection);
                assert!(collision::has_support(position, &world.active_colliders()));
            }
        }
    }

    #[test]
    fn intro_is_wide_safe_and_leads_to_a_short_readable_gap() {
        let colliders: Vec<_> = blocks()
            .into_iter()
            .filter(|block| block.affinity.is_active(Reflection::Amber))
            .map(|block| block.geometry.bounds())
            .collect();
        let all_blocks = blocks();
        let intro_start = all_blocks[0].geometry;
        let intro_path = all_blocks[1].geometry;
        let intro_obstacle = all_blocks[2].geometry;
        let common_start = all_blocks[3].geometry;
        assert!(collision::has_support(START_POSITION, &colliders));
        assert!(intro_start.size.z >= 8.0);
        assert!(intro_path.size.z >= 6.0);
        let gap = intro_path.bounds().min.x - common_start.bounds().max.x;
        assert!((1.0..=1.5).contains(&gap));
        assert!(common_start.size.z >= 6.0);
        assert!(intro_obstacle.size.y <= 0.5);
    }

    #[test]
    fn broken_bridge_requires_shadow_and_connects_two_safe_banks() {
        let all_blocks = blocks();
        let path = all_blocks[7].geometry;
        let bridge = all_blocks[8];
        let far_bank = all_blocks[9].geometry;
        let empty_gap = path.bounds().min.x - far_bank.bounds().max.x;
        assert!(empty_gap > 4.67);
        assert_eq!(bridge.affinity, Affinity::Shadow);
        assert!(bridge.geometry.bounds().max.x >= path.bounds().min.x);
        assert!(bridge.geometry.bounds().min.x <= far_bank.bounds().max.x);
        let mut world = crate::reflection::ReflectionWorld::new(
            all_blocks.into_iter().map(ReflectionBlock::collider),
        );
        assert!(!collision::has_support(
            bridge.geometry.center.with_y(0.0),
            &world.active_colliders()
        ));
        world.restore(Reflection::Shadow);
        assert!(collision::has_support(
            bridge.geometry.center.with_y(0.0),
            &world.active_colliders()
        ));
    }

    #[test]
    fn cliff_becomes_a_climbable_shadow_ledge_sequence() {
        let blocks = blocks();
        let cliff = blocks[10];
        let ledges = &blocks[11..14];
        let summit = blocks[14];
        assert_eq!(cliff.affinity, Affinity::Amber);
        assert!(
            ledges
                .iter()
                .all(|ledge| ledge.affinity == Affinity::Shadow)
        );
        for pair in ledges.windows(2) {
            let rise = pair[1].geometry.bounds().max.y - pair[0].geometry.bounds().max.y;
            assert!((0.4..=0.75).contains(&rise));
            assert_ne!(pair[0].geometry.center.z, pair[1].geometry.center.z);
        }
        let summit_rise = summit.geometry.bounds().max.y
            - ledges
                .last()
                .expect("есть верхний уступ")
                .geometry
                .bounds()
                .max
                .y;
        assert!(summit_rise <= 0.75);
        assert!(cliff.geometry.size.z >= BRIDGE_FAR_BANK.geometry.size.z);
    }

    #[test]
    fn gorge_alternates_reflections_between_common_banks() {
        let blocks = blocks();
        let entrance = blocks[14].geometry;
        let amber = blocks[15];
        let shadow = blocks[16];
        let exit = blocks[17].geometry;
        assert_eq!(amber.affinity, Affinity::Amber);
        assert_eq!(shadow.affinity, Affinity::Shadow);
        assert_eq!(entrance.bounds().max.y, amber.geometry.bounds().max.y);
        assert_eq!(
            amber.geometry.bounds().max.y,
            shadow.geometry.bounds().max.y
        );
        assert_eq!(shadow.geometry.bounds().max.y, exit.bounds().max.y);
        let first_gap = amber.geometry.bounds().max.x - entrance.bounds().min.x;
        let switch_gap = shadow.geometry.bounds().max.x - amber.geometry.bounds().min.x;
        let exit_gap = exit.bounds().max.x - shadow.geometry.bounds().min.x;
        for gap in [first_gap, switch_gap, exit_gap] {
            assert!((0.5..=1.5).contains(&gap.abs()));
        }
    }

    #[test]
    fn blocked_direct_route_has_a_visible_shadow_side_path() {
        let blocks = blocks();
        let entrance = blocks[17].geometry;
        let wall = blocks[18].geometry;
        let side_route = &blocks[19..21];
        let exit = blocks[21].geometry;
        assert!(wall.size.z >= entrance.size.z);
        assert!(
            side_route
                .iter()
                .all(|block| block.affinity == Affinity::Shadow)
        );
        assert!(side_route[0].geometry.bounds().min.z <= entrance.bounds().max.z);
        assert!(side_route[1].geometry.bounds().min.x <= side_route[0].geometry.bounds().max.x);
        assert!(exit.bounds().max.x >= side_route[1].geometry.bounds().min.x);
        assert!(exit.bounds().min.z <= side_route[1].geometry.bounds().max.z);
    }

    #[test]
    fn ruined_tower_uses_the_documented_reflection_sequence() {
        let blocks = blocks();
        let finale = &blocks[22..27];
        assert_eq!(
            finale
                .iter()
                .map(|block| block.affinity)
                .collect::<Vec<_>>(),
            vec![
                Affinity::Amber,
                Affinity::Amber,
                Affinity::Common,
                Affinity::Shadow,
                Affinity::Common,
            ]
        );
        for pair in finale.windows(2) {
            let rise = pair[1].geometry.bounds().max.y - pair[0].geometry.bounds().max.y;
            assert!((0.4..=0.75).contains(&rise));
            let gap = pair[0].geometry.bounds().min.x - pair[1].geometry.bounds().max.x;
            assert!(gap <= 1.0);
        }
    }

    #[test]
    fn overlook_is_safe_and_frames_a_distant_amber_silhouette() {
        let blocks = blocks();
        let overlook = blocks[27].geometry;
        let silhouette = &blocks[28..31];
        let colliders: Vec<_> = blocks
            .iter()
            .copied()
            .filter(|block| block.affinity.is_active(Reflection::Amber))
            .map(ReflectionBlock::collider)
            .map(|collider| collider.bounds)
            .collect();
        assert!(overlook.size.x >= 7.0 && overlook.size.z >= 10.0);
        assert!(collision::has_support(EXIT_CENTER, &colliders));
        assert!(
            silhouette
                .iter()
                .all(|tower| tower.geometry.center.distance(overlook.center) > 20.0)
        );
        assert!(
            silhouette
                .iter()
                .all(|tower| tower.geometry.bounds().max.y > overlook.bounds().max.y + 5.0)
        );
        assert!(exit_contains(EXIT_CENTER));
        assert!(!exit_contains(EXIT_CENTER + Vec3::X * (EXIT_RADIUS + 0.1)));
    }
}
