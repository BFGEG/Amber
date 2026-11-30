use bfge::math::Vec3;
use bfge::{DirectionalLight, SceneApi, SceneError, SceneLighting, SceneObjectId};

use crate::{
    reflection::Reflection,
    scene_state::{SceneKind, SceneState},
    section_scene::SectionVisuals,
    zone_scene::{CheckpointVisuals, HazardVisuals, ZoneVisuals},
};

/// Экземпляр куба, которому палитра Отражения задаёт оттенок.
pub struct PaletteObject {
    pub object: SceneObjectId,
    pub base_color: [f32; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PaletteKey {
    Course,
    Reflection(Reflection),
}

/// Два заранее построенных набора геометрии. Загрузка меняет видимость и состояние,
/// не создавая новых узлов, персонажей и обработчиков в цикле кадров.
pub struct SceneVisuals {
    pub primary_objects: Vec<SceneObjectId>,
    pub demo_objects: Vec<PaletteObject>,
    pub demo_amber_objects: Vec<PaletteObject>,
    pub demo_shadow_objects: Vec<PaletteObject>,
    pub primary_outlines: Vec<SceneObjectId>,
    pub demo_outlines: Vec<SceneObjectId>,
    pub demo_amber_outlines: Vec<SceneObjectId>,
    pub demo_shadow_outlines: Vec<SceneObjectId>,
    pub player_outlines: Vec<SceneObjectId>,
    pub zones: ZoneVisuals,
    pub hazards: HazardVisuals,
    pub checkpoint: Option<CheckpointVisuals>,
    pub section: Option<SectionVisuals>,
    pub(crate) palette: Option<PaletteKey>,
}

fn visibility(
    scene: &mut dyn SceneApi,
    objects: &[SceneObjectId],
    visible: bool,
) -> Result<(), SceneError> {
    for object in objects {
        scene.set_object_visible(*object, visible)?;
    }
    Ok(())
}

fn palette_visibility(
    scene: &mut dyn SceneApi,
    objects: &[PaletteObject],
    visible: bool,
) -> Result<(), SceneError> {
    for object in objects {
        scene.set_object_visible(object.object, visible)?;
    }
    Ok(())
}

fn course_lighting() -> SceneLighting {
    SceneLighting {
        ambient: Vec3::splat(0.3),
        directional: DirectionalLight {
            direction: Vec3::new(-0.5, -1.0, -0.7),
            color: Vec3::splat(0.8),
        },
    }
}

fn reflection_style(reflection: Reflection) -> (SceneLighting, [f32; 3]) {
    match reflection {
        Reflection::Amber => (
            SceneLighting {
                ambient: Vec3::splat(0.3),
                directional: DirectionalLight {
                    direction: Vec3::new(-0.55, -1.0, -0.35),
                    color: Vec3::new(0.95, 0.78, 0.52),
                },
            },
            [1.25, 0.95, 0.62],
        ),
        Reflection::Shadow => (
            SceneLighting {
                ambient: Vec3::splat(0.3),
                directional: DirectionalLight {
                    direction: Vec3::new(0.35, -1.0, -0.75),
                    color: Vec3::new(0.48, 0.62, 0.95),
                },
            },
            [0.62, 0.82, 1.3],
        ),
    }
}

fn tinted(color: [f32; 3], tint: [f32; 3]) -> [f32; 3] {
    [color[0] * tint[0], color[1] * tint[1], color[2] * tint[2]]
}

impl SceneVisuals {
    pub fn activate(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let primary = state.kind != SceneKind::Demo;
        visibility(scene, &self.primary_objects, primary)?;
        palette_visibility(scene, &self.demo_objects, !primary)?;
        self.synchronize_reflection(scene, state, debug)?;
        self.zones.set_visible(scene, primary)?;
        self.zones.synchronize(scene, &state.zone_set)?;
        self.hazards.reset(scene)?;
        self.hazards.set_visible(scene, primary)?;
        if let Some(checkpoint) = &mut self.checkpoint {
            checkpoint.reset(scene)?;
            checkpoint.set_visible(scene, primary)?;
        }
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.set_debug(scene, state, debug)
    }

    pub fn set_debug(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        enabled: bool,
    ) -> Result<(), SceneError> {
        let demo = state.kind == SceneKind::Demo;
        visibility(scene, &self.primary_outlines, enabled && !demo)?;
        visibility(scene, &self.demo_outlines, enabled && demo)?;
        visibility(scene, &self.player_outlines, enabled)?;
        self.set_reflection_outlines(scene, state, enabled)
    }

    /// Палитра и условные опоры меняются вместе с игровым состоянием Отражения.
    pub fn synchronize_reflection(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let reflection = state.reflection();
        let amber = state.kind == SceneKind::Demo && reflection == Some(Reflection::Amber);
        let shadow = state.kind == SceneKind::Demo && reflection == Some(Reflection::Shadow);
        palette_visibility(scene, &self.demo_amber_objects, amber)?;
        palette_visibility(scene, &self.demo_shadow_objects, shadow)?;
        self.set_reflection_outlines(scene, state, debug)?;
        self.apply_palette(scene, state)
    }

    fn set_reflection_outlines(
        &self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        enabled: bool,
    ) -> Result<(), SceneError> {
        let reflection = state.reflection();
        let demo = state.kind == SceneKind::Demo;
        visibility(
            scene,
            &self.demo_amber_outlines,
            enabled && demo && reflection == Some(Reflection::Amber),
        )?;
        visibility(
            scene,
            &self.demo_shadow_outlines,
            enabled && demo && reflection == Some(Reflection::Shadow),
        )
    }

    fn apply_palette(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
    ) -> Result<(), SceneError> {
        let key = match (state.kind, state.reflection()) {
            (SceneKind::Demo, Some(reflection)) => PaletteKey::Reflection(reflection),
            _ => PaletteKey::Course,
        };
        if self.palette == Some(key) {
            return Ok(());
        }
        let (lighting, tint) = match key {
            PaletteKey::Course => (course_lighting(), [1.0; 3]),
            PaletteKey::Reflection(reflection) => reflection_style(reflection),
        };
        scene.set_lighting(lighting)?;
        if matches!(key, PaletteKey::Reflection(_)) {
            for object in self
                .demo_objects
                .iter()
                .chain(&self.demo_amber_objects)
                .chain(&self.demo_shadow_objects)
            {
                scene.set_object_color(object.object, tinted(object.base_color, tint))?;
            }
        }
        self.palette = Some(key);
        Ok(())
    }
}
