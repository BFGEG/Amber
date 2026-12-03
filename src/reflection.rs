use bfge::math::Vec3;

use crate::collision;
use crate::world::{Aabb, StaticBox};

/// Два состояния мира на демонстрационной площадке «Дороги через Отражения».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reflection {
    #[default]
    Amber,
    Shadow,
}

impl Reflection {
    pub fn other(self) -> Self {
        match self {
            Self::Amber => Self::Shadow,
            Self::Shadow => Self::Amber,
        }
    }
}

/// Принадлежность опоры общему миру или одному из Отражений.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Affinity {
    Common,
    Amber,
    Shadow,
}

impl Affinity {
    pub fn is_active(self, reflection: Reflection) -> bool {
        self == Self::Common
            || matches!(
                (self, reflection),
                (Self::Amber, Reflection::Amber) | (Self::Shadow, Reflection::Shadow)
            )
    }
}

#[derive(Clone, Copy)]
pub struct ReflectionCollider {
    pub bounds: Aabb,
    pub affinity: Affinity,
}

#[derive(Clone, Copy)]
pub struct ReflectionBlock {
    pub geometry: StaticBox,
    pub color: [f32; 3],
    pub affinity: Affinity,
}

impl ReflectionBlock {
    pub fn collider(self) -> ReflectionCollider {
        ReflectionCollider {
            bounds: self.geometry.bounds(),
            affinity: self.affinity,
        }
    }
}

/// Результат попытки сменить Отражение.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchResult {
    Switched,
    Blocked,
}

/// Активное Отражение и все опоры демонстрационной сцены.
pub struct ReflectionWorld {
    active: Reflection,
    colliders: Vec<ReflectionCollider>,
}

impl ReflectionWorld {
    pub fn new(colliders: impl IntoIterator<Item = ReflectionCollider>) -> Self {
        Self {
            active: Reflection::default(),
            colliders: colliders.into_iter().collect(),
        }
    }

    pub fn active(&self) -> Reflection {
        self.active
    }

    pub fn restore(&mut self, reflection: Reflection) {
        self.active = reflection;
    }

    pub fn active_colliders(&self) -> Vec<Aabb> {
        self.colliders
            .iter()
            .filter(|collider| collider.affinity.is_active(self.active))
            .map(|collider| collider.bounds)
            .collect()
    }

    pub fn try_switch(&mut self, player_position: Vec3) -> SwitchResult {
        let target = self.active.other();
        let player = collision::player_bounds(player_position);
        let blocked = self.colliders.iter().any(|collider| {
            collider.affinity.is_active(target)
                && !collider.affinity.is_active(self.active)
                && overlaps(player, collider.bounds)
        });
        if blocked {
            SwitchResult::Blocked
        } else {
            self.active = target;
            SwitchResult::Switched
        }
    }
}

fn overlaps(left: Aabb, right: Aabb) -> bool {
    left.min.x < right.max.x
        && left.max.x > right.min.x
        && left.min.y < right.max.y
        && left.max.y > right.min.y
        && left.min.z < right.max.z
        && left.max.z > right.min.z
}

#[cfg(test)]
mod tests {
    use super::*;
    use bfge::math::Vec3;

    fn bounds(min: [f32; 3], max: [f32; 3]) -> Aabb {
        Aabb {
            min: Vec3::from_array(min),
            max: Vec3::from_array(max),
        }
    }

    #[test]
    fn reflections_swap_between_two_states() {
        assert_eq!(Reflection::Amber.other(), Reflection::Shadow);
        assert_eq!(Reflection::Shadow.other(), Reflection::Amber);
        assert_eq!(Reflection::default(), Reflection::Amber);
    }

    #[test]
    fn active_colliders_combine_common_and_current_reflection() {
        let common = bounds([-5.0, -1.0, -5.0], [5.0, 0.0, 5.0]);
        let amber = bounds([2.0, 0.0, 0.0], [3.0, 2.0, 1.0]);
        let shadow = bounds([-3.0, 0.0, 0.0], [-2.0, 2.0, 1.0]);
        let mut world = ReflectionWorld::new([
            ReflectionCollider {
                bounds: common,
                affinity: Affinity::Common,
            },
            ReflectionCollider {
                bounds: amber,
                affinity: Affinity::Amber,
            },
            ReflectionCollider {
                bounds: shadow,
                affinity: Affinity::Shadow,
            },
        ]);
        let amber_colliders = world.active_colliders();
        assert_eq!(amber_colliders.len(), 2);
        assert!(amber_colliders.iter().any(|value| value.min == common.min));
        assert!(amber_colliders.iter().any(|value| value.min == amber.min));
        assert_eq!(
            world.try_switch(Vec3::new(10.0, 0.0, 0.0)),
            SwitchResult::Switched
        );
        let shadow_colliders = world.active_colliders();
        assert_eq!(shadow_colliders.len(), 2);
        assert!(shadow_colliders.iter().any(|value| value.min == common.min));
        assert!(shadow_colliders.iter().any(|value| value.min == shadow.min));
    }

    #[test]
    fn switch_is_rejected_only_when_new_solid_overlaps_player() {
        let shadow_wall = ReflectionCollider {
            bounds: bounds([-0.25, 0.0, -0.25], [0.25, 2.0, 0.25]),
            affinity: Affinity::Shadow,
        };
        let mut world = ReflectionWorld::new([shadow_wall]);
        assert_eq!(world.try_switch(Vec3::ZERO), SwitchResult::Blocked);
        assert_eq!(world.active(), Reflection::Amber);
        assert_eq!(
            world.try_switch(Vec3::new(2.0, 0.0, 0.0)),
            SwitchResult::Switched
        );
        assert_eq!(world.active(), Reflection::Shadow);
    }

    #[test]
    fn touching_a_new_floor_is_not_an_overlap() {
        let shadow_floor = ReflectionCollider {
            bounds: bounds([-1.0, -0.5, -1.0], [1.0, 0.0, 1.0]),
            affinity: Affinity::Shadow,
        };
        let mut world = ReflectionWorld::new([shadow_floor]);
        assert_eq!(world.try_switch(Vec3::ZERO), SwitchResult::Switched);
    }
}
