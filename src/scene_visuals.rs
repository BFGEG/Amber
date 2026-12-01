use bfge::math::Vec3;
use bfge::{
    DirectionalLight, SceneApi, SceneError, SceneLighting, SceneNodeId, SceneObjectId, Transform,
};

use crate::{
    kolvir::StepPhase,
    kolvir_level,
    scene_state::{SceneKind, SceneState},
    section_scene::SectionVisuals,
    zone::ZoneId,
    zone_scene::{CheckpointGroup, CheckpointVisuals, HazardVisuals, ZoneVisuals},
};

/// Два заранее построенных набора геометрии. Загрузка меняет видимость и состояние,
/// не создавая новых узлов, персонажей и обработчиков в цикле кадров.
pub struct SceneVisuals {
    pub primary_objects: Vec<SceneObjectId>,
    pub demo_objects: Vec<SceneObjectId>,
    pub demo_amber_objects: Vec<SceneObjectId>,
    pub demo_shadow_objects: Vec<SceneObjectId>,
    pub courtyard_objects: Vec<SceneObjectId>,
    pub kolvir_objects: Vec<SceneObjectId>,
    pub kolvir_crumbling_objects: Vec<SceneObjectId>,
    pub kolvir_crumbling_nodes: Vec<SceneNodeId>,
    pub kolvir_rock_nodes: Vec<SceneNodeId>,
    pub primary_outlines: Vec<SceneObjectId>,
    pub demo_outlines: Vec<SceneObjectId>,
    pub demo_amber_outlines: Vec<SceneObjectId>,
    pub demo_shadow_outlines: Vec<SceneObjectId>,
    pub courtyard_outlines: Vec<SceneObjectId>,
    pub kolvir_outlines: Vec<SceneObjectId>,
    pub player_outlines: Vec<SceneObjectId>,
    pub zones: ZoneVisuals,
    pub hazards: HazardVisuals,
    pub checkpoint: Option<CheckpointVisuals>,
    pub reflection_checkpoints: CheckpointGroup,
    pub kolvir_checkpoints: CheckpointGroup,
    pub skybox: crate::skybox::Skybox,
    pub kolvir_skybox: crate::skybox::Skybox,
    pub section: Option<SectionVisuals>,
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

fn scene_lighting(kind: SceneKind) -> SceneLighting {
    if kind == SceneKind::Kolvir {
        SceneLighting {
            ambient: Vec3::splat(0.3),
            directional: DirectionalLight {
                direction: Vec3::new(-0.35, -1.0, -0.55),
                color: Vec3::new(0.74, 0.82, 0.95),
            },
        }
    } else {
        SceneLighting {
            ambient: Vec3::splat(0.3),
            directional: DirectionalLight {
                direction: Vec3::new(-0.5, -1.0, -0.7),
                color: Vec3::splat(0.8),
            },
        }
    }
}

impl SceneVisuals {
    pub fn activate(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        scene.set_lighting(scene_lighting(state.kind))?;
        let kolvir = state.kind == SceneKind::Kolvir;
        self.skybox.set_visible(scene, !kolvir)?;
        self.kolvir_skybox.set_visible(scene, kolvir)?;
        let primary = matches!(state.kind, SceneKind::Course | SceneKind::Physics);
        let reflections = state.kind == SceneKind::Reflections;
        visibility(scene, &self.primary_objects, primary)?;
        visibility(scene, &self.demo_objects, reflections)?;
        visibility(
            scene,
            &self.courtyard_objects,
            state.kind == SceneKind::Demo,
        )?;
        visibility(scene, &self.kolvir_objects, state.kind == SceneKind::Kolvir)?;
        self.synchronize_kolvir(scene, state)?;
        self.synchronize_reflection(scene, state, debug)?;
        self.zones.set_visible(scene, primary)?;
        self.zones.synchronize(scene, &state.zone_set)?;
        self.hazards.reset(scene)?;
        self.hazards.set_visible(scene, primary)?;
        if let Some(checkpoint) = &mut self.checkpoint {
            checkpoint.reset(scene)?;
            checkpoint.set_visible(scene, primary)?;
        }
        self.reflection_checkpoints.reset(scene)?;
        self.reflection_checkpoints
            .set_visible(scene, state.kind == SceneKind::Reflections)?;
        self.kolvir_checkpoints.reset(scene)?;
        self.kolvir_checkpoints
            .set_visible(scene, state.kind == SceneKind::Kolvir)?;
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.set_debug(scene, state.kind, debug)
    }

    pub fn activate_checkpoint(
        &mut self,
        scene: &mut dyn SceneApi,
        kind: SceneKind,
        id: ZoneId,
    ) -> Result<(), SceneError> {
        match kind {
            SceneKind::Course => {
                if let Some(checkpoint) = &mut self.checkpoint {
                    checkpoint.activate(scene)?;
                }
            }
            SceneKind::Reflections => self.reflection_checkpoints.activate(scene, id)?,
            SceneKind::Kolvir => self.kolvir_checkpoints.activate(scene, id)?,
            SceneKind::Physics | SceneKind::Demo => {}
        }
        Ok(())
    }

    pub fn set_debug(
        &self,
        scene: &mut dyn SceneApi,
        kind: SceneKind,
        enabled: bool,
    ) -> Result<(), SceneError> {
        visibility(
            scene,
            &self.primary_outlines,
            enabled && matches!(kind, SceneKind::Course | SceneKind::Physics),
        )?;
        visibility(
            scene,
            &self.demo_outlines,
            enabled && kind == SceneKind::Reflections,
        )?;
        visibility(
            scene,
            &self.courtyard_outlines,
            enabled && kind == SceneKind::Demo,
        )?;
        visibility(
            scene,
            &self.kolvir_outlines,
            enabled && kind == SceneKind::Kolvir,
        )?;
        visibility(scene, &self.player_outlines, enabled)
    }

    pub fn synchronize_kolvir(
        &self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
    ) -> Result<(), SceneError> {
        let Some(kolvir) = &state.kolvir else {
            return Ok(());
        };
        for (index, (object, node)) in self
            .kolvir_crumbling_objects
            .iter()
            .zip(&self.kolvir_crumbling_nodes)
            .enumerate()
        {
            let step = &kolvir_level::crumbling_steps()[index];
            let phase = kolvir.phase(index);
            match phase {
                StepPhase::Intact => {
                    scene.set_object_visible(*object, true)?;
                    scene.set_object_color(*object, step.color)?;
                    scene.set_node_transform(
                        *node,
                        Transform {
                            translation: step.geometry.center,
                            scale: step.geometry.size,
                            ..Transform::default()
                        },
                    )?;
                }
                StepPhase::Warning => {
                    scene.set_object_visible(*object, true)?;
                    scene.set_object_color(*object, step.warning_color)?;
                    scene.set_node_transform(
                        *node,
                        Transform {
                            translation: step.geometry.center,
                            scale: step.geometry.size,
                            ..Transform::default()
                        },
                    )?;
                }
                StepPhase::Collapsing => {
                    let progress = kolvir.collapse_progress(index);
                    let spread = 1.0 - 0.45 * progress;
                    scene.set_object_visible(*object, true)?;
                    scene.set_object_color(
                        *object,
                        [
                            step.warning_color[0],
                            step.warning_color[1] * (1.0 - 0.3 * progress),
                            step.warning_color[2],
                        ],
                    )?;
                    scene.set_node_transform(
                        *node,
                        Transform {
                            translation: step.geometry.center - Vec3::Y * (0.4 * progress),
                            scale: Vec3::new(
                                step.geometry.size.x * spread,
                                step.geometry.size.y * (1.0 - 0.7 * progress),
                                step.geometry.size.z * spread,
                            ),
                            ..Transform::default()
                        },
                    )?;
                }
                StepPhase::Broken => scene.set_object_visible(*object, false)?,
            }
        }
        for (node, position) in self.kolvir_rock_nodes.iter().zip(kolvir.rock_positions()) {
            scene.set_node_transform(
                *node,
                Transform {
                    translation: position,
                    scale: kolvir_level::ROCK_SIZE,
                    ..Transform::default()
                },
            )?;
        }
        Ok(())
    }

    pub fn synchronize_reflection(
        &self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let demo = state.kind == SceneKind::Reflections;
        let reflection = state.reflection();
        let amber = demo && reflection == Some(crate::reflection::Reflection::Amber);
        let shadow = demo && reflection == Some(crate::reflection::Reflection::Shadow);
        visibility(scene, &self.demo_amber_objects, amber)?;
        visibility(scene, &self.demo_shadow_objects, shadow)?;
        visibility(scene, &self.demo_amber_outlines, amber && debug)?;
        visibility(scene, &self.demo_shadow_outlines, shadow && debug)
    }
}
