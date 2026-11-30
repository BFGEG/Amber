use bfge::{SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform};

use crate::{
    scene_state::{SceneKind, SceneState},
    section_scene::SectionVisuals,
    tir::PlatformPhase,
    tir_level,
    tir_timer_scene::TirTimerVisuals,
    zone::ZoneId,
    zone_scene::{CheckpointVisuals, HazardVisuals, ZoneVisuals},
};

/// Два заранее построенных набора геометрии. Загрузка меняет видимость и состояние,
/// не создавая новых узлов, персонажей и обработчиков в цикле кадров.
pub struct SceneVisuals {
    pub primary_objects: Vec<SceneObjectId>,
    pub demo_objects: Vec<SceneObjectId>,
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
    pub demo_outlines: Vec<SceneObjectId>,
    pub tir_outlines: Vec<SceneObjectId>,
    pub tir_phase_outlines: Vec<SceneObjectId>,
    pub tir_touch_outlines: Vec<SceneObjectId>,
    pub tir_gallery_outlines: Vec<SceneObjectId>,
    pub player_outlines: Vec<SceneObjectId>,
    pub zones: ZoneVisuals,
    pub hazards: HazardVisuals,
    pub checkpoint: Option<CheckpointVisuals>,
    pub tir_checkpoints: Vec<CheckpointVisuals>,
    pub tir_timer: TirTimerVisuals,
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

impl SceneVisuals {
    pub fn activate(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let primary = matches!(state.kind, SceneKind::Course | SceneKind::Physics);
        visibility(scene, &self.primary_objects, primary)?;
        visibility(scene, &self.demo_objects, state.kind == SceneKind::Demo)?;
        visibility(scene, &self.tir_objects, state.kind == SceneKind::Tir)?;
        self.zones.set_visible(scene, primary)?;
        self.zones.synchronize(scene, &state.zone_set)?;
        self.hazards.reset(scene)?;
        self.hazards.set_visible(scene, primary)?;
        if let Some(checkpoint) = &mut self.checkpoint {
            checkpoint.reset(scene)?;
            checkpoint.set_visible(scene, primary)?;
        }
        for checkpoint in &mut self.tir_checkpoints {
            checkpoint.reset(scene)?;
            checkpoint.set_visible(scene, state.kind == SceneKind::Tir)?;
        }
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.set_debug(scene, state.kind, debug)?;
        self.synchronize_tir(scene, state, debug)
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
            enabled && kind == SceneKind::Demo,
        )?;
        visibility(scene, &self.tir_outlines, enabled && kind == SceneKind::Tir)?;
        visibility(scene, &self.tir_phase_outlines, false)?;
        visibility(scene, &self.tir_touch_outlines, false)?;
        visibility(scene, &self.tir_gallery_outlines, false)?;
        visibility(scene, &self.player_outlines, enabled)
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
            SceneKind::Tir => {
                if let Some(checkpoint) = self.tir_checkpoints.get_mut(id.0) {
                    checkpoint.activate(scene)?;
                }
            }
            SceneKind::Physics | SceneKind::Demo => {}
        }
        Ok(())
    }
}
