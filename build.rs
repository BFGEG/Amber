use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;

#[path = "src/rebma_path_data.rs"]
mod rebma_path_data;

fn main() -> Result<(), Box<dyn Error>> {
    let assets = Path::new("assets");
    let output_dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("Cargo не задал OUT_DIR")?);
    // BFGE читает обычный OBJ. Распаковываем модели один раз при сборке.
    fs::create_dir_all(output_dir.join("kolvir"))?;
    for name in [
        "corwin",
        "corwin-weapons",
        "checkpoint-light",
        "checkpoint-light-tir",
        "kolvir/mountain-ridge",
        "kolvir/mountain-terrace",
        "kolvir/mountain-crag",
        "kolvir/stairs",
        "kolvir/landing",
        "kolvir/ledge",
        "kolvir/fractured",
        "kolvir/rolling-rock",
        "kolvir/rubble",
        "kolvir/cairn",
        "kolvir/brazier",
        "kolvir/trail-arch",
        "kolvir/amber-castle",
    ] {
        let model = assets.join(format!("{name}.obj.gz"));
        println!("cargo:rerun-if-changed={}", model.display());
        let mut source = GzDecoder::new(BufReader::new(File::open(model)?));
        let mut destination = BufWriter::new(File::create(output_dir.join(format!("{name}.obj")))?);
        io::copy(&mut source, &mut destination)?;
        destination.flush()?;
    }

    for name in [
        "checkpoint-light.mtl",
        "checkpoint-fade.png",
        "corwin.mtl",
        "corwin-palette.png",
        "corwin-weapons.mtl",
        "corwin-belt.png",
        "corwin-sword.png",
        "corwin-sword-grip.png",
        "kolvir/mountain.mtl",
        "kolvir/mountain-surface.png",
        "kolvir/mountain-foot.png",
        "kolvir/details.mtl",
        "kolvir/paving.png",
        "kolvir/stone-stair.png",
        "kolvir/stone-rock.png",
        "kolvir/mountain-rock.png",
        "kolvir/stone-fragile.png",
        "kolvir/stone-gold.png",
        "kolvir/stone-gate.png",
        "kolvir/detail-bronze.png",
        "kolvir/detail-ember.png",
        "kolvir/detail-castle.png",
        "kolvir/detail-roof.png",
    ] {
        let material = assets.join(name);
        println!("cargo:rerun-if-changed={}", material.display());
        fs::copy(material, output_dir.join(name))?;
    }
    write_rebma_path(&output_dir)?;
    Ok(())
}

fn write_rebma_path(output: &Path) -> io::Result<()> {
    println!("cargo:rerun-if-changed=src/rebma_path_data.rs");
    let mut model = BufWriter::new(File::create(output.join("rebma-path.obj"))?);
    let mut vertex = 0;
    for (segment, points) in rebma_path_data::POINTS.windows(2).enumerate() {
        let [a, b] = [points[0], points[1]];
        let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
        let length = dx.hypot(dz);
        let [nx, nz] = [-dz / length, dx / length];
        let wa = rebma_path_data::half_width(segment);
        let wb = rebma_path_data::half_width(segment + 1);
        for [x, z] in [
            [a[0] + nx * wa, a[1] + nz * wa],
            [a[0] - nx * wa, a[1] - nz * wa],
            [b[0] - nx * wb, b[1] - nz * wb],
            [b[0] + nx * wb, b[1] + nz * wb],
        ] {
            writeln!(model, "v {x} 0.028 {z}")?;
        }
        writeln!(
            model,
            "f {} {} {} {}",
            vertex + 4,
            vertex + 3,
            vertex + 2,
            vertex + 1
        )?;
        vertex += 4;
    }
    // Круглые стыки соответствуют радиусу допуска у концов отрезков.
    for (node, [x, z]) in rebma_path_data::POINTS.into_iter().enumerate() {
        writeln!(model, "v {x} 0.028 {z}")?;
        for index in 0..32 {
            let angle = std::f32::consts::TAU * index as f32 / 32.0;
            writeln!(
                model,
                "v {} 0.028 {}",
                x + angle.cos() * rebma_path_data::half_width(node),
                z + angle.sin() * rebma_path_data::half_width(node)
            )?;
        }
        for index in 0..32 {
            writeln!(
                model,
                "f {} {} {}",
                vertex + 1,
                vertex + 2 + (index + 1) % 32,
                vertex + 2 + index
            )?;
        }
        vertex += 33;
    }
    model.flush()
}
