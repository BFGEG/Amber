use bfge::math::Vec3;
use bfge::{SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform};

use crate::rebma_level::{CENTER_POSITION, CENTER_RADIUS};

const IDLE_COLOR: [f32; 3] = [0.2, 0.35, 0.45];
const READY_COLOR: [f32; 3] = [1.3, 1.15, 0.75];

pub struct CenterVisuals {
    objects: [SceneObjectId; 2],
    ready: bool,
}

impl CenterVisuals {
    pub fn new(
        scene: &mut dyn SceneApi,
        root: SceneNodeId,
        ring: SceneObjectId,
        light: SceneObjectId,
    ) -> Result<Self, SceneError> {
        let scale = CENTER_RADIUS / 1.05;
        let base = scene.create_node(root)?;
        scene.set_node_transform(
            base,
            Transform {
                translation: CENTER_POSITION + Vec3::Y * 0.05,
                scale: Vec3::new(scale, 1.0, scale),
                ..Transform::default()
            },
        )?;
        let ring = scene.clone_object(ring, base)?;
        let column = scene.create_node(base)?;
        scene.set_node_transform(
            column,
            Transform {
                scale: Vec3::new(1.0, 3.0, 1.0),
                ..Transform::default()
            },
        )?;
        scene.reparent_object(light, column)?;
        for object in [ring, light] {
            scene.set_object_color(object, IDLE_COLOR)?;
        }
        Ok(Self {
            objects: [ring, light],
            ready: false,
        })
    }

    pub fn set_visible(&self, scene: &mut dyn SceneApi, visible: bool) -> Result<(), SceneError> {
        for object in self.objects {
            scene.set_object_visible(object, visible)?;
        }
        Ok(())
    }

    pub fn synchronize(&mut self, scene: &mut dyn SceneApi, ready: bool) -> Result<(), SceneError> {
        if self.ready != ready {
            for object in self.objects {
                scene.set_object_color(object, if ready { READY_COLOR } else { IDLE_COLOR })?;
            }
            self.ready = ready;
        }
        Ok(())
    }
}
