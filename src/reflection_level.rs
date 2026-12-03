use bfge::math::Vec3;

use crate::{
    reflection::{Affinity, ReflectionBlock},
    world::StaticBox,
};

pub const START_POSITION: Vec3 = Vec3::new(1.5, 0.0, 0.0);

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

pub fn blocks() -> [ReflectionBlock; 4] {
    [COMMON_START, AMBER_MARKER, SHADOW_LANDING, COMMON_EXIT]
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
        let mut player = simulation::Player::new(START_POSITION);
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
}
