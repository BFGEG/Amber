use bfge::math::Vec3;

use crate::world::{Aabb, StaticBox};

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
const DEMO_BRIDGE: StaticBox = block([-12.0, -0.35, 0.0], [2.0, 0.7, 3.0]);
const BALCONY: StaticBox = block([-15.0, -0.5, 0.0], [4.0, 1.0, 6.0]);

// Ограда ограничивает только боковые и дальнюю кромку, проход по оси свободен.
const RAILS: [StaticBox; 5] = [
    block([0.0, 0.35, -4.0], [10.0, 0.7, 0.25]),
    block([0.0, 0.35, 4.0], [10.0, 0.7, 0.25]),
    block([-15.0, 0.35, -3.0], [4.0, 0.7, 0.25]),
    block([-15.0, 0.35, 3.0], [4.0, 0.7, 0.25]),
    block([-17.0, 0.35, 0.0], [0.25, 0.7, 6.0]),
];

pub fn blocks() -> Vec<LevelBlock> {
    [
        (ENTRANCE, STONE),
        (STONE_BRIDGE, LIGHT_STONE),
        (WAITING_TERRACE, STONE),
        (DEMO_BRIDGE, LIGHT_STONE),
        (BALCONY, STONE),
    ]
    .into_iter()
    .chain(RAILS.map(|rail| (rail, LIGHT_STONE)))
    .map(|(geometry, color)| LevelBlock { geometry, color })
    .collect()
}

pub fn decoration() -> [LevelBlock; 3] {
    [
        // Полоса на стартовой опоре задаёт направление до первого моста.
        LevelBlock {
            geometry: block([-4.4, 0.025, 0.0], [0.12, 0.05, 3.0]),
            color: TRIM,
        },
        // Далёкие башни вынесены в стороны от игровой оси и уходят под облака.
        LevelBlock {
            geometry: block([-31.0, -15.0, -21.0], [4.0, 36.0, 4.0]),
            color: [0.28, 0.34, 0.45],
        },
        LevelBlock {
            geometry: block([-38.0, -15.0, 22.0], [5.0, 38.0, 5.0]),
            color: [0.28, 0.34, 0.45],
        },
    ]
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
        for x in [0.0, -5.0, -6.5, -8.0, -9.5, -11.0, -12.0, -13.0, -15.0] {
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
            if player.position.x < -15.0 {
                return;
            }
        }
        panic!("балкон недостижим");
    }

    #[test]
    fn remote_towers_cannot_be_mistaken_for_next_landing() {
        let towers = decoration();
        assert!(towers[1].geometry.bounds().min.z < -15.0);
        assert!(towers[2].geometry.bounds().max.z > 15.0);
        assert!(fell_below_scene(Vec3::new(-12.0, -4.1, 0.0)));
        assert!(!fell_below_scene(START_POSITION));
    }
}
