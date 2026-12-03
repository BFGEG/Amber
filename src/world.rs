use bfge::math::Vec3;

use crate::reflection::{Affinity, ReflectionBlock, ReflectionCollider};
use crate::zone;

pub const START_POSITION: Vec3 = Vec3::new(-4.0, 0.0, 2.0);
pub const TIMING_START_POSITION: Vec3 = Vec3::new(-4.0, 0.0, -6.0);

const DEMO_FLOOR: StaticBox = StaticBox {
    center: Vec3::new(0.0, -0.25, 0.0),
    size: Vec3::new(24.0, 0.5, 24.0),
};

fn demo_structure() -> impl Iterator<Item = (StaticBox, [f32; 3])> {
    let block = |center, size, color| {
        (
            StaticBox {
                center: Vec3::from_array(center),
                size: Vec3::from_array(size),
            },
            color,
        )
    };
    let base = [0.29, 0.34, 0.38];
    let stone = [0.51, 0.52, 0.48];
    let trim = [0.67, 0.63, 0.53];
    [
        (DEMO_FLOOR, base),
        block([-7.5, 3.37, 0.0], [1.5, 0.54, 5.65], stone),
        block([-7.5, 3.74, 0.0], [1.75, 0.2, 6.0], trim),
        block([-7.5, 3.98, 0.0], [1.37, 0.28, 5.28], base),
    ]
    .into_iter()
    .chain([-1.0, 1.0].into_iter().flat_map(move |side| {
        let pier = 2.15 * side;
        let wall = 4.5 * side;
        [
            block([-7.5, 0.23, pier], [1.8, 0.46, 1.65], base),
            block([-7.5, 1.78, pier], [1.24, 2.64, 1.15], stone),
            block([-7.5, 2.99, pier], [1.42, 0.22, 1.38], trim),
            block([-4.2, 0.37, wall], [6.6, 0.74, 0.68], stone),
            block([-4.2, 0.81, wall], [6.75, 0.14, 0.82], trim),
            block([-1.25, 0.96, wall], [0.78, 0.32, 0.78], base),
            block([-1.25, 1.22, wall], [0.56, 0.22, 0.56], [1.0, 0.66, 0.23]),
        ]
    }))
}

fn demo_path() -> impl Iterator<Item = (StaticBox, [f32; 3])> {
    (0..8).flat_map(|row| {
        [-0.9, 0.9].map(move |z| {
            (
                StaticBox {
                    center: Vec3::new(-0.9 - row as f32 * 1.28, 0.0, z),
                    size: Vec3::new(1.24, 0.018, 1.76),
                },
                [0.52, 0.45, 0.34],
            )
        })
    })
}

fn demo_path_blocks() -> impl Iterator<Item = ReflectionBlock> {
    demo_path().map(|(geometry, color)| demo_block(geometry, color, Affinity::Common))
}

// Общая верхняя площадка и два низких уступа, доступных только своему
// Отражению. Уступы достаточно длинные, чтобы на них можно было разогнаться
// перед прыжком на площадку.
const DEMO_UPPER: StaticBox = StaticBox {
    center: Vec3::new(6.0, 0.75, 0.0),
    size: Vec3::new(3.0, 1.5, 6.0),
};

const DEMO_AMBER_LEDGE: StaticBox = StaticBox {
    center: Vec3::new(1.5, 0.25, -2.4),
    size: Vec3::new(3.0, 0.5, 2.0),
};

const DEMO_SHADOW_LEDGE: StaticBox = StaticBox {
    center: Vec3::new(1.5, 0.25, 2.4),
    size: Vec3::new(3.0, 0.5, 2.0),
};

// В сумеречном Отражении перекрывает проход под аркой; в янтарном его нет.
const DEMO_ARCH_GATE: StaticBox = StaticBox {
    center: Vec3::new(-7.5, 0.9, 0.0),
    size: Vec3::new(1.2, 1.8, 2.0),
};

fn demo_block(geometry: StaticBox, color: [f32; 3], affinity: Affinity) -> ReflectionBlock {
    ReflectionBlock {
        geometry,
        color,
        affinity,
    }
}

pub fn demo_solid_blocks() -> impl Iterator<Item = ReflectionBlock> {
    let common =
        demo_structure().map(|(geometry, color)| demo_block(geometry, color, Affinity::Common));
    let upper = std::iter::once(demo_block(DEMO_UPPER, [0.52, 0.48, 0.38], Affinity::Common));
    let amber = std::iter::once(demo_block(
        DEMO_AMBER_LEDGE,
        [0.66, 0.47, 0.23],
        Affinity::Amber,
    ));
    let shadow = std::iter::once(demo_block(
        DEMO_SHADOW_LEDGE,
        [0.27, 0.35, 0.52],
        Affinity::Shadow,
    ))
    .chain(std::iter::once(demo_block(
        DEMO_ARCH_GATE,
        [0.22, 0.27, 0.38],
        Affinity::Shadow,
    )));
    common.chain(upper).chain(amber).chain(shadow)
}

pub fn demo_blocks() -> impl Iterator<Item = ReflectionBlock> {
    demo_solid_blocks().chain(demo_path_blocks())
}

pub fn demo_colliders() -> impl Iterator<Item = ReflectionCollider> {
    demo_solid_blocks().map(ReflectionBlock::collider)
}

/// Неподвижная игровая область в мировых координатах; декор сюда не входит.
#[derive(Clone, Copy)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    pub fn contains(self, point: Vec3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }
}

pub const TUTORIAL_EVENT_ZONE: Aabb = Aabb {
    min: Vec3::new(-8.0, 0.0, 0.5),
    max: Vec3::new(-6.0, 2.0, 3.5),
};

pub const CHECKPOINT_ZONE: Aabb = Aabb {
    min: Vec3::new(-36.0, 3.75, -7.2),
    max: Vec3::new(-33.5, 5.6, -2.4),
};

pub const CHECKPOINT_POSITION: Vec3 = Vec3::new(-34.75, 3.75, -4.8);

pub const SECTION_EVENT_ZONE: Aabb = Aabb {
    min: Vec3::new(-41.0, 3.75, -6.0),
    max: Vec3::new(-38.5, 5.8, -3.6),
};

pub const EXIT_CENTER: Vec3 = Vec3::new(-58.0, 3.75, -4.8);
pub const EXIT_RADIUS: f32 = 2.0;

pub fn exit_contains(point: Vec3) -> bool {
    let offset = point - EXIT_CENTER;
    (0.0..=3.0).contains(&offset.y)
        && offset.x * offset.x + offset.z * offset.z <= EXIT_RADIUS * EXIT_RADIUS
}

pub fn event_zones() -> [zone::Zone; 1] {
    [zone::Zone::repeating(TUTORIAL_EVENT_ZONE)]
}

pub const HAZARD_AFTER_ASCENT: [Aabb; 2] = [
    Aabb {
        min: Vec3::new(-46.0, 3.75, -7.8),
        max: Vec3::new(-45.2, 3.79, -1.8),
    },
    Aabb {
        min: Vec3::new(-52.0, 3.75, -7.8),
        max: Vec3::new(-51.2, 3.79, -1.8),
    },
];

pub const HAZARD_UNDER_PLATFORMS: Aabb = Aabb {
    min: Vec3::new(-30.0, -4.0, -8.0),
    max: Vec3::new(-10.0, -1.0, 5.0),
};

pub fn hazard_zones() -> [zone::Zone; 3] {
    [
        zone::Zone::repeating(HAZARD_AFTER_ASCENT[0]),
        zone::Zone::repeating(HAZARD_AFTER_ASCENT[1]),
        zone::Zone::repeating(HAZARD_UNDER_PLATFORMS),
    ]
}

#[derive(Clone, Copy)]
pub struct StaticBox {
    pub center: Vec3,
    pub size: Vec3,
}

impl StaticBox {
    pub fn bounds(self) -> Aabb {
        Aabb {
            min: self.center - self.size * 0.5,
            max: self.center + self.size * 0.5,
        }
    }
}

// Плоскость земли рисуется на верхней грани этого объёма.
pub const GROUND: StaticBox = StaticBox {
    center: Vec3::new(55.0, -0.1, 0.0),
    size: Vec3::new(130.0, 0.2, 200.0),
};

pub const PLATFORMS: [StaticBox; 5] = [
    StaticBox {
        center: Vec3::new(-0.5, 0.25, -1.0),
        size: Vec3::new(1.4, 0.5, 1.4),
    },
    StaticBox {
        center: Vec3::new(1.5, 0.5, 2.5),
        size: Vec3::new(1.4, 1.0, 1.4),
    },
    StaticBox {
        center: Vec3::new(4.0, 0.75, -1.5),
        size: Vec3::new(1.4, 1.5, 1.4),
    },
    StaticBox {
        center: Vec3::new(6.0, 1.0, 2.5),
        size: Vec3::new(1.4, 2.0, 1.4),
    },
    StaticBox {
        center: Vec3::new(8.0, 1.25, -1.5),
        size: Vec3::new(1.4, 2.5, 1.4),
    },
];

pub const WALLS: [StaticBox; 4] = [
    StaticBox {
        center: Vec3::new(1.0, 1.0, 8.0),
        size: Vec3::new(6.0, 2.0, 0.5),
    },
    StaticBox {
        center: Vec3::new(12.0, 1.0, 4.0),
        size: Vec3::new(0.5, 2.0, 6.0),
    },
    StaticBox {
        center: Vec3::new(15.0, 1.0, 7.0),
        size: Vec3::new(6.0, 2.0, 0.5),
    },
    // Параллельная стена оставляет проход шириной 1,5 м.
    StaticBox {
        center: Vec3::new(14.0, 1.25, 4.0),
        size: Vec3::new(0.5, 2.5, 6.0),
    },
];

/// Уступы для спуска, перекладина для удара головой и две опоры с разрывом.
pub const VERTICAL_COURSE: [StaticBox; 6] = [
    StaticBox {
        center: Vec3::new(-4.0, 1.5, -14.0),
        size: Vec3::new(5.0, 3.0, 5.0),
    },
    StaticBox {
        center: Vec3::new(1.0, 1.0, -14.0),
        size: Vec3::new(5.0, 2.0, 5.0),
    },
    StaticBox {
        center: Vec3::new(6.0, 0.5, -14.0),
        size: Vec3::new(5.0, 1.0, 5.0),
    },
    StaticBox {
        center: Vec3::new(-5.0, 2.8, -24.0),
        size: Vec3::new(6.0, 0.3, 5.0),
    },
    StaticBox {
        center: Vec3::new(9.0, 0.5, -24.0),
        size: Vec3::new(4.0, 1.0, 5.0),
    },
    StaticBox {
        center: Vec3::new(15.0, 0.5, -24.0),
        size: Vec3::new(4.0, 1.0, 5.0),
    },
];

pub const LOWER_TERRACE: StaticBox = StaticBox {
    center: Vec3::new(101.5, -1.25, 2.0),
    size: Vec3::new(220.0, 2.5, 76.0),
};

pub const UPPER_TERRACE: StaticBox = StaticBox {
    center: Vec3::new(-139.0, 1.25, -4.8),
    size: Vec3::new(222.0, 5.0, 76.0),
};

/// С каждой опорой маршрут поднимается на 0,75 м. Разрывы оставлены
/// короче обычной дальности прыжка, чтобы первый подъём не требовал
/// разгона до предела.
pub const ASCENT: [StaticBox; 4] = [
    StaticBox {
        center: Vec3::new(-12.0, -0.25, 2.0),
        size: Vec3::new(4.0, 2.0, 4.6),
    },
    StaticBox {
        center: Vec3::new(-17.2, 0.50, 2.0),
        size: Vec3::new(4.4, 2.0, 4.6),
    },
    StaticBox {
        center: Vec3::new(-18.5, 1.25, -3.9),
        size: Vec3::new(4.2, 2.0, 4.0),
    },
    StaticBox {
        center: Vec3::new(-24.6, 2.00, -4.8),
        size: Vec3::new(4.4, 2.0, 4.0),
    },
];

pub const COURSE_WALLS: [StaticBox; 3] = [
    // Закрывает прямой путь и оставляет боковой выход со второй опоры.
    StaticBox {
        center: Vec3::new(-20.0, 2.9, 2.0),
        size: Vec3::new(0.4, 2.8, 4.6),
    },
    // Вместе с торцевой стеной образует угол для проверки камеры.
    StaticBox {
        center: Vec3::new(-18.55, 2.9, 4.1),
        size: Vec3::new(3.3, 2.8, 0.4),
    },
    // Скрывает боковой разрыв и следующую опору со стартовой дорожки.
    StaticBox {
        center: Vec3::new(-14.75, 1.50, -3.725),
        size: Vec3::new(1.1, 6.0, 6.95),
    },
];

pub fn diagnostic_blocks() -> impl Iterator<Item = StaticBox> {
    PLATFORMS.into_iter().chain(WALLS).chain(VERTICAL_COURSE)
}

pub fn course_colliders() -> Vec<Aabb> {
    [LOWER_TERRACE, UPPER_TERRACE]
        .into_iter()
        .chain(ASCENT)
        .chain(COURSE_WALLS)
        .map(StaticBox::bounds)
        .collect()
}

pub fn diagnostic_colliders() -> Vec<Aabb> {
    std::iter::once(GROUND)
        .chain(diagnostic_blocks())
        .map(StaticBox::bounds)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision;
    use crate::reflection::{Reflection, ReflectionWorld};

    fn gap(left: Aabb, right: Aabb) -> f32 {
        let dx = (left.min.x - right.max.x)
            .max(right.min.x - left.max.x)
            .max(0.0);
        let dz = (left.min.z - right.max.z)
            .max(right.min.z - left.max.z)
            .max(0.0);
        dx.hypot(dz)
    }

    #[test]
    fn course_ascent_gaps_are_short_enough_for_a_normal_jump() {
        let first = gap(LOWER_TERRACE.bounds(), ASCENT[0].bounds());
        assert!((1.0..=1.6).contains(&first));
        for pair in ASCENT.windows(2) {
            assert!(gap(pair[0].bounds(), pair[1].bounds()) <= 2.0);
        }
        assert!(gap(ASCENT[3].bounds(), UPPER_TERRACE.bounds()) <= 1.5);
    }

    #[test]
    fn hazard_zones_do_not_cover_start() {
        let start = collision::player_bounds(START_POSITION).center();
        for zone in hazard_zones() {
            assert!(!zone.bounds.contains(start));
        }
    }

    #[test]
    fn hazard_strips_lie_on_upper_terrace() {
        let terrace = UPPER_TERRACE.bounds();
        for hazard in HAZARD_AFTER_ASCENT {
            assert!(hazard.min.x >= terrace.min.x);
            assert!(hazard.max.x <= terrace.max.x);
            assert!(hazard.min.z >= terrace.min.z);
            assert!(hazard.max.z <= terrace.max.z);
            assert_eq!(hazard.min.y, terrace.max.y);
            assert!(hazard.contains(Vec3::new(
                hazard.center().x,
                terrace.max.y,
                hazard.center().z
            )));
        }
        assert!(HAZARD_AFTER_ASCENT[1].max.x < HAZARD_AFTER_ASCENT[0].min.x);
    }

    #[test]
    fn hazard_under_platforms_is_below_ascent() {
        let lowest_top = ASCENT
            .iter()
            .map(|block| block.bounds().max.y)
            .fold(f32::INFINITY, f32::min);
        assert!(HAZARD_UNDER_PLATFORMS.max.y < lowest_top);
    }

    #[test]
    fn reflection_steps_are_solid_only_in_their_state() {
        let mut world = ReflectionWorld::new(demo_colliders());
        let amber_feet = Vec3::new(1.4, 0.5, -2.4);
        let shadow_feet = Vec3::new(1.4, 0.5, 2.4);
        assert!(collision::has_support(
            amber_feet,
            &world.active_colliders()
        ));
        assert!(!collision::has_support(
            shadow_feet,
            &world.active_colliders()
        ));
        assert_eq!(
            world.try_switch(Vec3::ZERO),
            crate::reflection::SwitchResult::Switched
        );
        assert_eq!(world.active(), Reflection::Shadow);
        assert!(!collision::has_support(
            amber_feet,
            &world.active_colliders()
        ));
        assert!(collision::has_support(
            shadow_feet,
            &world.active_colliders()
        ));
    }

    #[test]
    fn common_upper_platform_supports_both_reflections() {
        let feet = Vec3::new(6.0, 1.5, 0.0);
        let mut world = ReflectionWorld::new(demo_colliders());
        assert!(collision::has_support(feet, &world.active_colliders()));
        assert_eq!(
            world.try_switch(feet),
            crate::reflection::SwitchResult::Switched
        );
        assert!(collision::has_support(feet, &world.active_colliders()));
    }

    #[test]
    fn decorative_demo_path_is_not_a_collider() {
        let path = demo_path().next().expect("дорожка не пуста").0.bounds();
        assert!(
            !demo_colliders()
                .any(|collider| collider.bounds.min == path.min && collider.bounds.max == path.max)
        );
        assert!(
            !demo_solid_blocks().any(|block| block.geometry.bounds().min == path.min
                && block.geometry.bounds().max == path.max)
        );
    }

    #[test]
    fn shadow_gate_blocks_switch_only_inside_the_arch() {
        let mut world = ReflectionWorld::new(demo_colliders());
        assert_eq!(
            world.try_switch(Vec3::new(-7.5, 0.0, 0.0)),
            crate::reflection::SwitchResult::Blocked
        );
        assert_eq!(world.active(), Reflection::Amber);
        assert_eq!(
            world.try_switch(Vec3::new(-5.5, 0.0, 0.0)),
            crate::reflection::SwitchResult::Switched
        );
        assert_eq!(world.active(), Reflection::Shadow);
    }

    #[test]
    fn reflection_ledges_are_reachable_and_lead_to_upper_platform() {
        use crate::simulation::{FixedClock, Player, SpeedMode};

        let dt = FixedClock::STEP as f32;
        for z in [-2.4, 2.4] {
            let mut world = ReflectionWorld::new(demo_colliders());
            if z > 0.0 {
                assert_eq!(
                    world.try_switch(Vec3::ZERO),
                    crate::reflection::SwitchResult::Switched
                );
            }
            let mut player = Player::new(Vec3::new(-0.8, 0.0, z));
            let mut jumped = false;
            for _ in 0..60 {
                let jump = !jumped && player.position.x > -0.6;
                player.fixed_update(
                    Vec3::X,
                    jump,
                    SpeedMode::Normal,
                    dt,
                    &world.active_colliders(),
                );
                jumped |= jump;
                if jumped && player.grounded {
                    break;
                }
            }
            assert!(player.grounded);
            assert_eq!(player.position.y, 0.5);

            let mut jumped = false;
            for _ in 0..180 {
                let jump = !jumped && player.position.x > 2.2;
                player.fixed_update(
                    Vec3::X,
                    jump,
                    SpeedMode::Normal,
                    dt,
                    &world.active_colliders(),
                );
                jumped |= jump;
                if jumped && player.grounded {
                    break;
                }
            }
            assert!(player.grounded);
            assert_eq!(player.position.y, DEMO_UPPER.bounds().max.y);
            assert!(player.position.x > DEMO_UPPER.bounds().min.x);
        }
    }
}
