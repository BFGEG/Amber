use std::error::Error;
use std::path::Path;

use bfge::math::{Quat, Vec3};
use bfge::{
    Engine, EngineApi, EngineEvent, SceneApi, SceneError, SceneNodeId, SceneObjectId, Transform,
};

use crate::collider_debug;
use crate::kolvir_level::{self, LevelBlock, Surface};
use crate::world::StaticBox;

const STAIR_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/stairs.obj");
const LEDGE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/ledge.obj");
const TERRACE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/landing.obj");
const FRAGILE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/fractured.obj");
const BOULDER_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/rolling-rock.obj");
const RUBBLE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/rubble.obj");
const CAIRN_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/cairn.obj");
const BRAZIER_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/brazier.obj");
const ARCH_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/trail-arch.obj");
const CASTLE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/amber-castle.obj");
const RIDGE_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/mountain-ridge.obj");
const TERRACED_PEAK_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/mountain-terrace.obj");
const CRAG_MODEL: &str = concat!(env!("OUT_DIR"), "/kolvir/mountain-crag.obj");
const GATE_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-gate.obj");
const GOLD_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/stone-gold.obj");
const FOG_DISK_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/fog-disk.obj");
const FLAG_MODEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/kolvir/flag.obj");
const FOG_SEA_Y: f32 = -4.5;
// В модели градиент начинается с 15% высоты, считая от y = -0.5.
const MOUNTAIN_FOG_START: f32 = 0.15;

pub struct KolvirArt {
    pub objects: Vec<SceneObjectId>,
    pub outlines: Vec<SceneObjectId>,
    pub crumbling_objects: Vec<SceneObjectId>,
    pub rock_nodes: Vec<SceneNodeId>,
}

struct Sources {
    stair: SceneObjectId,
    ledge: SceneObjectId,
    terrace: SceneObjectId,
    fragile: SceneObjectId,
    boulder: SceneObjectId,
    rubble: SceneObjectId,
    cairn: SceneObjectId,
    brazier: SceneObjectId,
    arch: SceneObjectId,
    castle: SceneObjectId,
    ridge: SceneObjectId,
    terraced_peak: SceneObjectId,
    crag: SceneObjectId,
    gate: SceneObjectId,
    gold: SceneObjectId,
    fog_disk: SceneObjectId,
    flag: SceneObjectId,
}

impl Sources {
    fn load(engine: &mut Engine, root: SceneNodeId) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            stair: engine.load_model(Path::new(STAIR_MODEL), root)?,
            ledge: engine.load_model(Path::new(LEDGE_MODEL), root)?,
            terrace: engine.load_model(Path::new(TERRACE_MODEL), root)?,
            fragile: engine.load_model(Path::new(FRAGILE_MODEL), root)?,
            boulder: engine.load_model(Path::new(BOULDER_MODEL), root)?,
            rubble: engine.load_model(Path::new(RUBBLE_MODEL), root)?,
            cairn: engine.load_model(Path::new(CAIRN_MODEL), root)?,
            brazier: engine.load_model(Path::new(BRAZIER_MODEL), root)?,
            arch: engine.load_model(Path::new(ARCH_MODEL), root)?,
            castle: engine.load_model(Path::new(CASTLE_MODEL), root)?,
            ridge: engine.load_model(Path::new(RIDGE_MODEL), root)?,
            terraced_peak: engine.load_model(Path::new(TERRACED_PEAK_MODEL), root)?,
            crag: engine.load_model(Path::new(CRAG_MODEL), root)?,
            gate: engine.load_model(Path::new(GATE_MODEL), root)?,
            gold: engine.load_model(Path::new(GOLD_MODEL), root)?,
            fog_disk: engine.load_model(Path::new(FOG_DISK_MODEL), root)?,
            flag: engine.load_model(Path::new(FLAG_MODEL), root)?,
        })
    }

    fn source(&self, surface: Surface) -> SceneObjectId {
        match surface {
            Surface::Stair => self.stair,
            Surface::Rock => self.rubble,
            Surface::Terrace => self.terrace,
            Surface::Ledge => self.ledge,
            Surface::Gate => self.gate,
        }
    }

    fn all(&self) -> [SceneObjectId; 17] {
        [
            self.stair,
            self.ledge,
            self.terrace,
            self.fragile,
            self.boulder,
            self.rubble,
            self.cairn,
            self.brazier,
            self.arch,
            self.castle,
            self.ridge,
            self.terraced_peak,
            self.crag,
            self.gate,
            self.gold,
            self.fog_disk,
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
        let offset = kolvir_level::CHECKPOINT_DECOR_OFFSET;
        let z = position.z + offset;
        for (source, side_offset) in [(sources.cairn, offset), (sources.brazier, -offset)] {
            let geometry = StaticBox {
                center: *position + Vec3::Z * side_offset,
                size: Vec3::ONE,
            };
            let (_, object) = clone_at(scene, root, source, geometry)?;
            objects.push(object);
        }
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

fn add_landmarks(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    for (source, center) in [
        (sources.arch, kolvir_level::TRAIL_ARCH_ANCHOR),
        (sources.castle, Vec3::new(-172.0, 2.5, 0.0)),
    ] {
        let placement = StaticBox {
            center,
            size: Vec3::ONE,
        };
        let (_, object) = clone_at(scene, root, source, placement)?;
        objects.push(object);
    }
    Ok(())
}

fn add_mountains(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    for (source, [x, z], size, yaw) in [
        (
            sources.terraced_peak,
            [-19.0, -29.0],
            [36.0, 23.0, 28.0],
            0.25,
        ),
        (sources.ridge, [-52.0, -42.0], [40.0, 33.0, 27.0], -0.55),
        (sources.crag, [-86.0, -35.0], [34.0, 39.0, 27.0], 0.7),
        (
            sources.terraced_peak,
            [-121.0, -38.0],
            [39.0, 29.0, 29.0],
            -0.7,
        ),
        (sources.ridge, [-154.0, -32.0], [33.0, 21.0, 26.0], 0.7),
        (sources.crag, [-29.0, 33.0], [32.0, 27.0, 25.0], -0.45),
        (
            sources.terraced_peak,
            [-65.0, 42.0],
            [43.0, 36.0, 31.0],
            0.25,
        ),
        (sources.ridge, [-105.0, 33.0], [35.0, 23.0, 28.0], 1.1),
        (sources.crag, [-139.0, 39.0], [33.0, 34.0, 29.0], -1.0),
        (sources.ridge, [-45.0, -69.0], [30.0, 30.0, 26.0], 0.2),
        (
            sources.terraced_peak,
            [-93.0, -73.0],
            [40.0, 26.0, 28.0],
            -0.3,
        ),
        (sources.crag, [-63.0, 73.0], [38.0, 31.0, 28.0], 0.5),
        (sources.ridge, [-119.0, 68.0], [39.0, 28.0, 27.0], -0.8),
    ] {
        let node = scene.create_node(root)?;
        let y = FOG_SEA_Y + size[1] * (0.5 - MOUNTAIN_FOG_START);
        scene.set_node_transform(
            node,
            Transform {
                translation: Vec3::new(x, y, z),
                scale: Vec3::from_array(size),
                rotation: Quat::from_rotation_y(yaw),
            },
        )?;
        objects.push(scene.clone_object(source, node)?);
    }
    Ok(())
}

fn add_fog(
    scene: &mut dyn SceneApi,
    root: SceneNodeId,
    sources: &Sources,
    objects: &mut Vec<SceneObjectId>,
) -> Result<(), SceneError> {
    let disk = StaticBox {
        center: Vec3::new(-70.0, FOG_SEA_Y, 0.0),
        size: Vec3::new(200.0, 1.0, 200.0),
    };
    let (_, object) = clone_at(scene, root, sources.fog_disk, disk)?;
    objects.push(object);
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

fn animate_flags(
    engine: &mut Engine,
    flags: Vec<(SceneNodeId, Transform, f32)>,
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
        rock_nodes: Vec::new(),
    };
    let mut flags = Vec::new();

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
        let (_, object) = clone_at(engine.scene(), root, sources.fragile, step.geometry)?;
        art.crumbling_objects.push(object);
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
    add_landmarks(engine.scene(), root, &sources, &mut art.objects)?;
    add_gate_details(engine.scene(), root, &sources, &mut art.objects)?;
    add_checkpoint_decor(engine.scene(), root, &sources, &mut art.objects)?;
    add_mountains(engine.scene(), root, &sources, &mut art.objects)?;
    add_fog(engine.scene(), root, &sources, &mut art.objects)?;
    add_flags(engine.scene(), root, &sources, &mut art.objects, &mut flags)?;

    for source in sources.all() {
        engine.scene().remove_object(source)?;
    }
    animate_flags(engine, flags)?;
    Ok(art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_meshes_cover_the_collider_and_face_out_on_all_sides() {
        for path in [STAIR_MODEL, TERRACE_MODEL, LEDGE_MODEL, FRAGILE_MODEL] {
            let obj = std::fs::read_to_string(path).expect("Cargo распаковывает модель");
            let positions: Vec<Vec3> = obj
                .lines()
                .filter_map(|line| line.strip_prefix("v "))
                .map(|line| {
                    let mut xyz = line
                        .split_whitespace()
                        .map(|value| value.parse().expect("координата вершины OBJ"));
                    Vec3::from_array(std::array::from_fn(|_| xyz.next().expect("компонента XYZ")))
                })
                .collect();
            let mut top_area = 0.0;
            let mut sides = [false; 6];
            for line in obj.lines().filter_map(|line| line.strip_prefix("f ")) {
                let mut points = line.split_whitespace().map(|vertex| {
                    let (index, _) = vertex.split_once('/').expect("вершина с UV");
                    positions[index.parse::<usize>().expect("индекс вершины") - 1]
                });
                let [a, b, c] = std::array::from_fn(|_| points.next().expect("треугольник OBJ"));
                let normal = (b - a).cross(c - a);
                for axis in 0..3 {
                    if a[axis].abs() == 0.5 && b[axis] == a[axis] && c[axis] == a[axis] {
                        assert!(
                            normal[axis] * a[axis] > 0.0,
                            "{path}: грань обращена внутрь"
                        );
                        sides[axis * 2 + usize::from(a[axis] > 0.0)] = true;
                        if axis == 1 && a.y > 0.0 {
                            top_area += normal.y * 0.5;
                        }
                    }
                }
            }
            assert_eq!(sides, [true; 6], "{path}: отсутствует грань");
            assert_eq!(top_area, 1.0, "{path}: верх не совпадает с опорой");
        }
    }
}
