use std::ops::RangeInclusive;

use bfge::math::Vec3;

use crate::rebma_path_data::{
    POINTS, SECOND_APPROACH, SECOND_VEIL_END, SECOND_VEIL_START, half_width,
};
use crate::world::{Aabb, StaticBox};
use crate::zone::Zone;

pub const START_POSITION: Vec3 = Vec3::new(-4.0, 0.0, 0.0);
pub const INITIAL_DIRECTION: Vec3 = Vec3::new(-1.0, -1.428148, 0.0);
pub const FLOOR: StaticBox = StaticBox {
    center: Vec3::new(-23.5, -0.25, 0.0),
    size: Vec3::new(51.0, 0.5, 40.0),
};
// На обычном ходу запас усилия заканчивается до выхода из демонстрационной зоны.
pub const RESISTANCE_X: RangeInclusive<f32> = -42.4..=-32.8;
pub const VEIL_HALF_WIDTH: f32 = crate::rebma_path_data::half_width(40);
pub const VEIL_HEIGHT: f32 = 2.4;
pub const SECOND_VEIL_COLOR: [f32; 3] = [0.85, 0.45, 0.16];
pub const CHECKPOINT_POSITION: Vec3 = Vec3::new(-45.0, 0.0, 0.0);
pub const CHECKPOINT_ZONE: Zone = Zone::one_shot(Aabb {
    min: Vec3::new(-45.7, 0.0, -1.2),
    max: Vec3::new(-44.3, 2.0, 1.2),
});
pub const FLOOR_COLOR: [f32; 3] = [0.12, 0.24, 0.29];
pub const STONE_COLOR: [f32; 3] = [0.27, 0.46, 0.49];
const GUIDE_COLOR: [f32; 3] = [0.18, 1.0, 0.85];

pub struct VeilGate {
    pub position: Vec3,
    pub half_width: f32,
}

pub fn veil_gates() -> [VeilGate; 4] {
    [
        VeilGate {
            position: Vec3::new(*RESISTANCE_X.start(), 0.0, 0.0),
            half_width: VEIL_HALF_WIDTH,
        },
        VeilGate {
            position: Vec3::new(*RESISTANCE_X.end(), 0.0, 0.0),
            half_width: VEIL_HALF_WIDTH,
        },
        VeilGate {
            position: path_position(SECOND_VEIL_START),
            half_width: half_width(SECOND_VEIL_START),
        },
        VeilGate {
            position: path_position(SECOND_VEIL_END),
            half_width: half_width(SECOND_VEIL_END),
        },
    ]
}

pub fn path_position(node: usize) -> Vec3 {
    let [x, z] = POINTS[node];
    Vec3::new(x, 0.0, z)
}

pub fn solids() -> Vec<StaticBox> {
    let mut blocks = vec![FLOOR];
    for x in [FLOOR.bounds().min.x - 0.25, FLOOR.bounds().max.x + 0.25] {
        blocks.push(StaticBox {
            center: Vec3::new(x, 2.0, 0.0),
            size: Vec3::new(0.5, 4.0, 41.0),
        });
    }
    for z in [-20.25, 20.25] {
        blocks.push(StaticBox {
            center: Vec3::new(FLOOR.center.x, 2.0, z),
            size: Vec3::new(FLOOR.size.x, 4.0, 0.5),
        });
    }
    // Колонны оставляют центральную часть свободной для будущих витков.
    for x in [-8.0, -20.0, -32.0] {
        for z in [-15.0, 15.0] {
            blocks.push(StaticBox {
                center: Vec3::new(x, 2.5, z),
                size: Vec3::new(1.0, 5.0, 1.0),
            });
        }
    }
    for z in [-3.0, 3.0] {
        blocks.push(StaticBox {
            center: Vec3::new(-0.5, 2.0, z),
            size: Vec3::new(0.6, 4.0, 0.6),
        });
    }
    blocks.push(StaticBox {
        center: Vec3::new(-0.5, 4.0, 0.0),
        size: Vec3::new(0.6, 0.4, 6.6),
    });
    blocks
}

pub fn colliders() -> Vec<Aabb> {
    solids().into_iter().map(|block| block.bounds()).collect()
}

pub fn decoration() -> Vec<(StaticBox, [f32; 3])> {
    let mut blocks = vec![(
        StaticBox {
            center: Vec3::new(-4.0, 0.006, 0.0),
            size: Vec3::new(3.0, 0.012, 4.0),
        },
        [0.2, 0.4, 0.43],
    )];
    // Отметки перед сужением и рёбра на полосе показывают замедляющий участок.
    for z in [6.65, 9.35] {
        blocks.push((
            StaticBox {
                center: Vec3::new(-20.0, 0.3, z),
                size: Vec3::new(0.18, 0.6, 0.18),
            },
            [1.1, 0.7, 0.2],
        ));
    }
    let rib_count = ((RESISTANCE_X.end() - RESISTANCE_X.start()) / 0.6).round() as usize;
    for index in 0..=rib_count {
        let x = RESISTANCE_X.end()
            + (RESISTANCE_X.start() - RESISTANCE_X.end()) * index as f32 / rib_count as f32;
        blocks.push((
            StaticBox {
                center: Vec3::new(x, 0.045, 0.0),
                size: Vec3::new(0.07, 0.02, VEIL_HALF_WIDTH * 2.0),
            },
            SECOND_VEIL_COLOR,
        ));
    }
    for gate in veil_gates() {
        for z in [-gate.half_width - 0.15, gate.half_width + 0.15] {
            blocks.push((
                StaticBox {
                    center: gate.position + Vec3::new(0.0, VEIL_HEIGHT * 0.5, z),
                    size: Vec3::new(0.12, VEIL_HEIGHT, 0.12),
                },
                [1.25, 0.6, 0.12],
            ));
        }
        blocks.push((
            StaticBox {
                center: gate.position + Vec3::Y * VEIL_HEIGHT,
                size: Vec3::new(0.12, 0.08, gate.half_width * 2.0 + 0.42),
            },
            [1.25, 0.6, 0.12],
        ));
    }
    for z in [-1.25, 1.25] {
        blocks.push((
            StaticBox {
                center: path_position(SECOND_APPROACH) + Vec3::new(0.0, 0.25, z),
                size: Vec3::new(0.14, 0.5, 0.14),
            },
            [0.2, 0.7, 1.0],
        ));
    }
    for x in [-8.0, -20.0, -32.0] {
        for z in [-15.0, 15.0] {
            blocks.push((
                StaticBox {
                    center: Vec3::new(x, 4.7, z),
                    size: Vec3::new(1.08, 0.12, 1.08),
                },
                GUIDE_COLOR,
            ));
        }
    }
    blocks
}
