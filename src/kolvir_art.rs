use std::error::Error;
use std::path::Path;

use bfge::math::{Quat, Vec3};
use bfge::{
    Engine, EngineApi, EngineEvent, SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform,
};

use crate::collider_debug;
use crate::kolvir_level::{self, LevelBlock, Surface};
use crate::world::StaticBox;

const STAIR_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-stair.obj");
const ROCK_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-rock.obj");
const TERRACE_MODEL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/kolvir/stone-terrace.obj"
);
const FRAGILE_MODEL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/kolvir/stone-fragile.obj"
);
const BOULDER_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/boulder.obj");
const MOUNTAIN_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/mountain.obj");
const ICE_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/ice.obj");
const GATE_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-gate.obj");
const GOLD_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-gold.obj");
const CLOUD_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/cloud.obj");
const FOG_CYLINDER_MODEL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/kolvir/fog-cylinder.obj"
);
const FOG_SEA_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/fog-sea.obj");
const FLAG_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/flag.obj");

pub struct KolvirArt {
    pub objects: Vec<SceneObjectId>,
    pub outlines: Vec<SceneObjectId>,
    pub crumbling_objects: Vec<SceneObjectId>,
    pub crumbling_nodes: Vec<SceneNodeId>,
    pub rock_nodes: Vec<SceneNodeId>,
}

struct Sources {
    stair: SceneObjectId,
    rock: SceneObjectId,
    terrace: SceneObjectId,
    fragile: SceneObjectId,
    boulder: SceneObjectId,
    mountain: SceneObjectId,
    ice: SceneObjectId,
    gate: SceneObjectId,
    gold: SceneObjectId,
    cloud: SceneObjectId,
    fog_cylinder: SceneObjectId,
    fog_sea: SceneObjectId,
    flag: SceneObjectId,
}

impl Sources {
    fn load(engine: &mut Engine, root: SceneNodeId) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            stair: engine.load_model(Path::new(STAIR_MODEL), root)?,
            rock: engine.load_model(Path::new(ROCK_MODEL), root)?,
            terrace: engine.load_model(Path::new(TERRACE_MODEL), root)?,
            fragile: engine.load_model(Path::new(FRAGILE_MODEL), root)?,
            boulder: engine.load_model(Path::new(BOULDER_MODEL), root)?,
            mountain: engine.load_model(Path::new(MOUNTAIN_MODEL), root)?,
            ice: engine.load_model(Path::new(ICE_MODEL), root)?,
            gate: engine.load_model(Path::new(GATE_MODEL), root)?,
            gold: engine.load_model(Path::new(GOLD_MODEL), root)?,
            cloud: engine.load_model(Path::new(CLOUD_MODEL), root)?,
            fog_cylinder: engine.load_model(Path::new(FOG_CYLINDER_MODEL), root)?,
            fog_sea: engine.load_model(Path::new(FOG_SEA_MODEL), root)?,
            flag: engine.load_model(Path::new(FLAG_MODEL), root)?,
        })
    }

    fn source(&self, surface: Surface) -> SceneObjectId {
        match surface {
            Surface::Stair => self.stair,
            Surface::Rock => self.boulder,
            Surface::Terrace => self.terrace,
            Surface::Ledge => self.rock,
            Surface::Gate => self.gate,
            Surface::Mountain => self.mountain,
        }
    }

    fn all(&self) -> [SceneObjectId; 13] {
        [
            self.stair,
            self.rock,
            self.terrace,
            self.fragile,
            self.boulder,
            self.mountain,
            self.ice,
            self.gate,
            self.gold,
            self.cloud,
            self.fog_cylinder,
            self.fog_sea,
            self.flag,
        ]
    }
}

fn clone_at(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    source: SceneObjectId,
    geometry: StaticBox,
) -> Result<(SceneNodeId, SceneObjectId), SceneError> {
    let node = scene.create_node(root)?;
    scene.set_node_transform(
        node,
        Transform {
            translation: geometry.center,
            scale: geometry.size,
            ..Transform::default()
        },
    )?;
    let object = scene.clone_object(source, node)?;
    Ok((node, object))
}

fn outline(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    cube: SceneObjectId,
    geometry: StaticBox,
    color: [f32; 3],
) -> Result<Vec<SceneObjectId>, SceneError> {
    collider_debug::create_outline(scene, root, cube, geometry.bounds(), color)
}

fn surface_block(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    source: SceneObjectId,
    block: LevelBlock,
) -> Result<SceneObjectId, SceneError> {
    let (_, object) = clone_at(scene, root, source, block.geometry)?;
    let light = 0.86 + (block.geometry.center.y.clamp(0.0, 8.0) / 8.0) * 0.2;
    let tint = [
        (1.0 + (block.color[0] - 0.45) * 0.8) * light,
        (1.0 + (block.color[1] - 0.45) * 0.8) * light,
        (1.0 + (block.color[2] - 0.45) * 0.8) * light,
    ];
    scene.set_object_color(object, tint)?;
    Ok(object)
}

fn add_gate_details(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    let gate = |center, size| StaticBox {
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
    };
    for center in [[-133.0, 13.5, -6.5], [-133.0, 13.5, 6.5]] {
        let (_, object) = clone_at(scene, root, sources.gate, gate(center, [5.0, 12.0, 5.0]))?;
        objects.push(object);
    }
    for z in [-6.5, 6.5] {
        let (_, object) = clone_at(
            scene,
            root,
            sources.gate,
            gate([-133.0, 20.0, z], [5.6, 0.8, 5.6]),
        )?;
        objects.push(object);
    }
    for center in [
        [-131.4, 14.9, 0.0],
        [-131.4, 15.4, 0.0],
        [-131.4, 10.2, -3.5],
        [-131.4, 10.2, 3.5],
    ] {
        let (_, object) = clone_at(scene, root, sources.gold, gate(center, [0.25, 0.35, 8.0]))?;
        objects.push(object);
    }
    let (_, glow) = clone_at(
        scene,
        root,
        sources.gold,
        gate([-136.0, 11.5, 0.0], [0.5, 8.0, 6.0]),
    )?;
    objects.push(glow);
    for z in [-9.0, 9.0] {
        let (_, monolith) = clone_at(
            scene,
            root,
            sources.gate,
            gate([-130.0, 13.5, z], [3.0, 12.0, 3.0]),
        )?;
        objects.push(monolith);
    }
    for (x, y) in [(-126.5, 6.5), (-128.0, 7.0), (-129.5, 7.5)] {
        for z in [-8.0, 8.0] {
            let (_, step) = clone_at(
                scene,
                root,
                sources.terrace,
                gate([x, y, z], [1.8, 0.5, 3.0]),
            )?;
            objects.push(step);
        }
    }
    for z in [-6.5, 6.5] {
        for y in [11.0, 13.5, 16.0] {
            let (_, window) = clone_at(
                scene,
                root,
                sources.gold,
                gate([-130.4, y, z], [0.2, 0.6, 0.5]),
            )?;
            objects.push(window);
        }
    }
    Ok(())
}

fn add_checkpoint_decor(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    for (index, position) in kolvir_level::CHECKPOINT_POSITIONS.iter().enumerate() {
        let z = position.z + 2.3;
        for (offset, size) in [
            (0.25, [1.2, 0.5, 1.2]),
            (0.70, [0.9, 0.4, 0.9]),
            (1.05, [0.6, 0.3, 0.6]),
        ] {
            let geometry = StaticBox {
                center: Vec3::new(position.x, position.y + offset, z),
                size: Vec3::from_array(size),
            };
            let (_, object) = clone_at(scene, root, sources.rock, geometry)?;
            objects.push(object);
        }
        let pedestal = StaticBox {
            center: Vec3::new(position.x, position.y + 0.5, position.z - 2.3),
            size: Vec3::new(0.65, 1.0, 0.65),
        };
        let (_, object) = clone_at(scene, root, sources.gate, pedestal)?;
        objects.push(object);
        let glow = StaticBox {
            center: Vec3::new(position.x, position.y + 1.25, position.z - 2.3),
            size: Vec3::new(0.85, 0.5, 0.85),
        };
        let (_, object) = clone_at(scene, root, sources.gold, glow)?;
        objects.push(object);
        if index % 2 == 0 {
            let pole = StaticBox {
                center: Vec3::new(position.x, position.y + 2.0, z + 0.8),
                size: Vec3::new(0.16, 3.2, 0.16),
            };
            let (_, object) = clone_at(scene, root, sources.gold, pole)?;
            objects.push(object);
            let banner = StaticBox {
                center: Vec3::new(position.x, position.y + 3.1, z + 0.8),
                size: Vec3::new(1.7, 1.1, 0.05),
            };
            let (_, object) = clone_at(scene, root, sources.flag, banner)?;
            objects.push(object);
        }
    }
    Ok(())
}

fn add_ice_caps(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    blocks: &[LevelBlock],
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    for block in blocks {
        match block.surface {
            Surface::Mountain => {
                let size = block.geometry.size;
                for (dx, dy, dz) in [(-0.22, 0.34, 0.10), (0.12, 0.40, -0.14), (0.27, 0.30, 0.18)] {
                    let cap = StaticBox {
                        center: block.geometry.center
                            + Vec3::new(size.x * dx, size.y * dy, size.z * dz),
                        size: Vec3::new(size.x * 0.22, size.y * 0.07, size.z * 0.50),
                    };
                    let (_, object) = clone_at(scene, root, sources.ice, cap)?;
                    objects.push(object);
                }
            }
            Surface::Terrace if block.geometry.size.x > 2.5 && block.geometry.size.z >= 6.0 => {
                let size = block.geometry.size;
                let cap = StaticBox {
                    center: block.geometry.center
                        + Vec3::new(0.0, size.y * 0.5 + 0.10, size.z * 0.5 - 0.45),
                    size: Vec3::new((size.x * 0.30).clamp(1.8, 3.6), 0.24, 0.62),
                };
                let (_, object) = clone_at(scene, root, sources.ice, cap)?;
                objects.push(object);
            }
            _ => {}
        }
    }
    Ok(())
}

fn add_fog(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    // Верх тумана держится ниже всех платформ: он закрывает только низ гор.
    for x in [-20.0_f32, -70.0, -120.0] {
        for (radius, height, center_y) in [(32.0_f32, 40.0_f32, -21.0_f32), (44.0, 48.0, -25.0)] {
            let cylinder = StaticBox {
                center: Vec3::new(x, center_y, 0.0),
                size: Vec3::new(radius * 2.0, height, radius * 2.0),
            };
            let (_, object) = clone_at(scene, root, sources.fog_cylinder, cylinder)?;
            scene.set_object_color(object, [1.8; 3])?;
            objects.push(object);
        }
    }
    for (y, scale) in [
        (-4.0_f32, [320.0, 1.0, 230.0]),
        (-10.0, [300.0, 1.0, 220.0]),
        (-17.0, [260.0, 1.0, 190.0]),
    ] {
        let sea = StaticBox {
            center: Vec3::new(-70.0, y, 0.0),
            size: Vec3::from_array(scale),
        };
        let (_, object) = clone_at(scene, root, sources.fog_sea, sea)?;
        scene.set_object_color(object, [1.8; 3])?;
        objects.push(object);
    }
    Ok(())
}

fn add_clouds(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
    clouds: &mut Vec<(SceneNodeId, Transform, f32)>,
) -> Result<(), SceneError> {
    let mut add = |center: [f32; 3], size: [f32; 3], phase: f32| -> Result<(), SceneError> {
        let geometry = StaticBox {
            center: Vec3::from_array(center),
            size: Vec3::from_array(size),
        };
        let (node, object) = clone_at(scene, root, sources.cloud, geometry)?;
        objects.push(object);
        clouds.push((
            node,
            Transform {
                translation: geometry.center,
                scale: geometry.size,
                ..Transform::default()
            },
            phase,
        ));
        Ok(())
    };
    for (index, x) in [-20.0_f32, -48.0, -76.0, -104.0, -132.0]
        .into_iter()
        .enumerate()
    {
        add([x, -12.0, -30.0], [24.0, 4.0, 10.0], index as f32 * 0.7)?;
        add(
            [x - 8.0, -16.0, 30.0],
            [28.0, 5.0, 12.0],
            index as f32 * 0.9 + 1.0,
        )?;
    }
    add([-70.0, -20.0, -42.0], [50.0, 8.0, 16.0], 2.0)?;
    add([-100.0, -18.0, 44.0], [46.0, 7.0, 14.0], 3.0)?;
    Ok(())
}

fn add_flags(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
    flags: &mut Vec<(SceneNodeId, Transform, f32)>,
) -> Result<(), SceneError> {
    for (index, (z, phase)) in [(-6.5_f32, 0.0_f32), (6.5, 1.7)].into_iter().enumerate() {
        let pole = StaticBox {
            center: Vec3::new(-133.0, 19.2, z),
            size: Vec3::new(0.18, 6.0, 0.18),
        };
        let (_, pole_object) = clone_at(scene, root, sources.gold, pole)?;
        objects.push(pole_object);
        let banner = StaticBox {
            center: Vec3::new(-133.0, 21.0, z),
            size: Vec3::new(3.2, 2.0, 0.06),
        };
        let (node, object) = clone_at(scene, root, sources.flag, banner)?;
        objects.push(object);
        flags.push((
            node,
            Transform {
                translation: banner.center + Vec3::new(1.6, 0.0, 0.0),
                scale: banner.size,
                ..Transform::default()
            },
            phase + index as f32,
        ));
    }
    Ok(())
}

fn add_animations(
    engine: &mut Engine,
    flags: Vec<(SceneNodeId, Transform, f32)>,
    clouds: Vec<(SceneNodeId, Transform, f32)>,
) -> Result<(), Box<dyn Error>> {
    let mut elapsed = 0.0_f32;
    engine.add_event(EngineEvent {
        frame_started: Box::new(move |context, time| {
            elapsed += time.time_since_last_frame;
            for (node, base, phase) in &flags {
                let swing = 0.16 * (elapsed * 1.9 + phase).sin();
                context.scene().set_node_transform(
                    *node,
                    Transform {
                        rotation: Quat::from_rotation_y(swing),
                        ..*base
                    },
                )?;
            }
            for (node, base, phase) in &clouds {
                let drift = Vec3::new(
                    (elapsed * 0.12 + phase).sin() * 5.0,
                    0.0,
                    (elapsed * 0.09 + phase).cos() * 2.0,
                );
                context.scene().set_node_transform(
                    *node,
                    Transform {
                        translation: base.translation + drift,
                        ..*base
                    },
                )?;
            }
            Ok(())
        }),
        frame_ended: Box::new(|_, _| Ok(())),
    })?;
    Ok(())
}

pub fn build(
    engine: &mut Engine,
    root: SceneNodeId,
    cube: SceneObjectId,
) -> Result<KolvirArt, Box<dyn Error>> {
    let sources = Sources::load(engine, root)?;
    let mut art = KolvirArt {
        objects: Vec::new(),
        outlines: Vec::new(),
        crumbling_objects: Vec::new(),
        crumbling_nodes: Vec::new(),
        rock_nodes: Vec::new(),
    };
    let mut flags = Vec::new();
    let mut clouds = Vec::new();

    let level_blocks = kolvir_level::blocks();
    for block in &level_blocks {
        let source = sources.source(block.surface);
        art.objects
            .push(surface_block(engine.scene(), root, source, *block)?);
        art.outlines.extend(outline(
            engine.scene(),
            root,
            cube,
            block.geometry,
            [0.1, 1.0, 0.2],
        )?);
    }

    for step in kolvir_level::crumbling_steps() {
        let (node, object) = clone_at(engine.scene(), root, sources.fragile, step.geometry)?;
        art.crumbling_objects.push(object);
        art.crumbling_nodes.push(node);
        art.outlines.extend(outline(
            engine.scene(),
            root,
            cube,
            step.geometry,
            [0.1, 1.0, 0.2],
        )?);
    }

    for track in kolvir_level::ROCK_TRACKS {
        let geometry = StaticBox {
            center: track.start,
            size: kolvir_level::ROCK_SIZE,
        };
        let (node, object) = clone_at(engine.scene(), root, sources.boulder, geometry)?;
        art.objects.push(object);
        art.rock_nodes.push(node);
        art.outlines.extend(outline(
            engine.scene(),
            root,
            cube,
            geometry,
            [1.0, 0.35, 0.15],
        )?);
    }
    for block in kolvir_level::decorative_blocks() {
        art.objects.push(surface_block(
            engine.scene(),
            root,
            sources.source(block.surface),
            block,
        )?);
    }

    add_ice_caps(
        engine.scene(),
        root,
        &sources,
        &level_blocks,
        &mut art.objects,
    )?;
    add_gate_details(engine.scene(), root, &sources, &mut art.objects)?;
    add_checkpoint_decor(engine.scene(), root, &sources, &mut art.objects)?;
    add_clouds(
        engine.scene(),
        root,
        &sources,
        &mut art.objects,
        &mut clouds,
    )?;
    add_fog(engine.scene(), root, &sources, &mut art.objects)?;
    add_flags(engine.scene(), root, &sources, &mut art.objects, &mut flags)?;

    for source in sources.all() {
        engine.scene().remove_object(source)?;
    }
    add_animations(engine, flags, clouds)?;
    Ok(art)
}
