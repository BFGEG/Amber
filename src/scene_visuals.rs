use bfge::math::Vec3;
use bfge::{
    DirectionalLight, SceneApi, SceneError, SceneLighting, SceneNodeId, SceneObjectId, Transform,
};

use crate::{
    kolvir::StepPhase,
    kolvir_level,
    reflection::Reflection,
    scene_state::{SceneKind, SceneState},
    section_scene::SectionVisuals,
    tir::PlatformPhase,
    tir_level,
    tir_timer_scene::TirTimerVisuals,
    zone::ZoneId,
    zone_scene::{CheckpointGroup, CheckpointVisuals, HazardVisuals, ZoneVisuals},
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
    pub kolvir_objects: Vec<SceneObjectId>,
    pub kolvir_crumbling_objects: Vec<SceneObjectId>,
    pub kolvir_rock_node: Option<SceneNodeId>,
    pub kolvir_outlines: Vec<SceneObjectId>,
    pub primary_objects: Vec<SceneObjectId>,
    pub reflection_objects: Vec<SceneObjectId>,
    pub reflection_amber_objects: Vec<SceneObjectId>,
    pub reflection_shadow_objects: Vec<SceneObjectId>,
    pub demo_objects: Vec<PaletteObject>,
    pub demo_amber_objects: Vec<PaletteObject>,
    pub demo_shadow_objects: Vec<PaletteObject>,
    pub demo_amber_outlines: Vec<SceneObjectId>,
    pub demo_shadow_outlines: Vec<SceneObjectId>,
    pub tir_objects: Vec<SceneObjectId>,
    pub tir_moving_node: SceneNodeId,
    pub tir_lift_node: SceneNodeId,
    pub tir_phase_objects: Vec<SceneObjectId>,
    pub tir_phase_edge_objects: Vec<Vec<SceneObjectId>>,
    pub tir_touch_objects: Vec<SceneObjectId>,
    pub tir_touch_edges: Vec<Vec<SceneObjectId>>,
    pub tir_gallery_objects: Vec<SceneObjectId>,
    pub tir_gallery_edges: Vec<Vec<SceneObjectId>>,
    pub primary_outlines: Vec<SceneObjectId>,
    pub reflection_outlines: Vec<SceneObjectId>,
    pub reflection_amber_outlines: Vec<SceneObjectId>,
    pub reflection_shadow_outlines: Vec<SceneObjectId>,
    pub demo_outlines: Vec<SceneObjectId>,
    pub tir_outlines: Vec<SceneObjectId>,
    pub tir_phase_outlines: Vec<SceneObjectId>,
    pub tir_touch_outlines: Vec<SceneObjectId>,
    pub tir_gallery_outlines: Vec<SceneObjectId>,
    pub player_outlines: Vec<SceneObjectId>,
    pub zones: ZoneVisuals,
    pub hazards: HazardVisuals,
    pub checkpoint: Option<CheckpointVisuals>,
    pub reflection_checkpoints: CheckpointGroup,
    pub kolvir_checkpoints: CheckpointGroup,
    pub tir_checkpoints: Vec<CheckpointVisuals>,
    pub tir_timer: TirTimerVisuals,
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
        let primary = matches!(state.kind, SceneKind::Course | SceneKind::Physics);
        let reflections = state.kind == SceneKind::Reflections;
        visibility(scene, &self.primary_objects, primary)?;
        visibility(scene, &self.reflection_objects, reflections)?;
        for object in &self.demo_objects {
            scene.set_object_visible(object.object, state.kind == SceneKind::Demo)?;
        }
        visibility(scene, &self.kolvir_objects, state.kind == SceneKind::Kolvir)?;
        visibility(scene, &self.tir_objects, state.kind == SceneKind::Tir)?;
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
        for checkpoint in &mut self.tir_checkpoints {
            checkpoint.reset(scene)?;
            checkpoint.set_visible(scene, state.kind == SceneKind::Tir)?;
        }
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.synchronize_tir(scene, state, debug)?;
        self.set_debug(scene, state, debug)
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
            SceneKind::Tir => {
                if let Some(checkpoint) = self.tir_checkpoints.get_mut(id.0) {
                    checkpoint.activate(scene)?;
                }
            }
            SceneKind::Physics | SceneKind::Demo => {}
        }
        Ok(())
    }

    pub fn set_debug(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        enabled: bool,
    ) -> Result<(), SceneError> {
        let kind = state.kind;
        self.synchronize_reflection(scene, state, enabled)?;
        visibility(
            scene,
            &self.primary_outlines,
            enabled && matches!(kind, SceneKind::Course | SceneKind::Physics),
        )?;
        visibility(
            scene,
            &self.reflection_outlines,
            enabled && kind == SceneKind::Reflections,
        )?;
        visibility(
            scene,
            &self.demo_outlines,
            enabled && kind == SceneKind::Demo,
        )?;
        visibility(
            scene,
            &self.kolvir_outlines,
            enabled && kind == SceneKind::Kolvir,
        )?;
        visibility(scene, &self.tir_outlines, enabled && kind == SceneKind::Tir)?;
        visibility(scene, &self.tir_phase_outlines, false)?;
        visibility(scene, &self.tir_touch_outlines, false)?;
        visibility(scene, &self.tir_gallery_outlines, false)?;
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
        for (index, object) in self.kolvir_crumbling_objects.iter().enumerate() {
            let step = &kolvir_level::crumbling_steps()[index];
            match kolvir.phase(index) {
                StepPhase::Intact => {
                    scene.set_object_visible(*object, true)?;
                    scene.set_object_color(*object, step.color)?;
                }
                StepPhase::Warning => {
                    scene.set_object_visible(*object, true)?;
                    scene.set_object_color(*object, step.warning_color)?;
                }
                StepPhase::Broken => scene.set_object_visible(*object, false)?,
            }
        }
        if let Some(node) = self.kolvir_rock_node {
            scene.set_node_transform(
                node,
                Transform {
                    translation: kolvir.rock_position(),
                    scale: kolvir_level::ROCK_SIZE,
                    ..Transform::default()
                },
            )?;
        }
        Ok(())
    }

    pub fn synchronize_reflection(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let demo = state.kind == SceneKind::Reflections;
        let reflection = state.reflection();
        let amber = demo && reflection == Some(crate::reflection::Reflection::Amber);
        let shadow = demo && reflection == Some(crate::reflection::Reflection::Shadow);
        visibility(scene, &self.reflection_amber_objects, amber)?;
        visibility(scene, &self.reflection_shadow_objects, shadow)?;
        visibility(scene, &self.reflection_amber_outlines, amber && debug)?;
        visibility(scene, &self.reflection_shadow_outlines, shadow && debug)?;
        let courtyard = state.kind == SceneKind::Demo;
        let amber = courtyard && reflection == Some(Reflection::Amber);
        let shadow = courtyard && reflection == Some(Reflection::Shadow);
        for (objects, visible) in [
            (&self.demo_amber_objects, amber),
            (&self.demo_shadow_objects, shadow),
        ] {
            for object in objects {
                scene.set_object_visible(object.object, visible)?;
            }
        }
        visibility(scene, &self.demo_amber_outlines, amber && debug)?;
        visibility(scene, &self.demo_shadow_outlines, shadow && debug)?;
        let key = match (state.kind, state.reflection()) {
            (SceneKind::Demo | SceneKind::Reflections, Some(reflection)) => {
                PaletteKey::Reflection(reflection)
            }
            _ => PaletteKey::Course,
        };
        if self.palette != Some(key) {
            let (lighting, tint) = match key {
                PaletteKey::Course => (course_lighting(), [1.0; 3]),
                PaletteKey::Reflection(reflection) => reflection_style(reflection),
            };
            scene.set_lighting(lighting)?;
            for object in self
                .demo_objects
                .iter()
                .chain(&self.demo_amber_objects)
                .chain(&self.demo_shadow_objects)
            {
                scene.set_object_color(object.object, tinted(object.base_color, tint))?;
            }
            self.palette = Some(key);
        }
        Ok(())
    }

    pub fn synchronize_tir(
        &self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        if let Some(tir) = &state.tir {
            let platform = tir.moving_block();
            scene.set_node_transform(
                self.tir_moving_node,
                Transform {
                    translation: platform.center,
                    scale: platform.size,
                    ..Transform::default()
                },
            )?;
            let lift = tir.lift_block();
            scene.set_node_transform(
                self.tir_lift_node,
                Transform {
                    translation: lift.center,
                    scale: lift.size,
                    ..Transform::default()
                },
            )?;
        }
        for (index, object) in self.tir_phase_objects.iter().enumerate() {
            let phase = state.tir.as_ref().map(|tir| tir.phase_at(index));
            let visible = matches!(phase, Some(PlatformPhase::Stable | PlatformPhase::Warning))
                && state.kind == SceneKind::Tir;
            scene.set_object_visible(*object, visible)?;
            visibility(scene, &self.tir_phase_edge_objects[index], visible)?;
            if visible {
                let color = match phase {
                    Some(PlatformPhase::Warning)
                        if state
                            .tir
                            .as_ref()
                            .is_some_and(|tir| tir.warning_bright_at(index)) =>
                    {
                        tir_level::WARNING_FLASH_COLOR
                    }
                    Some(PlatformPhase::Warning) => tir_level::WARNING_COLOR,
                    _ => tir_level::PHASE_COLOR,
                };
                scene.set_object_color(*object, color)?;
                let edge_color = if phase == Some(PlatformPhase::Warning) {
                    color
                } else {
                    tir_level::EDGE_COLOR
                };
                for edge in &self.tir_phase_edge_objects[index] {
                    scene.set_object_color(*edge, edge_color)?;
                }
            }
        }
        for (index, object) in self.tir_touch_objects.iter().enumerate() {
            let touch_phase = state.tir.as_ref().map(|tir| tir.touch_phase(index));
            let touch_visible = matches!(
                touch_phase,
                Some(PlatformPhase::Stable | PlatformPhase::Warning)
            );
            scene.set_object_visible(*object, touch_visible)?;
            visibility(scene, &self.tir_touch_edges[index], touch_visible)?;
            if touch_visible {
                let color = match touch_phase {
                    Some(PlatformPhase::Warning)
                        if state
                            .tir
                            .as_ref()
                            .is_some_and(|tir| tir.touch_warning_bright(index)) =>
                    {
                        tir_level::TOUCH_FLASH_COLOR
                    }
                    Some(PlatformPhase::Warning) => tir_level::TOUCH_WARNING_COLOR,
                    _ => tir_level::TOUCH_COLOR,
                };
                scene.set_object_color(*object, color)?;
                for edge in &self.tir_touch_edges[index] {
                    scene.set_object_color(*edge, color)?;
                }
            }
        }
        for (index, object) in self.tir_gallery_objects.iter().enumerate() {
            let phase = state.tir.as_ref().map(|tir| tir.gallery_phase(index));
            let visible = matches!(phase, Some(PlatformPhase::Stable | PlatformPhase::Warning));
            scene.set_object_visible(*object, visible)?;
            visibility(scene, &self.tir_gallery_edges[index], visible)?;
            if visible {
                let color = match phase {
                    Some(PlatformPhase::Warning)
                        if state
                            .tir
                            .as_ref()
                            .is_some_and(|tir| tir.gallery_warning_bright(index)) =>
                    {
                        tir_level::WARNING_FLASH_COLOR
                    }
                    Some(PlatformPhase::Warning) => tir_level::DAWN_WARNING_COLOR,
                    _ => tir_level::DAWN_COLOR,
                };
                scene.set_object_color(*object, color)?;
                for edge in &self.tir_gallery_edges[index] {
                    scene.set_object_color(*edge, color)?;
                }
            }
        }
        visibility(
            scene,
            &self.tir_gallery_outlines,
            state.kind == SceneKind::Tir && debug,
        )?;
        visibility(
            scene,
            &self.tir_touch_outlines,
            state.kind == SceneKind::Tir && debug,
        )?;
        visibility(
            scene,
            &self.tir_phase_outlines,
            debug && state.kind == SceneKind::Tir,
        )
    }
}
