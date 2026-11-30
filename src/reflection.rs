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

    pub fn active_colliders(&self) -> Vec<Aabb> {
        self.colliders
            .iter()
            .filter(|collider| collider.affinity.is_active(self.active))
            .map(|collider| collider.bounds)
            .collect()
    }

    pub fn try_switch(&mut self) -> SwitchResult {
        self.active = self.active.other();
        SwitchResult::Switched
    }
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
        assert_eq!(world.try_switch(), SwitchResult::Switched);
        let shadow_colliders = world.active_colliders();
        assert_eq!(shadow_colliders.len(), 2);
        assert!(shadow_colliders.iter().any(|value| value.min == common.min));
        assert!(shadow_colliders.iter().any(|value| value.min == shadow.min));
    }
}
