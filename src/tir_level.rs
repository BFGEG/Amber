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

const STONE: [f32; 3] = [0.34, 0.39, 0.54];
const LIGHT_STONE: [f32; 3] = [0.56, 0.62, 0.77];
const TRIM: [f32; 3] = [0.93, 0.75, 0.45];
const SHADOW_STONE: [f32; 3] = [0.20, 0.24, 0.38];
const MOON_STONE: [f32; 3] = [0.72, 0.79, 0.91];
const WINDOW_LIGHT: [f32; 3] = [0.72, 0.90, 1.0];
const CITY_GROUND_Y: f32 = -14.0;
const CITY_STREET_Z: f32 = 24.0;
const CITY_FOUNDATION_LENGTH: f32 = 40.0;
const CITY_DISTRICT_X: [f32; 4] = [-25.0, -65.0, -105.0, -145.0];

// Торцы опор касаются точно. Наложенных горизонтальных граней нет.
const ENTRANCE: StaticBox = block([0.0, -0.5, 0.0], [10.0, 1.0, 8.0]);
const STONE_BRIDGE: StaticBox = block([-6.5, -0.35, 0.0], [3.0, 0.7, 3.0]);
const WAITING_TERRACE: StaticBox = block([-9.5, -0.5, 0.0], [3.0, 1.0, 6.0]);
pub const PHASE_BRIDGES: [StaticBox; 7] = [
    block([-14.25, -0.35, -0.75], [6.5, 0.7, 1.5]),
    block([-23.75, -0.35, -0.75], [6.5, 0.7, 1.5]),
    block([-33.25, -0.35, 0.0], [6.5, 0.7, 3.0]),
    block([-97.5, 2.15, -1.6], [7.0, 0.7, 3.0]),
    block([-107.25, 2.15, 0.2], [6.5, 0.7, 3.0]),
    block([-14.25, -0.35, 0.75], [6.5, 0.7, 1.5]),
    block([-23.75, -0.35, 0.75], [6.5, 0.7, 1.5]),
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
const LIFT_ARCH_BAR: StaticBox = block([-86.5, 6.3, 0.0], [0.55, 0.25, 4.7]);
const UPPER_BALCONY: StaticBox = block([-90.5, 2.0, 0.0], [5.0, 1.0, 6.0]);
const TOWER_ISLAND: StaticBox = block([-102.5, 2.0, -1.8], [3.0, 1.0, 5.0]);
const SECOND_TOWER: StaticBox = block([-113.5, 2.0, 1.2], [6.0, 1.0, 6.0]);
pub const DAWN_GALLERY: [StaticBox; 5] = [
    block([-119.75, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-128.55, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-135.05, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-143.85, 2.15, 1.2], [6.5, 0.7, 4.0]),
    block([-150.35, 2.15, 1.2], [6.5, 0.7, 4.0]),
];
pub const DAWN_DISAPPEAR_AT: [f32; 5] = [7.0, 11.0, 15.0, 19.0, 23.0];
pub const DAWN_WARNING_SECONDS: f32 = 1.0;
const EXIT_TERRACE: StaticBox = block([-156.6, 2.0, 1.2], [6.0, 1.0, 8.0]);
pub const EXIT_CENTER: Vec3 = Vec3::new(-157.9, 2.5, 1.2);
pub const EXIT_RADIUS: f32 = 0.9;
pub const EXIT_ZONE: Aabb = Aabb {
    min: Vec3::new(-158.9, 2.5, 0.2),
    max: Vec3::new(-156.9, 4.5, 2.2),
};
pub const TIMER_SECONDS: f32 = 25.0;
pub const TIMER_TRIGGER: Aabb = Aabb {
    min: Vec3::new(-116.0, 2.5, -0.5),
    max: Vec3::new(-114.5, 4.5, 3.0),
};
pub const TIMER_FINISH: Aabb = Aabb {
    min: Vec3::new(-156.1, 2.5, -0.5),
    max: Vec3::new(-154.6, 4.5, 3.0),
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
    block([-156.6, 2.85, -2.8], [6.0, 0.7, 0.25]),
    block([-156.6, 2.85, 5.2], [6.0, 0.7, 0.25]),
    block([-159.6, 2.85, 1.2], [0.25, 0.7, 8.0]),
];
const CITY_TOWERS: [(f32, f32, f32); 4] = [
    (-31.0, -24.0, 17.0),
    (-38.0, 24.0, 18.0),
    (-91.5, -20.0, 18.0),
    (-113.5, 20.0, 20.0),
];

pub const CHECKPOINT_POSITIONS: [Vec3; 4] = [
    Vec3::new(-38.5, 0.0, 0.0),
    Vec3::new(-83.0, 0.0, 0.0),
    Vec3::new(-91.0, 2.5, 0.0),
    Vec3::new(-113.0, 2.5, 1.2),
];
const CHECKPOINT_ZONES: [Aabb; 4] = [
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
        (block([-154.6, 2.53, 1.2], [0.18, 0.06, 4.0]), LIFT_COLOR),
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
        block([-156.6, -5.0, 1.2], [2.5, 12.0, 2.5]),
    ];
    surface_marks
        .into_iter()
        .map(|(geometry, color)| LevelBlock { geometry, color })
        .chain(foundations.map(|geometry| LevelBlock {
            geometry,
            color: [0.34, 0.40, 0.51],
        }))
        .chain(architecture())
        .collect()
}

fn detail(out: &mut Vec<LevelBlock>, center: [f32; 3], size: [f32; 3], color: [f32; 3]) {
    out.push(LevelBlock {
        geometry: block(center, size),
        color,
    });
}

// Ворота стоят у постоянных площадок. Проём шире маршрута; детали не имеют
// коллайдеров и не изображают дополнительную опору над пропастью.
fn arch(out: &mut Vec<LevelBlock>, x: f32, y: f32, z: f32, width: f32, color: [f32; 3]) {
    let half = width * 0.5;
    for side in [-1.0, 1.0] {
        detail(out, [x, y + 1.7, z + side * half], [0.7, 3.4, 0.7], color);
        detail(
            out,
            [x, y + 3.55, z + side * half],
            [1.0, 0.35, 1.0],
            MOON_STONE,
        );
    }
    detail(out, [x, y + 3.4, z], [0.8, 0.5, width + 0.8], color);
    detail(out, [x, y + 3.75, z], [0.95, 0.13, width + 1.0], MOON_STONE);
}

fn beacon(out: &mut Vec<LevelBlock>, x: f32, y: f32, z: f32, light: [f32; 3]) {
    detail(out, [x, y + 0.35, z], [0.46, 0.7, 0.46], SHADOW_STONE);
    detail(out, [x, y + 0.86, z], [0.62, 0.22, 0.62], MOON_STONE);
    detail(out, [x, y + 1.1, z], [0.28, 0.32, 0.28], light);
}

fn paving(out: &mut Vec<LevelBlock>, platform: StaticBox) {
    let top = platform.center.y + platform.size.y * 0.5 + 0.025;
    for offset in [-0.25, 0.25] {
        detail(
            out,
            [
                platform.center.x + platform.size.x * offset,
                top,
                platform.center.z,
            ],
            [0.06, 0.05, platform.size.z * 0.82],
            SHADOW_STONE,
        );
    }
}

fn tower(out: &mut Vec<LevelBlock>, x: f32, ground_y: f32, z: f32, height: f32) {
    // Удалённые башни задают силуэт лунного отражения Амбера.
    detail(
        out,
        [x, ground_y + height * 0.5, z],
        [3.2, height, 3.2],
        SHADOW_STONE,
    );
    for tier in [0.45, 0.85] {
        detail(
            out,
            [x, ground_y + height * tier, z],
            [3.8, 0.22, 3.8],
            LIGHT_STONE,
        );
    }
    detail(
        out,
        [x, ground_y + height + 0.2, z],
        [4.1, 0.4, 4.1],
        LIGHT_STONE,
    );
    for dx in [-1.5, 1.5] {
        for dz in [-1.5, 1.5] {
            detail(
                out,
                [x + dx, ground_y + height + 0.65, z + dz],
                [0.7, 0.7, 0.7],
                SHADOW_STONE,
            );
        }
    }
    for (rise, width) in [(0.8, 2.4), (1.25, 1.7), (1.65, 1.0), (2.05, 0.4)] {
        detail(
            out,
            [x, ground_y + height + rise, z],
            [width, 0.45, width],
            LIGHT_STONE,
        );
    }
    detail(
        out,
        [x + 1.63, ground_y + height * 0.7, z],
        [0.07, 0.95, 0.34],
        WINDOW_LIGHT,
    );
    detail(
        out,
        [x - 1.63, ground_y + height * 0.55, z],
        [0.07, 0.95, 0.34],
        WINDOW_LIGHT,
    );
}

fn townhouse(out: &mut Vec<LevelBlock>, x: f32, ground_y: f32, z: f32, width: f32, height: f32) {
    let depth = width * 0.85;
    detail(
        out,
        [x, ground_y + height * 0.5, z],
        [width, height, depth],
        STONE,
    );
    detail(
        out,
        [x, ground_y + height + 0.1, z],
        [width + 0.45, 0.2, depth + 0.45],
        MOON_STONE,
    );
    for (rise, scale) in [(0.38, 0.78), (0.72, 0.52), (1.0, 0.25)] {
        detail(
            out,
            [x, ground_y + height + rise, z],
            [width * scale, 0.32, depth * scale],
            SHADOW_STONE,
        );
    }
    let front = z - z.signum() * (depth * 0.5 + 0.045);
    for floor in [1.0, 2.0] {
        for side in [-0.25, 0.25] {
            detail(
                out,
                [x + width * side, ground_y + height * floor / 3.0, front],
                [0.32, 0.48, 0.09],
                WINDOW_LIGHT,
            );
        }
    }
    detail(
        out,
        [x, ground_y + 0.58, front],
        [0.72, 1.15, 0.1],
        SHADOW_STONE,
    );
}

fn street_lamp(out: &mut Vec<LevelBlock>, x: f32, ground_y: f32, z: f32) {
    detail(out, [x, ground_y + 1.25, z], [0.16, 2.5, 0.16], LIGHT_STONE);
    detail(
        out,
        [x, ground_y + 2.55, z],
        [0.52, 0.52, 0.52],
        WINDOW_LIGHT,
    );
}

fn city_district(out: &mut Vec<LevelBlock>, x: f32, z: f32, has_palace: bool) {
    if !has_palace {
        // Два ряда вдоль улицы: ближний виден из маршрута, дальний даёт глубину.
        for (dx, setback, width, height) in [
            (-15.0, -4.0, 3.6, 4.2),
            (-5.0, 4.0, 4.2, 5.0),
            (5.0, -4.0, 3.8, 3.7),
            (15.0, 4.0, 4.0, 4.8),
        ] {
            townhouse(
                out,
                x + dx,
                CITY_GROUND_Y,
                z + z.signum() * setback,
                width,
                height,
            );
        }
    }
    for lamp_x in [x - 17.0, x + 17.0] {
        street_lamp(out, lamp_x, CITY_GROUND_Y, z);
    }
}

fn palace(out: &mut Vec<LevelBlock>) {
    let x = -58.0;
    let z = -28.0;
    let ground_y = CITY_GROUND_Y;
    detail(out, [x, ground_y + 3.5, z], [17.0, 7.0, 7.0], LIGHT_STONE);
    detail(out, [x, ground_y + 7.1, z], [18.0, 0.25, 8.0], MOON_STONE);
    for (rise, width) in [(7.6, 14.0), (8.25, 10.0), (8.9, 5.0)] {
        detail(
            out,
            [x, ground_y + rise, z],
            [width, 0.65, 6.0],
            SHADOW_STONE,
        );
    }
    for dx in [-12.0, 12.0] {
        tower(out, x + dx, ground_y, z, 12.0);
    }
    for dx in [-6.0, -3.0, 0.0, 3.0, 6.0] {
        detail(
            out,
            [x + dx, ground_y + 4.1, z + 3.55],
            [0.62, 1.35, 0.1],
            WINDOW_LIGHT,
        );
    }
}

fn city_background(out: &mut Vec<LevelBlock>) {
    // Улицы идут рядом с осью маршрута: город и мосты попадают в одну
    // дальность камеры. Небольшие секции не обрезаются как одна огромная плита.
    for (index, x) in CITY_DISTRICT_X.into_iter().enumerate() {
        for z in [-CITY_STREET_Z, CITY_STREET_Z] {
            detail(
                out,
                [x, CITY_GROUND_Y - 20.0, z],
                [CITY_FOUNDATION_LENGTH, 40.0, 18.0],
                [0.12, 0.15, 0.27],
            );
            detail(
                out,
                [x, CITY_GROUND_Y + 0.04, z],
                [CITY_FOUNDATION_LENGTH, 0.08, 2.4],
                STONE,
            );
            city_district(out, x, z, index == 1 && z < 0.0);
        }
    }
    palace(out);
}

fn architecture() -> Vec<LevelBlock> {
    let mut out = Vec::new();
    for platform in [
        ENTRANCE,
        STONE_BRIDGE,
        WAITING_TERRACE,
        ISLANDS[0],
        ISLANDS[1],
        BALCONY,
        TOUCH_LANDING,
        TOUCH_FINISH,
        MOVING_LANDING,
        UPPER_BALCONY,
        TOWER_ISLAND,
        SECOND_TOWER,
        EXIT_TERRACE,
    ] {
        paving(&mut out, platform);
    }

    // Площадь входа: лунные ворота, обрамление и широкий обзор первого моста.
    arch(&mut out, 2.65, 0.0, 0.0, 6.7, LIGHT_STONE);
    for z in [-3.35, 3.35] {
        beacon(&mut out, -3.1, 0.0, z, WINDOW_LIGHT);
    }
    detail(&mut out, [0.1, 0.035, -2.2], [6.8, 0.07, 0.1], TRIM);
    detail(&mut out, [0.1, 0.035, 2.2], [6.8, 0.07, 0.1], TRIM);

    // Мерцающий мост: постоянные островки узнаются по парным огням.
    for (x, half_z) in [(-9.5, 2.3), (-19.0, 1.65), (-28.5, 1.65)] {
        for side in [-1.0, 1.0] {
            beacon(&mut out, x, 0.0, side * half_z, PHASE_COLOR);
        }
    }
    arch(&mut out, -38.5, 0.0, 0.0, 5.2, LIGHT_STONE);

    // Следы Корвина: фиолетовые огни на устойчивых берегах, без подсказок
    // на исчезающих плитах, которые могли бы остаться висеть в воздухе.
    for x in [-49.0, -72.5] {
        for z in [-2.5, 2.5] {
            beacon(&mut out, x, 0.0, z, TOUCH_COLOR);
        }
    }

    // Движущаяся плита: рельс ниже траектории и обозначенные причалы.
    detail(&mut out, [-77.75, -1.4, 0.0], [6.5, 0.18, 0.35], TRIM);
    for x in [-73.1, -83.0] {
        for z in [-2.45, 2.45] {
            beacon(&mut out, x, 0.0, z, MOVING_COLOR);
        }
    }

    // Воздушный лифт между нижним и верхним балконами.
    for z in [-2.15, 2.15] {
        detail(&mut out, [-86.5, 2.75, z], [0.42, 7.1, 0.42], MOON_STONE);
        beacon(&mut out, -90.5, 2.5, z * 1.18, LIFT_COLOR);
    }
    out.push(LevelBlock {
        geometry: LIFT_ARCH_BAR,
        color: LIGHT_STONE,
    });

    // Открытый островок ожидания между двумя башнями на городских кварталах.
    for z in [-3.9, 0.3] {
        beacon(&mut out, -102.5, 2.5, z, PHASE_COLOR);
    }
    arch(&mut out, -113.7, 2.5, 1.2, 5.0, LIGHT_STONE);

    // Рассветная галерея: дуги видны до старта таймера, но не закрывают
    // исчезающие сегменты. Над ними остаётся только открытое небо.
    for (x, sides) in [(-115.9, [-1.25, 3.65]), (-156.6, [-2.2, 4.6])] {
        for z in sides {
            beacon(&mut out, x, 2.5, z, DAWN_COLOR);
        }
    }
    arch(&mut out, -158.3, 2.5, 1.2, 5.8, DAWN_COLOR);
    detail(
        &mut out,
        [-159.95, 5.0, 1.2],
        [0.35, 5.0, 5.0],
        SHADOW_STONE,
    );
    detail(&mut out, [-159.7, 5.65, 1.2], [0.15, 0.2, 4.3], TRIM);

    out
}

/// Декорации города не участвуют в столкновениях и могут отсекаться камерой.
pub fn city_decoration() -> Vec<LevelBlock> {
    let mut out = Vec::new();
    // Башни стоят на городских основаниях, а не висят над промежутком.
    for (x, z, height) in CITY_TOWERS {
        tower(&mut out, x, CITY_GROUND_Y, z, height);
    }
    city_background(&mut out);
    out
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
        collision::{PLAYER_HEIGHT, has_support},
        simulation::{FixedClock, Player, SpeedMode},
    };

    #[test]
    fn lift_arch_clears_the_player_at_jump_apex() {
        let lift_top = LIFT_END_Y + LIFT_START.size.y * 0.5;
        let highest_head = lift_top + PLAYER_HEIGHT + 4.0 / 3.0;
        assert!(LIFT_ARCH_BAR.bounds().min.y > highest_head + 0.3);
    }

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
    fn city_towers_cannot_be_mistaken_for_next_landing() {
        assert!(CITY_TOWERS.iter().all(|(_, z, _)| z.abs() >= 15.0));
        assert!(fell_below_scene(Vec3::new(-12.0, -4.1, 0.0)));
        assert!(!fell_below_scene(START_POSITION));
    }

    #[test]
    fn city_towers_stand_on_foundations() {
        let mut blocks = Vec::new();
        city_background(&mut blocks);
        let foundations: Vec<_> = blocks
            .iter()
            .filter(|block| block.geometry.size.y == 40.0)
            .map(|block| block.geometry.bounds())
            .collect();
        for (x, z, _) in CITY_TOWERS {
            assert!(
                foundations.iter().any(|bounds| {
                    bounds.min.x <= x - 1.6
                        && x + 1.6 <= bounds.max.x
                        && bounds.min.z <= z - 1.6
                        && z + 1.6 <= bounds.max.z
                        && bounds.max.y == CITY_GROUND_Y
                }),
                "башня в ({x}, {z}) не стоит на городском основании"
            );
        }
    }

    #[test]
    fn city_background_lies_below_the_elevated_route() {
        let mut blocks = Vec::new();
        city_background(&mut blocks);
        assert!(!blocks.is_empty());
        let mut foundations = 0;
        for block in &blocks {
            let bounds = block.geometry.bounds();
            // Декорация не должна доходить до дальней плоскости камеры одним
            // огромным кубом: BFGE обрезает такой куб посреди башни.
            assert!(block.geometry.size.max_element() <= 40.0);
            if block.geometry.size.y == 40.0 {
                foundations += 1;
                assert_eq!(bounds.max.y, CITY_GROUND_Y);
            }
            assert!(bounds.max.y < -4.0 || bounds.max.z <= -15.0 || bounds.min.z >= 15.0);
        }
        assert_eq!(foundations, 8);
    }

    #[test]
    fn palace_fits_inside_camera_range_from_the_entrance() {
        let mut blocks = Vec::new();
        palace(&mut blocks);
        let camera = Vec3::new(10.0, 1.0, 0.0);
        for block in blocks {
            let bounds = block.geometry.bounds();
            let dx = (bounds.min.x - camera.x)
                .abs()
                .max((bounds.max.x - camera.x).abs());
            let dy = (bounds.min.y - camera.y)
                .abs()
                .max((bounds.max.y - camera.y).abs());
            let dz = (bounds.min.z - camera.z)
                .abs()
                .max((bounds.max.z - camera.z).abs());
            assert!(dx * dx + dy * dy + dz * dz < 100.0_f32.powi(2));
        }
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
