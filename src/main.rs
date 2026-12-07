mod camera;
mod collider_debug;
mod collision;
mod devtools;
mod exit_scene;
mod input;
mod kolvir;
mod kolvir_art;
mod kolvir_level;
mod menu_scene;
mod pause;
mod rebma_effort;
mod rebma_energy_scene;
mod rebma_level;
mod rebma_path;
mod rebma_path_data;
mod rebma_scene;
mod recovery;
mod reflection;
mod reflection_level;
mod scene_controls;
mod scene_state;
mod scene_visuals;
mod section;
mod section_scene;
mod simulation;
mod skybox;
mod tir;
mod tir_level;
mod tir_timer_scene;
mod world;
mod zone;
mod zone_scene;

use std::error::Error;
use std::path::Path;

use menu_scene::MenuButton;
use scene_state::{SceneKind, SceneState};

use bfge::math::{Quat, Vec3};
use bfge::{
    DirectionalLight, Engine, EngineApi, EngineEvent, KeyCode, SceneApi, SceneError, SceneLighting,
    SceneNodeId, SceneObjectId, Transform, ViewpointState, WindowDescriptor,
};

const CORWIN_MODEL: &str = concat!(env!("OUT_DIR"), "/corwin.obj");
const CORWIN_WEAPONS: &str = concat!(env!("OUT_DIR"), "/corwin-weapons.obj");
const CUBE_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cube.obj");
const CHECKPOINT_RING: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/checkpoint-ring.obj");
const GROUND_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ground.obj");
const TERRACE_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/terrace.obj");
const CHECKPOINT_LIGHT: &str = concat!(env!("OUT_DIR"), "/checkpoint-light.obj");
const TIR_CHECKPOINT_LIGHT: &str = concat!(env!("OUT_DIR"), "/checkpoint-light-tir.obj");
const REBMA_PATH_MODEL: &str = concat!(env!("OUT_DIR"), "/rebma-path.obj");
const MOUSE_SENSITIVITY: f32 = 0.0012;
const HAZARD_HOLD_SECONDS: f32 = 0.15;
const FIRST_CHAPTER: SceneKind = SceneKind::Reflections;

fn build_scene(
    engine: &mut Engine,
    timing_demo: bool,
    start_scene: Option<SceneKind>,
    mut debug_visible: bool,
    mut limiter: devtools::FrameLimiter,
) -> Result<(), Box<dyn Error>> {
    let state = SceneState::new(start_scene.unwrap_or(FIRST_CHAPTER), timing_demo);
    let physics_demo = state.kind == scene_state::SceneKind::Physics;
    let root = engine.scene().root_node();
    let (grounds, ground_model): (&[_], _) = if physics_demo {
        (&[world::GROUND], GROUND_MODEL)
    } else {
        (&[world::LOWER_TERRACE, world::UPPER_TERRACE], TERRACE_MODEL)
    };
    let mut primary_objects = Vec::new();
    for ground in grounds {
        let node = engine.scene().create_node(root)?;
        engine.scene().set_node_transform(
            node,
            Transform {
                translation: Vec3::new(ground.center.x, ground.bounds().max.y, ground.center.z),
                scale: Vec3::new(ground.size.x, 1.0, ground.size.z),
                ..Transform::default()
            },
        )?;
        primary_objects.push(engine.load_model(Path::new(ground_model), node)?);
    }

    let corwin = engine.scene().create_node(root)?;
    engine.scene().set_node_transform(
        corwin,
        Transform {
            translation: state.player.position,
            rotation: Quat::IDENTITY,
            ..Transform::default()
        },
    )?;
    let rest_model = engine.load_model(Path::new(CORWIN_MODEL), corwin)?;
    let mut corwin_model = rest_model;
    let mut walk_poses = Vec::with_capacity(16);
    for frame in 0..16 {
        let path = Path::new(env!("OUT_DIR")).join(format!("corwin-pose-{frame}.obj"));
        let pose = engine.load_model(&path, corwin)?;
        engine.scene().set_object_visible(pose, false)?;
        walk_poses.push(pose);
    }
    let mut jump_poses = [rest_model; 2];
    for (index, pose) in jump_poses.iter_mut().enumerate() {
        let path = Path::new(env!("OUT_DIR")).join(format!("corwin-pose-{}.obj", 16 + index));
        *pose = engine.load_model(&path, corwin)?;
        engine.scene().set_object_visible(*pose, false)?;
    }
    let mut walk_phase = 0.0_f32;
    let mut jump_side = None;
    let corwin_weapons = engine.load_model(Path::new(CORWIN_WEAPONS), corwin)?;

    let cube = engine.load_model(Path::new(CUBE_MODEL), root)?;
    let checkpoint_ring = engine.load_model(Path::new(CHECKPOINT_RING), root)?;
    if !physics_demo {
        primary_objects.extend(exit_scene::add_beacon(engine.scene(), root, cube)?);
    }
    let exit_card = engine.load_model(Path::new(exit_scene::PROMPT_MODEL), root)?;
    let mut exit_prompt = exit_scene::ExitPrompt::new(engine.scene(), exit_card)?;
    let reflection_card =
        engine.load_model(Path::new(exit_scene::REFLECTION_PROMPT_MODEL), root)?;
    let mut reflection_prompt = exit_scene::ExitPrompt::new(engine.scene(), reflection_card)?;

    let primary_kind = if physics_demo {
        scene_state::SceneKind::Physics
    } else {
        scene_state::SceneKind::Course
    };
    let zones = primary_kind.event_zones();
    let zone_visuals = zone_scene::add_to_scene(engine.scene(), root, cube, &zones)?;
    let checkpoint_visuals = if physics_demo {
        None
    } else {
        let light = engine.load_model(Path::new(CHECKPOINT_LIGHT), root)?;
        Some(zone_scene::add_checkpoint_visuals(
            engine.scene(),
            root,
            cube,
            light,
            world::CHECKPOINT_ZONE,
        )?)
    };
    let mut reflection_checkpoint_items = Vec::new();
    for zone in reflection_level::checkpoint_zones() {
        let light = engine.load_model(Path::new(CHECKPOINT_LIGHT), root)?;
        reflection_checkpoint_items.push(zone_scene::add_checkpoint_visuals(
            engine.scene(),
            root,
            cube,
            light,
            zone.bounds,
        )?);
    }
    let reflection_checkpoints = zone_scene::CheckpointGroup::new(reflection_checkpoint_items);
    let mut kolvir_checkpoint_items = Vec::new();
    for zone in kolvir_level::checkpoint_zones() {
        let light = engine.load_model(Path::new(CHECKPOINT_LIGHT), root)?;
        kolvir_checkpoint_items.push(zone_scene::add_checkpoint_visuals(
            engine.scene(),
            root,
            cube,
            light,
            zone.bounds,
        )?);
    }
    let kolvir_checkpoints = zone_scene::CheckpointGroup::new(kolvir_checkpoint_items);
    let mut tir_checkpoints = Vec::new();
    for zone in tir_level::checkpoint_zones() {
        let light = engine.load_model(Path::new(TIR_CHECKPOINT_LIGHT), root)?;
        tir_checkpoints.push(zone_scene::add_ring_checkpoint_visuals(
            engine.scene(),
            root,
            checkpoint_ring,
            light,
            Vec3::new(
                zone.bounds.center().x,
                zone.bounds.min.y,
                zone.bounds.center().z,
            ),
        )?);
    }

    let demo_zone = primary_kind.section_zone();
    let section_visuals = if let Some(bounds) = demo_zone {
        Some(section_scene::add_to_scene(
            engine.scene(),
            root,
            cube,
            bounds,
        )?)
    } else {
        None
    };

    let hazards = primary_kind.hazard_zones();
    let hazard_visuals = zone_scene::add_hazard_visuals(engine.scene(), root, cube, &hazards)?;

    let mut blocks = Vec::new();
    if physics_demo {
        blocks.extend(world::diagnostic_blocks().map(|block| (block, [0.25, 0.25, 0.25])));
    } else {
        blocks.extend(grounds.iter().copied().map(|block| {
            // Куб образует боковые откосы. Верх уже закрыт травяной плоскостью.
            let rock = world::StaticBox {
                center: block.center - Vec3::Y * 0.01,
                ..block
            };
            (rock, [0.26, 0.16, 0.09])
        }));
        blocks.extend(world::ASCENT.map(|block| (block, [0.29, 0.41, 0.44])));
        blocks.extend(world::COURSE_WALLS.map(|block| (block, [0.25, 0.29, 0.31])));
        for ground in grounds {
            let path = world::StaticBox {
                center: Vec3::new(
                    ground.center.x,
                    ground.bounds().max.y + 0.012,
                    ground.center.z,
                ),
                size: Vec3::new(ground.size.x - 0.15, 0.018, 8.0),
            };
            blocks.push((path, [0.45, 0.32, 0.17]));
        }
    }
    for (block, color) in blocks {
        primary_objects.push(add_block(engine.scene(), root, cube, block, color)?);
    }

    let mut primary_outlines = Vec::new();
    let primary_colliders = if physics_demo {
        world::diagnostic_colliders()
    } else {
        world::course_colliders()
    };
    for bounds in &primary_colliders {
        primary_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            *bounds,
            [0.1, 1.0, 0.2],
        )?);
    }
    let player_outline = engine.scene().create_node(root)?;
    let player_outlines = collider_debug::create_outline(
        engine.scene(),
        player_outline,
        cube,
        collision::player_bounds(Vec3::ZERO),
        [1.0, 0.65, 0.05],
    )?;
    engine.scene().set_node_transform(
        player_outline,
        Transform::from_translation(state.player.position),
    )?;
    let mut reflection_objects = exit_scene::add_beacon_at(
        engine.scene(),
        root,
        cube,
        reflection_level::EXIT_CENTER,
        reflection_level::EXIT_RADIUS,
    )?;
    let mut reflection_amber_objects = Vec::new();
    let mut reflection_shadow_objects = Vec::new();
    for block in reflection_level::blocks() {
        let object = add_block(engine.scene(), root, cube, block.geometry, block.color)?;
        match block.affinity {
            reflection::Affinity::Common => reflection_objects.push(object),
            reflection::Affinity::Amber => reflection_amber_objects.push(object),
            reflection::Affinity::Shadow => reflection_shadow_objects.push(object),
        }
    }
    let mut reflection_outlines = Vec::new();
    let mut reflection_amber_outlines = Vec::new();
    let mut reflection_shadow_outlines = Vec::new();
    for block in reflection_level::blocks() {
        let outlines = collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            block.geometry.bounds(),
            [0.1, 1.0, 0.2],
        )?;
        match block.affinity {
            reflection::Affinity::Common => reflection_outlines.extend(outlines),
            reflection::Affinity::Amber => reflection_amber_outlines.extend(outlines),
            reflection::Affinity::Shadow => reflection_shadow_outlines.extend(outlines),
        }
    }
    let mut demo_objects = Vec::new();
    let mut demo_amber_objects = Vec::new();
    let mut demo_shadow_objects = Vec::new();
    let mut demo_outlines = Vec::new();
    let mut demo_amber_outlines = Vec::new();
    let mut demo_shadow_outlines = Vec::new();
    for block in world::demo_blocks() {
        let object = add_block(engine.scene(), root, cube, block.geometry, block.color)?;
        let item = scene_visuals::PaletteObject {
            object,
            base_color: block.color,
        };
        match block.affinity {
            reflection::Affinity::Common => demo_objects.push(item),
            reflection::Affinity::Amber => demo_amber_objects.push(item),
            reflection::Affinity::Shadow => demo_shadow_objects.push(item),
        }
    }
    for block in world::demo_solid_blocks() {
        let outlines = collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            block.geometry.bounds(),
            [0.1, 1.0, 0.2],
        )?;
        match block.affinity {
            reflection::Affinity::Common => demo_outlines.extend(outlines),
            reflection::Affinity::Amber => demo_amber_outlines.extend(outlines),
            reflection::Affinity::Shadow => demo_shadow_outlines.extend(outlines),
        }
    }
    let art = kolvir_art::build(engine, root, cube)?;
    let mut kolvir_objects = art.objects;
    let kolvir_crumbling_objects = art.crumbling_objects;
    let kolvir_rock_nodes = art.rock_nodes;
    let kolvir_outlines = art.outlines;
    let mut tir_objects = Vec::new();
    let mut tir_outlines = Vec::new();
    for block in tir_level::blocks() {
        tir_objects.push(add_block(
            engine.scene(),
            root,
            cube,
            block.geometry,
            block.color,
        )?);
        tir_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            block.geometry.bounds(),
            [0.1, 1.0, 0.2],
        )?);
    }
    for block in tir_level::decoration() {
        tir_objects.push(add_block(
            engine.scene(),
            root,
            cube,
            block.geometry,
            block.color,
        )?);
    }
    let mut tir_city_objects = Vec::new();
    for block in tir_level::city_decoration() {
        let object = add_block(engine.scene(), root, cube, block.geometry, block.color)?;
        tir_city_objects.push((object, block.geometry));
    }
    let tir_moving_node = engine.scene().create_node(root)?;
    engine.scene().set_node_transform(
        tir_moving_node,
        Transform {
            translation: tir_level::MOVING_START.center,
            scale: tir_level::MOVING_START.size,
            ..Transform::default()
        },
    )?;
    let tir_moving_object = engine.scene().clone_object(cube, tir_moving_node)?;
    engine
        .scene()
        .set_object_color(tir_moving_object, tir_level::MOVING_COLOR)?;
    tir_objects.push(tir_moving_object);
    let tir_lift_node = engine.scene().create_node(root)?;
    engine.scene().set_node_transform(
        tir_lift_node,
        Transform {
            translation: tir_level::LIFT_START.center,
            scale: tir_level::LIFT_START.size,
            ..Transform::default()
        },
    )?;
    let tir_lift_object = engine.scene().clone_object(cube, tir_lift_node)?;
    engine
        .scene()
        .set_object_color(tir_lift_object, tir_level::LIFT_COLOR)?;
    tir_objects.push(tir_lift_object);
    let mut tir_phase_objects = Vec::new();
    let mut tir_phase_edge_objects = Vec::new();
    let mut tir_phase_outlines = Vec::new();
    for bridge in tir_level::PHASE_BRIDGES {
        tir_phase_objects.push(add_block(
            engine.scene(),
            root,
            cube,
            bridge,
            tir_level::PHASE_COLOR,
        )?);
        let mut edges = Vec::new();
        for edge in tir_level::phase_edges(bridge) {
            edges.push(add_block(
                engine.scene(),
                root,
                cube,
                edge,
                tir_level::EDGE_COLOR,
            )?);
        }
        tir_phase_edge_objects.push(edges);
        tir_phase_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            bridge.bounds(),
            [0.1, 1.0, 0.2],
        )?);
    }
    let mut tir_touch_objects = Vec::new();
    let mut tir_touch_edges = Vec::new();
    let mut tir_touch_outlines = Vec::new();
    for platform in tir_level::TOUCH_PLATFORMS {
        tir_touch_objects.push(add_block(
            engine.scene(),
            root,
            cube,
            platform,
            tir_level::TOUCH_COLOR,
        )?);
        let mut edges = Vec::new();
        for edge in tir_level::phase_edges(platform) {
            edges.push(add_block(
                engine.scene(),
                root,
                cube,
                edge,
                tir_level::TOUCH_COLOR,
            )?);
        }
        tir_touch_edges.push(edges);
        tir_touch_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            platform.bounds(),
            [0.1, 1.0, 0.2],
        )?);
    }
    let mut tir_gallery_objects = Vec::new();
    let mut tir_gallery_edges = Vec::new();
    let mut tir_gallery_outlines = Vec::new();
    for platform in tir_level::DAWN_GALLERY {
        tir_gallery_objects.push(add_block(
            engine.scene(),
            root,
            cube,
            platform,
            tir_level::DAWN_COLOR,
        )?);
        let mut edges = Vec::new();
        for edge in tir_level::phase_edges(platform) {
            edges.push(add_block(
                engine.scene(),
                root,
                cube,
                edge,
                tir_level::DAWN_COLOR,
            )?);
        }
        tir_gallery_edges.push(edges);
        tir_gallery_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            platform.bounds(),
            [0.1, 1.0, 0.2],
        )?);
    }
    tir_objects.extend(exit_scene::add_beacon_at(
        engine.scene(),
        root,
        cube,
        tir_level::EXIT_CENTER,
        tir_level::EXIT_RADIUS,
    )?);
    let tir_timer = tir_timer_scene::TirTimerVisuals::new(engine.scene(), root, cube)?;
    kolvir_objects.extend(exit_scene::add_beacon_at(
        engine.scene(),
        root,
        cube,
        kolvir_level::EXIT_CENTER,
        kolvir_level::EXIT_RADIUS,
    )?);
    let mut rebma_objects = vec![engine.load_model(Path::new(REBMA_PATH_MODEL), root)?];
    engine
        .scene()
        .set_object_color(rebma_objects[0], rebma_path::PATH_COLOR)?;
    for (index, block) in rebma_level::solids().into_iter().enumerate() {
        let color = if index == 0 {
            rebma_level::FLOOR_COLOR
        } else {
            rebma_level::STONE_COLOR
        };
        rebma_objects.push(add_block(engine.scene(), root, cube, block, color)?);
    }
    for (block, color) in rebma_level::decoration() {
        rebma_objects.push(add_block(engine.scene(), root, cube, block, color)?);
    }
    let mut rebma_curved_veils = Vec::new();
    for model in [
        concat!(env!("OUT_DIR"), "/rebma-second-veil.obj"),
        concat!(env!("OUT_DIR"), "/rebma-third-veil.obj"),
    ] {
        let object = engine.load_model(Path::new(model), root)?;
        engine
            .scene()
            .set_object_color(object, rebma_level::RESISTANCE_COLOR)?;
        rebma_objects.push(object);
        rebma_curved_veils.push(object);
    }
    let veil = engine.load_model(
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/rebma-veil.obj"
        )),
        root,
    )?;
    for gate in rebma_level::veil_gates() {
        let frame = engine.scene().create_node(root)?;
        engine.scene().set_node_transform(
            frame,
            Transform {
                translation: gate.position,
                rotation: Quat::from_rotation_y((-gate.direction.z).atan2(gate.direction.x)),
                ..Transform::default()
            },
        )?;
        for z in [-gate.half_width - 0.15, gate.half_width + 0.15] {
            rebma_objects.push(add_block(
                engine.scene(),
                frame,
                cube,
                world::StaticBox {
                    center: Vec3::new(0.0, rebma_level::VEIL_HEIGHT * 0.5, z),
                    size: Vec3::new(0.12, rebma_level::VEIL_HEIGHT, 0.12),
                },
                [1.25, 0.6, 0.12],
            )?);
        }
        rebma_objects.push(add_block(
            engine.scene(),
            frame,
            cube,
            world::StaticBox {
                center: Vec3::Y * rebma_level::VEIL_HEIGHT,
                size: Vec3::new(0.12, 0.08, gate.half_width * 2.0 + 0.42),
            },
            [1.25, 0.6, 0.12],
        )?);
        let node = engine.scene().create_node(frame)?;
        engine.scene().set_node_transform(
            node,
            Transform {
                translation: Vec3::Y * rebma_level::VEIL_HEIGHT * 0.5,
                scale: Vec3::new(1.0, rebma_level::VEIL_HEIGHT, gate.half_width * 2.0),
                ..Transform::default()
            },
        )?;
        let object = engine.scene().clone_object(veil, node)?;
        engine.scene().set_object_color(object, [1.0, 0.65, 0.2])?;
        rebma_objects.push(object);
    }
    engine.scene().remove_object(veil)?;
    let mut rebma_checkpoint_items = Vec::new();
    for zone in rebma_level::checkpoint_zones() {
        let light = engine.load_model(Path::new(CHECKPOINT_LIGHT), root)?;
        let position = Vec3::new(zone.bounds.center().x, 0.0, zone.bounds.center().z);
        rebma_checkpoint_items.push(zone_scene::add_ring_checkpoint_visuals(
            engine.scene(),
            root,
            checkpoint_ring,
            light,
            position + Vec3::Y * 0.04,
        )?);
    }
    let rebma_checkpoints = zone_scene::CheckpointGroup::new(rebma_checkpoint_items);
    let light = engine.load_model(Path::new(CHECKPOINT_LIGHT), root)?;
    let rebma_center =
        rebma_scene::CenterVisuals::new(engine.scene(), root, checkpoint_ring, light)?;
    let mut rebma_outlines = Vec::new();
    for bounds in rebma_level::colliders() {
        rebma_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            bounds,
            [0.1, 1.0, 0.2],
        )?);
    }
    for zone in rebma_level::checkpoint_zones() {
        rebma_outlines.extend(collider_debug::create_outline(
            engine.scene(),
            root,
            cube,
            zone.bounds,
            [1.0, 0.7, 0.1],
        )?);
    }
    let mut visuals = scene_visuals::SceneVisuals {
        rebma_path: rebma_objects[0],
        rebma_curved_veils,
        rebma_path_alert: false,
        rebma_objects,
        rebma_outlines,
        rebma_checkpoints,
        rebma_center,
        primary_objects,
        reflection_objects,
        reflection_amber_objects,
        reflection_shadow_objects,
        demo_objects,
        demo_amber_objects,
        demo_shadow_objects,
        kolvir_objects,
        kolvir_crumbling_objects,
        kolvir_rock_nodes,
        tir_objects,
        tir_city: scene_visuals::CityVisuals::new(tir_city_objects),
        tir_moving_node,
        tir_lift_node,
        tir_phase_objects,
        tir_phase_edge_objects,
        tir_touch_objects,
        tir_touch_edges,
        tir_gallery_objects,
        tir_gallery_edges,
        primary_outlines,
        reflection_outlines,
        reflection_amber_outlines,
        reflection_shadow_outlines,
        demo_outlines,
        demo_amber_outlines,
        demo_shadow_outlines,
        kolvir_outlines,
        tir_outlines,
        tir_phase_outlines,
        tir_touch_outlines,
        tir_gallery_outlines,
        player_outlines,
        zones: zone_visuals,
        hazards: hazard_visuals,
        checkpoint: checkpoint_visuals,
        reflection_checkpoints,
        kolvir_checkpoints,
        tir_checkpoints,
        tir_timer,
        section: section_visuals,
        palette: None,
    };
    visuals.activate(
        engine.scene(),
        &state,
        debug_visible && start_scene.is_some(),
    )?;
    let energy_panel = engine.load_model(Path::new(rebma_energy_scene::PANEL_MODEL), root)?;
    let energy_hud = rebma_energy_scene::EnergyHud::new(engine.scene(), energy_panel, cube)?;
    let mut pause_overlay = menu_scene::MenuOverlay::load(engine, menu_scene::PAUSE_CARDS)?;
    let mut title_overlay = menu_scene::MenuOverlay::load(engine, menu_scene::TITLE_CARDS)?;
    engine.scene().remove_object(checkpoint_ring)?;
    engine.scene().remove_object(cube)?;

    let mut viewpoint = ViewpointState {
        position: Vec3::ZERO,
        direction: state.initial_direction,
        roll: 0.0,
        fov_y: 55.0_f32.to_radians(),
    };
    let camera_shows_corwin = state.follow_camera.place(
        &mut viewpoint,
        state.start_position,
        state.initial_direction,
        &state.colliders,
    );
    let mut corwin_visible = start_scene.is_some() && camera_shows_corwin;
    engine
        .scene()
        .set_object_visible(corwin_model, corwin_visible)?;
    engine
        .scene()
        .set_object_visible(corwin_weapons, corwin_visible)?;
    engine.scene().set_viewpoint(viewpoint)?;
    let mut denied_visible = false;

    let mut scene_controls = scene_controls::SceneControls::new(state.kind);
    let mut skybox = skybox::add_to_scene(engine)?;
    skybox.synchronize(engine.scene(), state.kind, 0.0)?;
    let mut kolvir_stats = devtools::KolvirFrameStats::from_env()?;
    // Главное меню использует вступительную тропу как фон без активной игровой сессии.
    let mut session = start_scene.map(|_| state);
    engine.add_event(EngineEvent {
        frame_started: Box::new(move |context, time| {
            let focused = context.input().is_focused();
            let escape_held = context.input().is_key_pressed(KeyCode::Escape);
            let exit_held = context.input().is_key_pressed(KeyCode::KeyE);
            let reflection_held = context.input().is_key_pressed(KeyCode::KeyQ);
            let current = session.as_ref().map_or(FIRST_CHAPTER, |state| state.kind);
            let developer_request = scene_controls.request(
                current, focused, context.input().is_key_pressed(KeyCode::F5),
                context.input().is_key_pressed(KeyCode::F6),
            );
            let mut steps = None;
            let mut return_to_title = false;
            let request = if let Some(state) = &mut session {
                let exit_request = state.exit_request(focused && !escape_held && !state.pause.is_paused(), exit_held);
                let request = developer_request.or(exit_request);
                if request.is_none() {
                    let was_paused = state.pause.is_paused();
                    steps = state.pause.frame_steps(&mut state.clock, time.time_since_last_frame, focused, escape_held);
                    match pause_overlay.interact(context, state.pause.is_paused())? {
                        Some(MenuButton::Primary) => return_to_title = true,
                        Some(MenuButton::Exit) => {
                            context.request_exit();
                            return Ok(());
                        }
                        None => {}
                    }
                    if was_paused && !state.pause.is_paused() && state.player.grounded {
                        // Отпущенное на паузе направление не должно оставлять инерцию на земле.
                        state.player.horizontal_velocity = Vec3::ZERO;
                    }
                }
                request
            } else {
                match title_overlay.interact(context, true)? {
                    Some(MenuButton::Primary) => Some(FIRST_CHAPTER),
                    Some(MenuButton::Exit) => {
                        context.request_exit();
                        return Ok(());
                    }
                    None => return Ok(()),
                }
            };
            if let Some(stats) = &mut kolvir_stats {
                stats.record(
                    request.is_none() && !return_to_title && current == SceneKind::Kolvir,
                    time.time_since_last_frame,
                );
            }
            if request.is_some() || return_to_title {
                let mut state = SceneState::new(request.unwrap_or(FIRST_CHAPTER), timing_demo);
                state.exit_request(false, exit_held);
                state.effort_input(false, exit_held);
                state.jump_input.pause(context.input().is_key_pressed(KeyCode::Space));
                state.return_input.pause(context.input().is_key_pressed(KeyCode::KeyR));
                state.debug_pressed = context.input().is_key_pressed(KeyCode::F3);
                state.reflection_request(false, reflection_held);
                visuals.activate(context.scene(), &state, debug_visible && !return_to_title)?;
                skybox.synchronize(
                    context.scene(),
                    state.kind,
                    0.0,
                )?;
                energy_hud.hide(context.scene())?;
                pause_overlay.hide(context.scene())?;
                title_overlay.hide(context.scene())?;
                exit_prompt.synchronize(context.scene(), false)?;
                if denied_visible {
                    context.scene().reset_object_color(corwin_model)?;
                    context.scene().reset_object_color(corwin_weapons)?;
                    denied_visible = false;
                }
                reflection_prompt.synchronize(context.scene(), false)?;
                context.scene().set_node_transform(corwin, Transform {
                    translation: state.player.position, rotation: state.player.rotation, ..Transform::default()
                })?;
                context.scene().set_node_transform(player_outline, Transform::from_translation(state.player.position))?;
                let mut viewpoint = context.scene().viewpoint();
                context.scene().set_object_visible(corwin_model, false)?;
                corwin_model = rest_model;
                walk_phase = 0.0;
                jump_side = None;
                context.scene().reset_object_color(corwin_model)?;
                let camera_shows_corwin = state.follow_camera.place(&mut viewpoint, state.player.position, state.initial_direction, &state.colliders);
                corwin_visible = !return_to_title && camera_shows_corwin;
                context.scene().set_object_visible(corwin_model, corwin_visible)?;
                context.scene().set_object_visible(corwin_weapons, corwin_visible)?;
                context.scene().set_viewpoint(viewpoint)?;
                skybox.follow(context.scene(), viewpoint.position)?;
                visuals.tir_city.synchronize(
                    context.scene(),
                    state.kind == scene_state::SceneKind::Tir,
                    viewpoint,
                )?;
                session = request.map(|_| state);
                if return_to_title {
                    title_overlay.interact(context, true)?;
                }
                return Ok(());
            }
            let Some(state) = &mut session else {
                return Ok(());
            };
            let input = context.input();
            let Some(steps) = steps else {
                state.effort_input(false, exit_held);
                state.jump_input.pause(input.is_key_pressed(KeyCode::Space));
                state.return_input.pause(input.is_key_pressed(KeyCode::KeyR));
                state.reflection_request(false, reflection_held);
                state.debug_pressed = input.is_key_pressed(KeyCode::F3);
                energy_hud.hide(context.scene())?;
                exit_prompt.synchronize(context.scene(), focused && !state.pause.is_paused() && state.exit_available())?;
                reflection_prompt.synchronize(context.scene(), false)?;
                return Ok(());
            };
            state.effort_input(true, exit_held);
            let space_held = input.is_key_pressed(KeyCode::Space);
            state.jump_input.sample(!state.timing_demo && space_held);
            let return_held = input.is_key_pressed(KeyCode::KeyR);
            state.return_input.sample(!state.timing_demo && return_held);
            let reflection_changed = state.reflection_request(true, reflection_held).is_some();
            let pressed = input.is_key_pressed(KeyCode::F3);
            let toggle_debug = pressed && !state.debug_pressed;
            state.debug_pressed = pressed;

            let (dx, dy) = if state.timing_demo { (0.0, 0.0) } else { input.mouse_delta() };
            state.pitch = state.kind.camera_mode().clamp_pitch(state.pitch - dy as f32 * MOUSE_SENSITIVITY);
            state.yaw += dx as f32 * MOUSE_SENSITIVITY;

            let (yaw_sin, yaw_cos) = state.yaw.sin_cos();

            let forward = Vec3::new(yaw_sin, 0.0, -yaw_cos);
            let right = Vec3::new(yaw_cos, 0.0, yaw_sin);

            let mut movement = Vec3::ZERO;
            if input.is_key_pressed(KeyCode::KeyW) {
                movement += forward;
            }
            if input.is_key_pressed(KeyCode::KeyS) {
                movement -= forward;
            }
            if input.is_key_pressed(KeyCode::KeyD) {
                movement += right;
            }
            if input.is_key_pressed(KeyCode::KeyA) {
                movement -= right;
            }
            let precise = !state.timing_demo
                && (input.is_key_pressed(KeyCode::ShiftLeft)
                    || input.is_key_pressed(KeyCode::ShiftRight));
            let speed_mode = if precise {
                simulation::SpeedMode::Precise
            } else {
                simulation::SpeedMode::Normal
            };
            if reflection_changed {
                visuals.synchronize_reflection(context.scene(), state, debug_visible)?;
            }

            const DEMO_STEPS: usize = 120;
            if state.timing_demo {
                movement = state.initial_direction;
                if state.demo_steps < DEMO_STEPS {
                    state.demo_frames += 1;
                    state.demo_elapsed += f64::from(time.time_since_last_frame);
                }
            }
            let mut zone_events = Vec::new();
            let mut activated_checkpoint = None;
            let mut restore_requested = state.return_input.take();
            if !restore_requested && state.hazard_hold > 0.0 {
                state.hazard_hold = (state.hazard_hold - time.time_since_last_frame).max(0.0);
                restore_requested = state.hazard_hold == 0.0;
            } else if !restore_requested {
                for _ in 0..steps {
                    if state.timing_demo && state.demo_steps == DEMO_STEPS {
                        break;
                    }
                    state.tick_reflection_signal(simulation::FixedClock::STEP as f32);
                    if state.tir.as_ref().is_none_or(|tir| !tir.completion_showing()) {
                        let jumped = state.fixed_update_player(movement, speed_mode, simulation::FixedClock::STEP as f32);
                        if jumped {
                            // На кадрах 5–12 цикла Walk_Loop правая стопа впереди.
                            let last_walk_frame = (walk_phase * walk_poses.len() as f32) as usize;
                            jump_side = Some(usize::from((5..13).contains(&last_walk_frame)));
                        }
                        if state.player.grounded {
                            jump_side = None;
                        }
                    } else {
                        state.jump_input.take();
                    }
                    if state.tick_rebma(simulation::FixedClock::STEP as f32) { restore_requested = true; break; }
                    if state
                        .tick_kolvir(simulation::FixedClock::STEP as f32)
                        .rock_hit
                    {
                        restore_requested = true;
                        break;
                    }
                    if state.tick_tir(simulation::FixedClock::STEP as f32) {
                        restore_requested = true;
                        break;
                    }
                    let player_bounds = collision::player_bounds(state.player.position);
                    let hazard_contact =
                        state.hazard_set.update(state.player.position).into_iter().find_map(|event| {
                            match event {
                                zone::ZoneEvent::Entered(id) | zone::ZoneEvent::Stayed(id) => {
                                    Some(id)
                                }
                                _ => None,
                            }
                        });
                    if state.player.is_below_fall_limit()
                        || (state.kind == scene_state::SceneKind::Tir
                            && tir_level::fell_below_scene(state.player.position))
                    {
                        restore_requested = true;
                        break;
                    }
                    if let Some(id) = hazard_contact {
                        state.hazard_hold = HAZARD_HOLD_SECONDS;
                        state.hazard_alert = Some(id);
                        visuals.hazards.set_alert(context.scene(), id, true)?;
                        state.clock.clear_time();
                        state.jump_input.pause(space_held);
                        break;
                    }
                    let events = state.checkpoint_events(player_bounds.center());
                    for event in events {
                        if let zone::ZoneEvent::Triggered(id) = event
                            && state.activate_checkpoint(id)
                        {
                            activated_checkpoint = Some(id);
                        }
                    }
                    state.section.update(player_bounds.center());
                    zone_events.extend(state.zone_set.update(player_bounds.center()));
                    if state.timing_demo {
                        state.demo_steps += 1;
                        if state.demo_steps == DEMO_STEPS {
                            println!(
                                "Прогон: 120 шагов, 2 с симуляции, {:.3} м; {:.2} с активных кадров, {:.1} FPS",
                                state.player.position.distance(state.start_position),
                                state.demo_elapsed,
                                f64::from(state.demo_frames) / state.demo_elapsed,
                            );
                        }
                    }
                }
            }
            if restore_requested {
                jump_side = None;
                walk_phase = 0.0;
                let pose = state.restore_player();
                visuals.synchronize_reflection(context.scene(), state, debug_visible)?;
                state.yaw = pose.yaw;
                state.pitch = pose.pitch;
                state.follow_camera = camera::FollowCamera::new(state.player.position).with_mode(state.kind.camera_mode());
                state.clock.clear_time();
                state.jump_input.pause(space_held);
                state.return_input.pause(return_held);
                state.hazard_hold = 0.0;
                if let Some(id) = state.hazard_alert.take() {
                    visuals.hazards.set_alert(context.scene(), id, false)?;
                }
                let player_center = collision::player_bounds(state.player.position).center();
                state.zone_set.reset_at(player_center);
                state.hazard_set.reset_at(state.player.position);
                zone_events.clear();
                visuals.zones.synchronize(context.scene(), &state.zone_set)?;
            }
            visuals.synchronize_rebma(context.scene(), state)?;
            visuals.synchronize_kolvir(context.scene(), state)?;
            visuals.synchronize_tir(context.scene(), state, debug_visible)?;
            if let Some(visuals) = &mut visuals.section {
                visuals.synchronize(context.scene(), &state.section)?;
            }
            visuals.zones.apply(context.scene(), &zone_events)?;
            if let Some(id) = activated_checkpoint {
                visuals.activate_checkpoint(context.scene(), state.kind, id)?;
            }
            let denied = state.reflection_signal();
            let speed = state.player.horizontal_velocity.length();
            let next_pose = if let Some(side) = jump_side {
                jump_poses[side]
            } else if state.player.grounded && speed > 0.1 {
                walk_phase = (walk_phase + time.time_since_last_frame * (speed / 2.4).clamp(0.25, 2.0) / (4.0 / 3.0)).fract();
                walk_poses[(walk_phase * walk_poses.len() as f32) as usize]
            } else {
                if state.player.grounded {
                    walk_phase = 0.0;
                }
                rest_model
            };
            let pose_changed = next_pose != corwin_model;
            if pose_changed {
                context.scene().set_object_visible(corwin_model, false)?;
                corwin_model = next_pose;
                context.scene().set_object_visible(corwin_model, corwin_visible)?;
            }
            if denied != denied_visible || pose_changed {
                if denied {
                    context.scene().set_object_color(corwin_model, [1.5, 0.08, 0.04])?;
                    context.scene().set_object_color(corwin_weapons, [1.5, 0.08, 0.04])?;
                } else {
                    context.scene().reset_object_color(corwin_model)?;
                    context.scene().reset_object_color(corwin_weapons)?;
                }
                denied_visible = denied;
            }
            if toggle_debug {
                debug_visible = !debug_visible;
                visuals.set_debug(context.scene(), state, debug_visible)?;
                visuals.synchronize_tir(context.scene(), state, debug_visible)?;
            }
            context.scene().set_node_transform(
                corwin,
                Transform {
                    translation: state.player.position,
                    rotation: state.player.rotation,
                    ..Transform::default()
                },
            )?;

            if debug_visible {
                context.scene().set_node_transform(
                    player_outline, Transform::from_translation(state.player.position),
                )?;
            }
            let mut viewpoint = context.scene().viewpoint();
            // После возврата используем восстановленный ракурс уже в этом кадре.
            let (yaw_sin, yaw_cos) = state.yaw.sin_cos();
            let (pitch_sin, pitch_cos) = state.pitch.sin_cos();
            let direction = Vec3::new(yaw_sin * pitch_cos, pitch_sin, -yaw_cos * pitch_cos);
            state.follow_camera.update_height(state.player.position, time.time_since_last_frame);
            let visible = state.follow_camera.place(&mut viewpoint, state.player.position, direction, &state.colliders);
            if visible != corwin_visible {
                context.scene().set_object_visible(corwin_model, visible)?;
                context.scene().set_object_visible(corwin_weapons, visible)?;
                corwin_visible = visible;
            }
            context.scene().set_viewpoint(viewpoint)?;
            skybox.follow(context.scene(), viewpoint.position)?;
            visuals.tir_city.synchronize(
                context.scene(),
                state.kind == scene_state::SceneKind::Tir,
                viewpoint,
            )?;
            let window_size = context.window_size();
            let energy_reading = if state.exit_available() { None } else { state.rebma.as_ref().and_then(rebma_path::PathState::energy_reading) };
            energy_hud.synchronize(context.scene(), &viewpoint, window_size, energy_reading)?;
            visuals.tir_timer.synchronize(
                context.scene(),
                &viewpoint,
                state.tir.as_ref().and_then(|tir| tir.timer_remaining()),
            )?;
            let moonlit_city = state.kind == scene_state::SceneKind::Tir;
            let dawn = state
                .tir
                .as_ref()
                .map_or(0.0, |tir| tir.dawn_progress(state.player.position));
            skybox.synchronize(context.scene(), state.kind, dawn)?;
            let lighting = if moonlit_city {
                SceneLighting {
                    ambient: Vec3::new(0.36, 0.39, 0.51)
                        + Vec3::new(0.12, 0.04, -0.06) * dawn,
                    directional: DirectionalLight {
                        direction: Vec3::new(-0.5, -1.0, -0.7),
                        color: Vec3::new(0.55, 0.66, 0.85)
                            + Vec3::new(0.37, 0.08, -0.30) * dawn,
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
            };
            if state.reflection().is_none()
                && !matches!(state.kind, scene_state::SceneKind::Kolvir | scene_state::SceneKind::Rebma)
            {
                context.scene().set_lighting(lighting)?;
            }
            exit_prompt.synchronize(context.scene(), state.exit_available())?;
            reflection_prompt.synchronize(
                context.scene(),
                state.reflection().is_some() && !state.exit_available(),
            )?;
            Ok(())
        }),
        frame_ended: Box::new(move |_, _| {
            limiter.wait();
            Ok(())
        }),
    })?;
    Ok(())
}

fn add_block(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    cube: SceneObjectId,
    block: world::StaticBox,
    color: [f32; 3],
) -> Result<SceneObjectId, SceneError> {
    let node = scene.create_node(root)?;
    scene.set_node_transform(
        node,
        Transform {
            translation: block.center,
            scale: block.size,
            ..Transform::default()
        },
    )?;
    let object = scene.clone_object(cube, node)?;
    scene.set_object_color(object, color)?;
    Ok(object)
}

fn main() -> Result<(), Box<dyn Error>> {
    let limiter = devtools::FrameLimiter::from_env()?;
    let timing_demo = devtools::timing_demo_enabled()?;
    let debug_visible = devtools::collider_debug_enabled()?;
    let physics_demo = devtools::physics_demo_enabled()? || timing_demo;
    let start_scene = devtools::start_scene(physics_demo)?;
    let mut engine = Engine::new();
    engine.initialize(WindowDescriptor::new("Корвин: Путь к Амберу", 1280, 720))?;
    let result = engine
        .hide_cursor()
        .map_err(Into::into)
        .and_then(|()| {
            build_scene(
                &mut engine,
                timing_demo,
                start_scene,
                debug_visible,
                limiter,
            )
        })
        .and_then(|()| engine.run().map_err(Into::into));
    let shutdown = engine.shutdown();
    result?;
    shutdown?;
    Ok(())
}
