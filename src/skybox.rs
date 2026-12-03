use std::error::Error;
use std::path::Path;

use bfge::math::Vec3;
use bfge::{Engine, EngineApi, SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform};

const KOLVIR_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/sky.obj");

const DAY_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/skybox.obj");
const NIGHT_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/skybox-night.obj");
// В закреплённой версии BFGE дальняя плоскость камеры находится на расстоянии 100.
const RADIUS: f32 = 99.0;

pub struct Skybox {
    node: SceneNodeId,
    transform: Transform,
    day: SceneObjectId,
    night: SceneObjectId,
    kolvir: SceneObjectId,
}

impl Skybox {
    pub fn follow(&mut self, scene: &mut dyn SceneApi, position: Vec3) -> Result<(), SceneError> {
        if position != self.transform.translation {
            self.transform.translation = position;
            scene.set_node_transform(self.node, self.transform)?;
        }
        Ok(())
    }

    pub fn synchronize(
        &self,
        scene: &mut dyn SceneApi,
        kind: crate::scene_state::SceneKind,
        dawn: f32,
    ) -> Result<(), SceneError> {
        let moonlit_city = kind == crate::scene_state::SceneKind::Tir;
        let kolvir = kind == crate::scene_state::SceneKind::Kolvir;
        scene.set_object_visible(self.kolvir, kolvir)?;
        scene.set_object_visible(self.day, !moonlit_city && !kolvir)?;
        scene.set_object_visible(self.night, moonlit_city)?;
        if moonlit_city {
            // Луна остаётся видимой в начале рассвета, а горизонт теплеет.
            scene.set_object_color(
                self.night,
                [3.33 + 2.8 * dawn, 3.33 + 0.9 * dawn, 3.33 - 1.2 * dawn],
            )?;
        }
        Ok(())
    }
}

pub fn add_to_scene(engine: &mut Engine) -> Result<Skybox, Box<dyn Error>> {
    let scene = engine.scene();
    let node = scene.create_node(scene.root_node())?;
    let transform = Transform {
        translation: scene.viewpoint().position,
        scale: Vec3::splat(RADIUS),
        ..Transform::default()
    };
    scene.set_node_transform(node, transform)?;
    let day = engine.load_model(Path::new(DAY_MODEL), node)?;
    let night = engine.load_model(Path::new(NIGHT_MODEL), node)?;
    let kolvir = engine.load_model(Path::new(KOLVIR_MODEL), node)?;
    // Текстура учитывает направленный свет сцены. Компенсируем фоновый свет 0,3.
    engine.scene().set_object_color(day, [1.0 / 0.3; 3])?;
    engine.scene().set_object_color(kolvir, [1.0 / 0.3; 3])?;
    let sky = Skybox {
        node,
        transform,
        day,
        night,
        kolvir,
    };
    sky.synchronize(engine.scene(), crate::scene_state::SceneKind::Course, 0.0)?;
    Ok(sky)
}
