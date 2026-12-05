use bfge::math::Vec3;

use crate::world::{Aabb, StaticBox};

pub const START_POSITION: Vec3 = Vec3::new(-4.0, 0.0, 0.0);
pub const INITIAL_DIRECTION: Vec3 = Vec3::new(-1.0, -1.428148, 0.0);
pub const FLOOR: StaticBox = StaticBox {
    center: Vec3::new(-18.0, -0.25, 0.0),
    size: Vec3::new(40.0, 0.5, 40.0),
};
pub const FLOOR_COLOR: [f32; 3] = [0.12, 0.24, 0.29];
pub const STONE_COLOR: [f32; 3] = [0.27, 0.46, 0.49];
const GUIDE_COLOR: [f32; 3] = [0.18, 1.0, 0.85];

pub fn solids() -> Vec<StaticBox> {
    let mut blocks = vec![FLOOR];
    for x in [-38.25, 2.25] {
        blocks.push(StaticBox {
            center: Vec3::new(x, 2.0, 0.0),
            size: Vec3::new(0.5, 4.0, 41.0),
        });
    }
    for z in [-20.25, 20.25] {
        blocks.push(StaticBox {
            center: Vec3::new(-18.0, 2.0, z),
            size: Vec3::new(40.0, 4.0, 0.5),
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
    // Короткие поперечные отметки задают направление, не изображая готовый маршрут.
    for x in [-6.0, -7.0, -8.0] {
        blocks.push((
            StaticBox {
                center: Vec3::new(x, 0.016, 0.0),
                size: Vec3::new(0.12, 0.02, 1.3),
            },
            GUIDE_COLOR,
        ));
    }
    for z in [-2.5, 2.5] {
        blocks.push((
            StaticBox {
                center: Vec3::new(-18.0, 0.016, z),
                size: Vec3::new(5.0, 0.02, 0.07),
            },
            GUIDE_COLOR,
        ));
    }
    for x in [-20.5, -15.5] {
        blocks.push((
            StaticBox {
                center: Vec3::new(x, 0.016, 0.0),
                size: Vec3::new(0.07, 0.02, 5.0),
            },
            GUIDE_COLOR,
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
