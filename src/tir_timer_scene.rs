use bfge::math::{self, Quat, Vec3};
use bfge::{SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform, ViewpointState};

use crate::tir_level;

const BAR_COUNT: usize = 25;
const BAR_DISTANCE: f32 = 0.35;

/// Сегментированный индикатор закреплён перед камерой только на время испытания.
pub struct TirTimerVisuals {
    root: SceneNodeId,
    bars: Vec<SceneObjectId>,
}

impl TirTimerVisuals {
    pub fn new(
        scene: &mut dyn SceneApi,
        root: SceneNodeId,
        cube: SceneObjectId,
    ) -> Result<Self, SceneError> {
        let overlay = scene.create_node(root)?;
        let mut bars = Vec::with_capacity(BAR_COUNT);
        for index in 0..BAR_COUNT {
            let node = scene.create_node(overlay)?;
            scene.set_node_transform(
                node,
                Transform {
                    translation: Vec3::new((index as f32 - 12.0) * 0.014, 0.105, 0.0),
                    scale: Vec3::new(0.011, 0.011, 0.006),
                    ..Transform::default()
                },
            )?;
            let object = scene.clone_object(cube, node)?;
            scene.set_object_visible(object, false)?;
            bars.push(object);
        }
        Ok(Self {
            root: overlay,
            bars,
        })
    }

    pub fn hide(&self, scene: &mut dyn SceneApi) -> Result<(), SceneError> {
        for bar in &self.bars {
            scene.set_object_visible(*bar, false)?;
        }
        Ok(())
    }

    pub fn synchronize(
        &self,
        scene: &mut dyn SceneApi,
        view: &ViewpointState,
        remaining: Option<f32>,
    ) -> Result<(), SceneError> {
        let Some(remaining) = remaining else {
            return self.hide(scene);
        };
        let inverse_view = math::view(view.position, view.direction, view.roll).inverse();
        scene.set_node_transform(
            self.root,
            Transform {
                translation: view.position + view.direction.normalize() * BAR_DISTANCE,
                rotation: Quat::from_mat4(&inverse_view),
                ..Transform::default()
            },
        )?;
        let filled = filled_bars(remaining, tir_level::TIMER_SECONDS);
        let active_color = if filled <= 6 {
            [1.0, 0.25, 0.2]
        } else if filled <= 12 {
            [1.0, 0.82, 0.23]
        } else {
            [0.33, 0.96, 0.73]
        };
        for (index, bar) in self.bars.iter().enumerate() {
            scene.set_object_visible(*bar, true)?;
            scene.set_object_color(
                *bar,
                if index < filled {
                    active_color
                } else {
                    [0.12, 0.16, 0.22]
                },
            )?;
        }
        Ok(())
    }
}

fn filled_bars(remaining: f32, duration: f32) -> usize {
    ((remaining / duration).clamp(0.0, 1.0) * BAR_COUNT as f32).ceil() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_time_maps_to_visible_segments() {
        assert_eq!(filled_bars(25.0, 25.0), 25);
        assert_eq!(filled_bars(12.5, 25.0), 13);
        assert_eq!(filled_bars(0.1, 25.0), 1);
        assert_eq!(filled_bars(0.0, 25.0), 0);
    }
}
