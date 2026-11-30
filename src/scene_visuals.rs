use bfge::{SceneApi, SceneError, SceneObjectId};

use crate::{
    scene_state::{SceneKind, SceneState},
    section_scene::SectionVisuals,
    tir::{PlatformPhase, TirState},
    tir_level,
    zone_scene::{CheckpointVisuals, HazardVisuals, ZoneVisuals},
};

/// Два заранее построенных набора геометрии. Загрузка меняет видимость и состояние,
/// не создавая новых узлов, персонажей и обработчиков в цикле кадров.
pub struct SceneVisuals {
    pub primary_objects: Vec<SceneObjectId>,
    pub demo_objects: Vec<SceneObjectId>,
    pub tir_objects: Vec<SceneObjectId>,
    pub tir_phase_object: SceneObjectId,
    pub tir_phase_edge_objects: Vec<SceneObjectId>,
    pub primary_outlines: Vec<SceneObjectId>,
    pub demo_outlines: Vec<SceneObjectId>,
    pub tir_outlines: Vec<SceneObjectId>,
    pub tir_phase_outlines: Vec<SceneObjectId>,
    pub player_outlines: Vec<SceneObjectId>,
    pub zones: ZoneVisuals,
    pub hazards: HazardVisuals,
    pub checkpoint: Option<CheckpointVisuals>,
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
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.set_debug(scene, state.kind, debug)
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
        visibility(scene, &self.player_outlines, enabled)
    }

    pub fn synchronize_tir(
        &self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
        debug: bool,
    ) -> Result<(), SceneError> {
        let phase = state.tir.as_ref().map(TirState::phase);
        let visible = matches!(phase, Some(PlatformPhase::Stable | PlatformPhase::Warning));
        scene.set_object_visible(
            self.tir_phase_object,
            visible && state.kind == SceneKind::Tir,
        )?;
        if visible {
            let color = match phase {
                Some(PlatformPhase::Warning)
                    if state.tir.as_ref().is_some_and(|tir| tir.warning_bright()) =>
                {
                    tir_level::WARNING_FLASH_COLOR
                }
                Some(PlatformPhase::Warning) => tir_level::WARNING_COLOR,
                _ => tir_level::PHASE_COLOR,
            };
            scene.set_object_color(self.tir_phase_object, color)?;
            let edge_color = if phase == Some(PlatformPhase::Warning) {
                color
            } else {
                tir_level::EDGE_COLOR
            };
            for edge in &self.tir_phase_edge_objects {
                scene.set_object_color(*edge, edge_color)?;
            }
        }
        visibility(
            scene,
            &self.tir_phase_outlines,
            visible && debug && state.kind == SceneKind::Tir,
        )
    }
}
