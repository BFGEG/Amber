use bfge::math::Vec3;
use bfge::{
    DirectionalLight, SceneApi, SceneError, SceneLighting, SceneNodeId, SceneObjectId, Transform,
    ViewpointState,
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
    world::StaticBox,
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
    pub rebma_path: SceneObjectId,
    pub rebma_curved_veils: Vec<SceneObjectId>,
    pub rebma_path_alert: bool,
    pub rebma_objects: Vec<SceneObjectId>,
    pub rebma_outlines: Vec<SceneObjectId>,
    pub rebma_checkpoints: CheckpointGroup,
    pub rebma_center: crate::rebma_scene::CenterVisuals,
    pub kolvir_objects: Vec<SceneObjectId>,
    pub kolvir_crumbling_objects: Vec<SceneObjectId>,
    pub kolvir_rock_nodes: Vec<SceneNodeId>,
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
    pub tir_city: CityVisuals,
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

pub struct CityVisuals {
    objects: Vec<CityVisual>,
}

struct CityVisual {
    object: SceneObjectId,
    center: Vec3,
    radius: f32,
    visible: bool,
}

impl CityVisuals {
    pub fn new(objects: Vec<(SceneObjectId, StaticBox)>) -> Self {
        Self {
            objects: objects
                .into_iter()
                .map(|(object, geometry)| CityVisual {
                    object,
                    center: geometry.center,
                    radius: geometry.size.length() * 0.5,
                    visible: true,
                })
                .collect(),
        }
    }

    fn set_scene_visible(
        &mut self,
        scene: &mut dyn SceneApi,
        visible: bool,
    ) -> Result<(), SceneError> {
        for item in &mut self.objects {
            scene.set_object_visible(item.object, visible)?;
            item.visible = visible;
        }
        Ok(())
    }

    pub fn synchronize(
        &mut self,
        scene: &mut dyn SceneApi,
        active: bool,
        viewpoint: ViewpointState,
    ) -> Result<(), SceneError> {
        if !active {
            return Ok(());
        }
        for item in &mut self.objects {
            let visible = city_block_visible(item.center, item.radius, viewpoint);
            if visible != item.visible {
                scene.set_object_visible(item.object, visible)?;
                item.visible = visible;
            }
        }
        Ok(())
    }
}

fn city_block_visible(center: Vec3, radius: f32, viewpoint: ViewpointState) -> bool {
    let offset = center - viewpoint.position;
    let distance_squared = offset.length_squared();
    // FollowCamera::place задаёт единичное направление. Дальняя плоскость
    // ограничивает глубину, а не расстояние до углов кадра.
    let depth = offset.dot(viewpoint.direction);
    if depth < -radius || depth - radius > 100.0 {
        return false;
    }
    let sideways_squared = (distance_squared - depth * depth).max(0.0);
    let side_limit = depth.max(0.0) * 2.5 + radius + 2.0;
    sideways_squared <= side_limit * side_limit
}

fn scene_lighting(kind: SceneKind) -> SceneLighting {
    if kind == SceneKind::Rebma {
        SceneLighting {
            ambient: Vec3::new(0.3, 0.42, 0.46),
            directional: DirectionalLight {
                direction: Vec3::new(-0.3, -1.0, 0.2),
                color: Vec3::new(0.45, 0.75, 0.85),
            },
        }
    } else if kind == SceneKind::Kolvir {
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
        self.palette = None;
        self.synchronize_rebma(scene, state)?;
        visibility(scene, &self.rebma_objects, state.kind == SceneKind::Rebma)?;
        self.rebma_checkpoints.reset(scene)?;
        self.rebma_checkpoints
            .set_visible(scene, state.kind == SceneKind::Rebma)?;
        self.rebma_center
            .set_visible(scene, state.kind == SceneKind::Rebma)?;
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
        self.tir_city
            .set_scene_visible(scene, state.kind == SceneKind::Tir)?;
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
        self.tir_timer.hide(scene)?;
        if let Some(section) = &mut self.section {
            section.synchronize(scene, &state.section)?;
            section.set_visible(scene, primary)?;
        }
        self.synchronize_tir(scene, state, debug)?;
        self.set_debug(scene, state, debug)
    }

    pub fn synchronize_rebma(
        &mut self,
        scene: &mut dyn SceneApi,
        state: &SceneState,
    ) -> Result<(), SceneError> {
        self.rebma_center.synchronize(
            scene,
            state
                .rebma
                .as_ref()
                .is_some_and(crate::rebma_path::PathState::all_veils_passed),
        )?;
        let alert = state
            .rebma
            .as_ref()
            .is_some_and(crate::rebma_path::PathState::outside);
        if alert != self.rebma_path_alert {
            for object in &self.rebma_curved_veils {
                scene.set_object_color(
                    *object,
                    if alert {
                        crate::rebma_path::OUTSIDE_COLOR
                    } else {
                        crate::rebma_level::RESISTANCE_COLOR
                    },
                )?;
            }
            scene.set_object_color(
                self.rebma_path,
                if alert {
                    crate::rebma_path::OUTSIDE_COLOR
                } else {
                    crate::rebma_path::PATH_COLOR
                },
            )?;
            self.rebma_path_alert = alert;
        }
        Ok(())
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
            SceneKind::Rebma => self.rebma_checkpoints.activate(scene, id)?,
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
        visibility(
            scene,
            &self.rebma_outlines,
            enabled && state.kind == SceneKind::Rebma,
        )?;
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
            visibility(scene, &self.kolvir_crumbling_objects, false)?;
            return Ok(());
        };
        for (index, &object) in self.kolvir_crumbling_objects.iter().enumerate() {
            let step = &kolvir_level::crumbling_steps()[index];
            let color = match kolvir.phase(index) {
                StepPhase::Intact => step.color,
                StepPhase::Warning => step.warning_color,
                StepPhase::Collapsing => {
                    // Геометрия остаётся на месте до снятия коллайдера.
                    let progress = kolvir.collapse_progress(index);
                    let pulse = 0.74 + 0.26 * (progress * std::f32::consts::TAU * 2.0).cos();
                    step.warning_color.map(|channel| channel * pulse)
                }
                StepPhase::Broken => {
                    scene.set_object_visible(object, false)?;
                    continue;
                }
            };
            scene.set_object_visible(object, true)?;
            scene.set_object_color(object, color)?;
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
                PaletteKey::Course => (scene_lighting(state.kind), [1.0; 3]),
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

#[cfg(test)]
mod city_tests {
    use bfge::math::Vec3;

    use super::*;

    #[test]
    fn city_hides_distant_blocks_and_reappears_when_camera_turns() {
        let city = tir_level::city_decoration();
        let forward = ViewpointState {
            position: Vec3::new(10.0, 1.0, 0.0),
            direction: -Vec3::X,
            roll: 0.0,
            fov_y: 55.0_f32.to_radians(),
        };
        let visible = city
            .iter()
            .filter(|block| {
                city_block_visible(
                    block.geometry.center,
                    block.geometry.size.length() * 0.5,
                    forward,
                )
            })
            .count();
        let middle = ViewpointState {
            position: Vec3::new(-70.0, 3.0, 0.0),
            ..forward
        };
        let middle_visible = city
            .iter()
            .filter(|block| {
                city_block_visible(
                    block.geometry.center,
                    block.geometry.size.length() * 0.5,
                    middle,
                )
            })
            .count();
        assert!(visible > 0);
        assert!(visible * 3 < city.len() * 2);
        assert!(middle_visible * 3 < city.len() * 2);

        let near_block = StaticBox {
            center: Vec3::new(-40.0, -12.0, -24.0),
            size: Vec3::splat(4.0),
        };
        assert!(city_block_visible(
            near_block.center,
            near_block.size.length() * 0.5,
            forward
        ));
        let turned = ViewpointState {
            position: Vec3::new(-80.0, 1.0, 0.0),
            direction: Vec3::X,
            ..forward
        };
        assert!(city_block_visible(
            near_block.center,
            near_block.size.length() * 0.5,
            turned
        ));
    }
}
