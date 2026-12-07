use bfge::math::{self, Quat, Vec3};
use bfge::{
    SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform, ViewpointState, WindowSize,
};

use crate::rebma_effort::EnergyReading;

pub const PANEL_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui/rebma-energy.obj");
const BAR_COUNT: usize = 10;
const DISTANCE: f32 = 0.28;

pub struct EnergyHud {
    root: SceneNodeId,
    panel: SceneObjectId,
    status: SceneObjectId,
    bars: Vec<SceneObjectId>,
}

impl EnergyHud {
    pub fn new(
        scene: &mut dyn SceneApi,
        panel: SceneObjectId,
        cube: SceneObjectId,
    ) -> Result<Self, SceneError> {
        let root = scene.create_node(scene.root_node())?;
        let panel_node = scene.create_node(root)?;
        scene.set_node_transform(
            panel_node,
            Transform::from_translation(Vec3::new(0.0, -0.105, 0.0)),
        )?;
        scene.reparent_object(panel, panel_node)?;
        let mut bars = Vec::new();
        for index in 0..BAR_COUNT {
            let node = scene.create_node(root)?;
            scene.set_node_transform(
                node,
                Transform {
                    translation: Vec3::new((index as f32 - 4.5) * 0.013, -0.1157, 0.0015),
                    scale: Vec3::new(0.011, 0.005, 0.001),
                    ..Transform::default()
                },
            )?;
            bars.push(scene.clone_object(cube, node)?);
        }
        let status_node = scene.create_node(root)?;
        scene.set_node_transform(
            status_node,
            Transform {
                translation: Vec3::new(0.078, -0.092, 0.0015),
                scale: Vec3::splat(0.003),
                ..Transform::default()
            },
        )?;
        let status = scene.clone_object(cube, status_node)?;
        let hud = Self {
            root,
            panel,
            status,
            bars,
        };
        hud.hide(scene)?;
        Ok(hud)
    }

    pub fn hide(&self, scene: &mut dyn SceneApi) -> Result<(), SceneError> {
        scene.set_object_visible(self.panel, false)?;
        scene.set_object_visible(self.status, false)?;
        for bar in &self.bars {
            scene.set_object_visible(*bar, false)?;
        }
        Ok(())
    }

    pub fn synchronize(
        &self,
        scene: &mut dyn SceneApi,
        view: &ViewpointState,
        size: WindowSize,
        reading: Option<EnergyReading>,
    ) -> Result<(), SceneError> {
        let Some(reading) = reading else {
            return self.hide(scene);
        };
        let Some(transform) = hud_transform(view, size) else {
            return self.hide(scene);
        };
        scene.set_node_transform(self.root, transform)?;
        scene.set_object_visible(self.panel, true)?;
        let filled = filled_bars(reading.fraction);
        let color = if reading.fraction <= 0.2 {
            [1.1, 0.2, 0.1]
        } else if reading.active {
            [1.1, 0.72, 0.18]
        } else {
            [0.2, 0.9, 0.65]
        };
        scene.set_object_visible(self.status, true)?;
        scene.set_object_color(self.status, color)?;
        for (index, bar) in self.bars.iter().enumerate() {
            scene.set_object_visible(*bar, true)?;
            scene.set_object_color(
                *bar,
                if index < filled {
                    color
                } else {
                    [0.08, 0.12, 0.15]
                },
            )?;
        }
        Ok(())
    }
}

fn hud_transform(view: &ViewpointState, size: WindowSize) -> Option<Transform> {
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let half_height = DISTANCE * (view.fov_y * 0.5).tan();
    let half_width = half_height * size.width as f32 / size.height as f32;
    // Высота панели — 10% окна; в узком окне ограничиваем также ширину.
    let scale = (half_height * 0.2 / 0.045).min(half_width * 1.6 / 0.18);
    let margin = half_height * 0.08;
    let local = Vec3::new(
        -half_width + 0.09 * scale + margin,
        -half_height + 0.1275 * scale + margin,
        -DISTANCE,
    );
    let inverse = math::view(view.position, view.direction, view.roll).inverse();
    Some(Transform {
        translation: inverse.transform_point3(local),
        rotation: Quat::from_mat4(&inverse),
        scale: Vec3::splat(scale),
    })
}

fn filled_bars(fraction: f32) -> usize {
    (fraction.clamp(0.0, 1.0) * BAR_COUNT as f32).ceil() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn energy_panel_stays_in_the_lower_left_after_resize_and_camera_rotation() {
        for size in [WindowSize::new(1280, 720), WindowSize::new(720, 1280)] {
            for direction in [-Vec3::Z, Vec3::new(-1.0, -1.4, 0.0).normalize()] {
                let view = ViewpointState {
                    position: Vec3::new(30.0, 10.0, -20.0),
                    direction,
                    roll: 0.0,
                    fov_y: 55.0_f32.to_radians(),
                };
                let transform = hud_transform(&view, size).unwrap();
                let camera = math::view(view.position, view.direction, view.roll);
                let lower_left = camera.transform_point3(
                    transform.translation
                        + transform.rotation * (Vec3::new(-0.09, -0.1275, 0.0) * transform.scale),
                );
                let upper_right = camera.transform_point3(
                    transform.translation
                        + transform.rotation * (Vec3::new(0.09, -0.0825, 0.0) * transform.scale),
                );
                let half_height = DISTANCE * (view.fov_y * 0.5).tan();
                let half_width = half_height * size.width as f32 / size.height as f32;
                assert!(lower_left.x > -half_width && lower_left.y > -half_height);
                assert!(upper_right.x < half_width && upper_right.y < 0.0);
                assert!((lower_left.x + half_width - half_height * 0.08).abs() < 0.0001);
            }
        }
        assert!(hud_transform(&ViewpointState::default(), WindowSize::new(0, 0)).is_none());
    }

    #[test]
    fn energy_fill_counts_remaining_resource_from_left_to_right() {
        assert_eq!(filled_bars(1.0), 10);
        assert_eq!(filled_bars(0.5), 5);
        assert_eq!(filled_bars(0.01), 1);
        assert_eq!(filled_bars(0.0), 0);
    }
}
