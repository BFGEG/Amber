#!/usr/bin/env python3
"""Сгенерировать модели и текстуры для оформления Колвира.

Нужны Python 3 и Pillow. Скрипт пересоздаёт PNG, MTL и OBJ в assets/kolvir.
"""
import argparse
import gzip
from pathlib import Path
import math
import random

from PIL import Image, ImageDraw, ImageFilter, ImageOps

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "kolvir"
OUT.mkdir(parents=True, exist_ok=True)
random.seed(17)


def stone_texture(name, base, dark, light, seams=0, cracks=0, moss=0.0, gold=0, blur=0.9):
    size = 1024
    image = Image.new("RGB", (size, size), base)
    # Крупное мягкое пятно и мелкое зерно вместо одиночных пикселей.
    large = Image.effect_noise((64, 64), 34).resize((size, size), Image.Resampling.BICUBIC)
    large = Image.merge("RGB", (large, large, large))
    image = Image.blend(image, large, 0.12)
    grain = Image.effect_noise((size, size), 20)
    grain = Image.merge("RGB", (grain, grain, grain))
    image = Image.blend(image, grain, 0.08)
    draw = ImageDraw.Draw(image)
    for i in range(seams):
        y = (i + 1) * size // (seams + 1)
        draw.line((0, y, size, y), fill=dark, width=5)
        draw.line((0, y + 3, size, y + 3), fill=light, width=2)
    for _ in range(cracks):
        x, y = random.randrange(size), random.randrange(size)
        points = [(x, y)]
        for _ in range(random.randint(4, 9)):
            x += random.randint(-42, 42)
            y += random.randint(12, 44)
            points.append((x, y))
        draw.line(points, fill=dark, width=4)
        draw.line(points, fill=(72, 62, 52), width=1)
    if moss:
        for _ in range(int(size * size * moss * 0.22)):
            x, y = random.randrange(size), random.randrange(size)
            rw, rh = random.randint(8, 32), random.randint(5, 20)
            draw.ellipse((x, y, x + rw, y + rh), fill=(52, 83, 48))
    if gold:
        for _ in range(gold):
            x, y = random.randrange(size), random.randrange(size)
            points = [(x, y)]
            for _ in range(random.randint(2, 6)):
                x += random.randint(-34, 34)
                y += random.randint(-12, 38)
                points.append((x, y))
            draw.line(points, fill=(206, 158, 70), width=3)
    image = image.filter(ImageFilter.GaussianBlur(blur))
    image.save(OUT / f"{name}.png")


def write_mtl(name, texture, rough=1.0):
    (OUT / f"{name}.mtl").write_text(
        f"newmtl {name}\nKd {rough} {rough} {rough}\nmap_Kd {texture}\n"
    )


def write_cube(name):
    verts = [
        (-0.5, -0.5, -0.5), (-0.5, 0.5, -0.5), (0.5, 0.5, -0.5), (0.5, -0.5, -0.5),
        (-0.5, -0.5, 0.5), (0.5, -0.5, 0.5), (0.5, 0.5, 0.5), (-0.5, 0.5, 0.5),
    ]
    faces = [(1, 2, 3, 4), (5, 8, 7, 6), (1, 5, 8, 2),
             (4, 3, 7, 6), (1, 4, 6, 5), (2, 8, 7, 3)]
    lines = [f"mtllib {name}.mtl", f"usemtl {name}"]
    for x, y, z in verts:
        lines.append(f"v {x} {y} {z}")
    for _ in faces:
        lines += ["vt 0 0", "vt 1 0", "vt 1 1", "vt 0 1"]
    for index, face in enumerate(faces):
        base = index * 4
        lines.append("f " + " ".join(f"{v}/{base + i + 1}" for i, v in enumerate(face)))
    (OUT / f"{name}.obj").write_text("\n".join(lines) + "\n")


def write_beveled_platform(name, texture):
    lines = [f"mtllib {name}.mtl", f"usemtl {name}"]
    top = [(-0.55, -0.55), (0.0, -0.57), (0.55, -0.55), (0.57, 0.0),
           (0.55, 0.55), (0.0, 0.57), (-0.55, 0.55), (-0.57, 0.0)]
    bottom = [(-0.42, -0.42), (0.0, -0.44), (0.42, -0.42), (0.44, 0.0),
              (0.42, 0.42), (0.0, 0.44), (-0.42, 0.42), (-0.44, 0.0)]
    vertices = []
    uvs = []
    faces = []

    def add_vertex(x, y, z, u, v):
        vertices.append((x, y, z))
        uvs.append((u, v))
        return len(vertices)

    top_ids = [add_vertex(x, 0.5, z, x + 0.5, z + 0.5) for x, z in top]
    bottom_ids = [add_vertex(x, -0.5, z, x + 0.5, z + 0.5) for x, z in bottom]
    center = add_vertex(0.0, 0.5, 0.0, 0.5, 0.5)
    for i in range(8):
        j = (i + 1) % 8
        faces.append((center, top_ids[i], top_ids[j]))
        faces.append((top_ids[i], bottom_ids[i], bottom_ids[j]))
        faces.append((top_ids[i], bottom_ids[j], top_ids[j]))
    for x, y, z in vertices:
        lines.append(f"v {x} {y} {z}")
    for u, v in uvs:
        lines.append(f"vt {u} {v}")
    for face in faces:
        lines.append("f " + " ".join(f"{idx}/{idx}" for idx in face))
    (OUT / f"{name}.obj").write_text("\n".join(lines) + "\n")
    write_mtl(name, texture)


# Доля высоты, которая совпадает с уровнем облаков в src/kolvir_art.rs.
FOG_START = 0.15
FOG_END = 0.40
SLOPE_UV_HEIGHT = 0.92


def smoothstep(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def mountain_textures():
    rock = Image.open(OUT / "mountain-rock.png").convert("RGB")
    snow = Image.open(OUT / "snow.png").convert("RGB").resize(rock.size)
    w, h = rock.size
    snow_mask = Image.new("L", (w, h))
    alpha = Image.new("L", (1, h))
    for y in range(h):
        t = (1 - y / (h - 1)) / SLOPE_UV_HEIGHT
        alpha.putpixel((0, y), round(255 * smoothstep((t - FOG_START) / (FOG_END - FOG_START))))
        for x in range(w):
            a = math.tau * x / (w - 1)
            snowline = 0.80 + 0.07 * math.sin(3 * a) + 0.045 * math.cos(8 * a)
            snowline += 0.025 * math.sin(17 * a + 15 * t)
            snow_mask.putpixel((x, y), round(255 * smoothstep((t - snowline) / 0.075)))
    surface = Image.composite(snow, rock, snow_mask)
    surface.save(OUT / "mountain-surface.png")
    surface.putalpha(alpha.resize((w, h), Image.Resampling.NEAREST))
    surface.save(OUT / "mountain-foot.png")
    (OUT / "mountain.mtl").write_text(
        "newmtl stone\nKd 1 1 1\nmap_Kd mountain-surface.png\n"
        "newmtl foot\nKd 1 1 1\nmap_Kd mountain-foot.png\n"
    )


def slope_radius(profile, t):
    for (low, outer), (high, inner) in zip(profile, profile[1:]):
        if t <= high:
            k = (t - low) / (high - low)
            # Небольшой скос бровок вместо математически острых рёбер.
            k = 0.7 * k + 0.3 * smoothstep(k)
            return outer + (inner - outer) * k
    return profile[-1][1]


def write_mountain(name, profile, aspect, lean, phase):
    steps, segments, cap_steps = 52, 72, 6
    positions = []
    uvs = []

    def vertex(x, y, z, u, v):
        positions.append(f"v {x:.6f} {y:.6f} {z:.6f}")
        uvs.append(f"vt {u:.6f} {v:.6f}")
        i = len(positions)
        return f"{i}/{i}"

    def ring_point(i, t, inset=1.0):
        a = math.tau * (i % segments) / segments
        r = slope_radius(profile, t)
        # Широкие отроги и более узкие выемки; высоты уступов меняются вдоль склона.
        spur = max(0, math.cos(3 * a + phase + 1.7 * t)) ** 4
        cleft = max(0, math.cos(5 * a - phase - 2.5 * t)) ** 8
        r *= 1 + 0.25 * spur - 0.28 * cleft + 0.09 * math.cos(2 * a + phase)
        r *= 1 + 0.035 * math.sin(13 * a + 21 * t) + 0.024 * math.cos(19 * a - 27 * t)
        x = aspect[0] * r * math.cos(a)
        z = aspect[1] * r * math.sin(a)
        y = t - 0.5 + t ** 2 * (0.046 * math.cos(2 * a + phase) + 0.021 * math.sin(5 * a))
        y += 0.025 * math.sin(math.pi * t) * math.cos(3 * a + phase)
        return lean[0] * t ** 1.5 + x * inset, y, lean[1] * t ** 1.5 + z * inset

    # Включаем бровки в сетку явно, чтобы узкие полки не были потеряны.
    split = FOG_END + 0.02
    heights = sorted({i / steps for i in range(steps + 1)} | {h for h, _ in profile} | {split})
    split_index = heights.index(split)
    rings = [
        [vertex(*ring_point(i, t), i / segments, t * SLOPE_UV_HEIGHT)
         for i in range(segments + 1)]
        for t in heights
    ]
    for j in range(1, cap_steps):
        inset = 1 - j / cap_steps
        cap = []
        for i in range(segments + 1):
            x, edge, z = ring_point(i, 1, inset)
            y = 0.54 + (edge - 0.54) * inset
            cap.append(vertex(x, y, z, i / segments, 1 - (1 - SLOPE_UV_HEIGHT) * inset))
        rings.append(cap)

    top = vertex(lean[0], 0.54, lean[1], 0.5, 1.0)
    bottom = vertex(0.0, -0.5, 0.0, 0.5, 0.0)
    foot, stone = [], []
    for j, (lower, upper) in enumerate(zip(rings, rings[1:])):
        faces = foot if j < split_index else stone
        for i in range(segments):
            faces.append(f"f {lower[i]} {upper[i]} {upper[i + 1]}")
            faces.append(f"f {lower[i]} {upper[i + 1]} {lower[i + 1]}")
    for i in range(segments):
        stone.append(f"f {top} {rings[-1][i + 1]} {rings[-1][i]}")
        foot.append(f"f {bottom} {rings[0][i]} {rings[0][i + 1]}")
    lines = ["mtllib mountain.mtl", *positions, *uvs, "usemtl stone", *stone, "usemtl foot", *foot]
    obj = ("\n".join(lines) + "\n").encode("ascii")
    (OUT / f"{name}.obj.gz").write_bytes(gzip.compress(obj, mtime=0))


def mountains():
    mountain_textures()
    write_mountain("mountain-ridge", [(0, .52), (.54, .31), (.60, .22), (.75, .19),
                                    (.81, .10), (.93, .092), (1, .073)],
                   (1.22, .82), (.19, -.04), .7)
    write_mountain("mountain-terrace", [(0, .56), (.48, .34), (.55, .24), (.69, .23),
                                      (.77, .14), (.92, .134), (1, .103)],
                   (1.16, 1.03), (-.09, .09), 2.7)
    write_mountain("mountain-crag", [(0, .52), (.50, .32), (.58, .24), (.65, .225),
                                   (.73, .125), (.94, .106), (1, .073)],
                   (.91, 1.18), (.07, .16), 4.9)


def write_boulder(name, texture):
    lines = [f"mtllib {name}.mtl", f"usemtl {name}"]
    vertices = []
    normals = []
    uvs = []
    faces = []

    def add_vertex(x, y, z, nx, ny, nz, u, v):
        vertices.append((x, y, z))
        normals.append((nx, ny, nz))
        uvs.append((u, v))
        return len(vertices)

    lat, lon = 10, 14
    rings = []
    for iy in range(1, lat):
        phi = math.pi * iy / lat
        ids = []
        for ix in range(lon):
            theta = math.tau * ix / lon
            r = 0.44 + random.uniform(-0.035, 0.035)
            x = math.sin(phi) * math.cos(theta) * r
            y = math.cos(phi) * r
            z = math.sin(phi) * math.sin(theta) * r
            length = math.sqrt(x * x + y * y + z * z)
            ids.append(add_vertex(x, y, z, x / length, y / length, z / length,
                                  ix / lon, iy / lat))
        rings.append(ids)
    top = add_vertex(0.0, 0.52, 0.0, 0.0, 1.0, 0.0, 0.5, 0.0)
    bottom = add_vertex(0.0, -0.52, 0.0, 0.0, -1.0, 0.0, 0.5, 1.0)
    for ix in range(lon):
        j = (ix + 1) % lon
        faces.append((top, rings[0][ix], rings[0][j]))
        faces.append((bottom, rings[-1][j], rings[-1][ix]))
    for iy in range(len(rings) - 1):
        for ix in range(lon):
            j = (ix + 1) % lon
            faces.append((rings[iy][ix], rings[iy + 1][ix], rings[iy + 1][j]))
            faces.append((rings[iy][ix], rings[iy + 1][j], rings[iy][j]))
    for x, y, z in vertices:
        lines.append(f"v {x} {y} {z}")
    for nx, ny, nz in normals:
        lines.append(f"vn {nx:.6f} {ny:.6f} {nz:.6f}")
    for u, v in uvs:
        lines.append(f"vt {u} {v}")
    for face in faces:
        lines.append("f " + " ".join(f"{idx}/{idx}/{idx}" for idx in face))
    (OUT / f"{name}.obj").write_text("\n".join(lines) + "\n")
    write_mtl(name, texture)


def write_flag():
    w, h = 512, 288
    s = 2
    image = Image.new("RGB", (w * s, h * s), (136, 34, 38))
    draw = ImageDraw.Draw(image)
    draw.rectangle((3 * s, 3 * s, (w - 4) * s, (h - 4) * s),
                   outline=(221, 178, 89), width=3 * s)
    cx = w // 2
    draw.polygon([(cx * s, int(h * 0.25) * s), (int(w * 0.69) * s, int(h * 0.75) * s),
                  (cx * s, int(h * 0.63) * s), (int(w * 0.31) * s, int(h * 0.75) * s)],
                 fill=(226, 181, 92))
    draw.polygon([(cx * s, int(h * 0.39) * s), (int(w * 0.60) * s, int(h * 0.69) * s),
                  (cx * s, int(h * 0.60) * s), (int(w * 0.40) * s, int(h * 0.69) * s)],
                 fill=(136, 34, 38))
    image = image.resize((w, h), Image.Resampling.LANCZOS)
    image.save(OUT / "flag.png")
    write_mtl("flag", "flag.png")
    # Тонкая плита с текстурой ткани.
    lines = ["mtllib flag.mtl", "usemtl flag"]
    for x, y, z in [(-0.5, -0.5, -0.02), (-0.5, 0.5, -0.02),
                    (0.5, 0.5, -0.02), (0.5, -0.5, -0.02),
                    (-0.5, -0.5, 0.02), (0.5, -0.5, 0.02),
                    (0.5, 0.5, 0.02), (-0.5, 0.5, 0.02)]:
        lines.append(f"v {x} {y} {z}")
    lines += ["vt 0 1", "vt 0 0", "vt 1 0", "vt 1 1"]
    for face in [(1, 2, 3, 4), (5, 8, 7, 6), (1, 5, 8, 2),
                 (4, 3, 7, 6), (1, 4, 6, 5), (2, 8, 7, 3)]:
        lines.append("f " + " ".join(f"{v}/{i + 1}" for i, v in enumerate(face)))
    (OUT / "flag.obj").write_text("\n".join(lines) + "\n")


def snow_texture():
    size = 1024
    image = Image.new("RGB", (size, size), (220, 232, 241))
    draw = ImageDraw.Draw(image)
    for _ in range(2600):
        x, y = random.randrange(size), random.randrange(size)
        rw, rh = random.randint(4, 22), random.randint(3, 12)
        draw.ellipse((x, y, x + rw, y + rh), fill=(235, 243, 248))
    for _ in range(700):
        x, y = random.randrange(size), random.randrange(size)
        draw.line((x, y, x + random.randint(-10, 10), y + random.randint(3, 14)),
                  fill=(181, 204, 220), width=2)
    image = image.filter(ImageFilter.GaussianBlur(2.0))
    image.save(OUT / "snow.png")


def cloud_texture():
    size = 1024
    image = Image.new("RGB", (size, size), (190, 206, 222))
    draw = ImageDraw.Draw(image)
    for _ in range(90):
        x, y = random.randrange(-160, size), random.randrange(-80, size)
        rw, rh = random.randint(90, 280), random.randint(40, 120)
        draw.ellipse((x, y, x + rw, y + rh), fill=(222, 231, 240))
    for _ in range(40):
        x, y = random.randrange(-100, size), random.randrange(-100, size)
        rw, rh = random.randint(80, 220), random.randint(30, 90)
        draw.ellipse((x, y, x + rw, y + rh), fill=(174, 194, 214))
    image = image.filter(ImageFilter.GaussianBlur(18))
    image.save(OUT / "cloud.png")


def fog_texture():
    rng = random.Random(190)
    size = (1024, 1024)
    fog = Image.new("L", size, 127)
    # Крупные мягкие массы и немного мелкой фактуры без контуров отдельных дисков.
    for grid, weight in [((17, 8), 0.72), ((39, 19), 0.32), ((81, 49), 0.14)]:
        noise = Image.new("L", grid)
        noise.putdata([rng.randrange(256) for _ in range(math.prod(grid))])
        fog = Image.blend(fog, noise.resize(size, Image.Resampling.BICUBIC), weight)
    ImageOps.colorize(fog, (160, 179, 201), (239, 244, 250)).save(OUT / "fog-disk.png")
    write_mtl("fog-disk", "fog-disk.png")


def write_fog_disk():
    lines = ["mtllib fog-disk.mtl", "usemtl fog-disk", "v 0 0 0", "vt 0.5 0.5"]
    segments = 64
    for i in range(segments):
        a = math.tau * i / segments
        lines.append(f"v {math.cos(a):.6f} 0 {math.sin(a):.6f}")
        lines.append(f"vt {0.5 + 0.5 * math.cos(a):.6f} {0.5 - 0.5 * math.sin(a):.6f}")
    for i in range(segments):
        j = (i + 1) % segments
        a = i + 2
        b = j + 2
        lines.append(f"f 1/1 {b}/{b} {a}/{a}")
    (OUT / "fog-disk.obj").write_text("\n".join(lines) + "\n")


def write_sky():
    width, height = 1024, 512
    image = Image.new("RGB", (width, height))
    draw = ImageDraw.Draw(image)
    for y in range(height):
        if y < 300:
            t = y / 300.0
            color = (int(56 + 100 * t), int(92 + 90 * t), int(150 + 70 * t))
        else:
            t = (y - 300) / (height - 300)
            color = (int(156 + 35 * t), int(182 + 25 * t), int(200 + 15 * t))
        draw.line((0, y, width, y), fill=color)
    # Дальние хребты.
    for layer, (base, color) in enumerate([
        (290, (107, 118, 137)),
        (310, (88, 98, 118)),
        (332, (72, 82, 101)),
    ]):
        points = [(0, height)]
        for x in range(0, width + 64, 64):
            points.append((x, base - random.randint(8, 42) - layer * 8))
        points.append((width, height))
        draw.polygon(points, fill=color)
    # Облачные полосы.
    for _ in range(34):
        x, y = random.randrange(width), random.randrange(120, 280)
        w, h = random.randint(50, 150), random.randint(8, 20)
        draw.ellipse((x, y, x + w, y + h), fill=(205, 217, 230))
    # Дальний Амбер у горизонта.
    castle = (512, 270)
    draw.rectangle((castle[0] - 34, castle[1] - 34, castle[0] + 34, castle[1] + 34),
                   fill=(58, 56, 67))
    for dx in (-52, 52):
        draw.rectangle((castle[0] + dx - 12, castle[1] - 55, castle[0] + dx + 12, castle[1] + 34),
                       fill=(52, 50, 62))
        draw.polygon([(castle[0] + dx - 16, castle[1] - 55),
                      (castle[0] + dx, castle[1] - 72),
                      (castle[0] + dx + 16, castle[1] - 55)], fill=(52, 50, 62))
    for _ in range(12):
        x = castle[0] + random.randint(-70, 70)
        y = castle[1] + random.randint(-45, 26)
        draw.rectangle((x, y, x + 3, y + 5), fill=(224, 168, 67))
    image = image.filter(ImageFilter.SMOOTH)
    image.save(OUT / "sky.png")
    (OUT / "sky.mtl").write_text("newmtl daylight\nKd 1 1 1\nmap_Kd sky.png\n")
    sky_obj = (ROOT / "assets" / "skybox.obj").read_text().replace("skybox.mtl", "sky.mtl")
    (OUT / "sky.obj").write_text(sky_obj)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--environment", action="store_true",
                        help="пересоздать горы и туман, сохранив исходные текстуры")
    args = parser.parse_args()
    if not args.environment:
        stone_texture("stone-stair", (139, 129, 111), (91, 82, 68), (171, 160, 137), seams=5, cracks=18)
        stone_texture("stone-rock", (83, 77, 68), (44, 40, 36), (116, 106, 92), cracks=35)
        stone_texture("stone-terrace", (130, 136, 112), (82, 89, 70), (166, 170, 138), cracks=12, moss=0.012)
        stone_texture("stone-fragile", (106, 82, 57), (65, 45, 30), (165, 122, 72), cracks=55, gold=24)
        stone_texture("stone-gate", (56, 53, 57), (28, 26, 30), (96, 90, 96), cracks=22, gold=70)
        stone_texture("stone-gold", (174, 126, 42), (112, 73, 24), (238, 199, 103), cracks=8)
        stone_texture("mountain-rock", (104, 101, 98), (60, 58, 58), (150, 146, 140),
                      seams=5, cracks=18, blur=0.35)
        cloud_texture()
        for name in ("stone-stair", "stone-rock", "stone-terrace", "stone-fragile",
                     "stone-gate", "stone-gold"):
            write_mtl(name, f"{name}.png")
            write_cube(name)
        write_flag()
        snow_texture()
        write_mtl("snow", "snow.png")
        write_boulder("boulder", "stone-rock.png")
        write_boulder("ice", "snow.png")
        write_boulder("cloud", "cloud.png")
        write_sky()
    mountains()
    fog_texture()
    write_fog_disk()
    print(f"generated assets in {OUT}")


if __name__ == "__main__":
    main()
