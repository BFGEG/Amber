#!/usr/bin/env python3
"""Сгенерировать текстуры и единичные кубы для оформления Колвира.

Нужны Python 3 и Pillow. Скрипт пересоздаёт PNG, MTL и OBJ в assets/kolvir.
"""
from pathlib import Path
import math
import random

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "kolvir"
OUT.mkdir(parents=True, exist_ok=True)
random.seed(17)


def stone_texture(name, base, dark, light, seams=0, cracks=0, moss=0.0, gold=0):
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
    image = image.filter(ImageFilter.GaussianBlur(0.9))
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


stone_texture("stone-stair", (139, 129, 111), (91, 82, 68), (171, 160, 137), seams=5, cracks=18)
stone_texture("stone-rock", (83, 77, 68), (44, 40, 36), (116, 106, 92), cracks=35)
stone_texture("stone-terrace", (130, 136, 112), (82, 89, 70), (166, 170, 138), cracks=12, moss=0.012)
stone_texture("stone-fragile", (106, 82, 57), (65, 45, 30), (165, 122, 72), cracks=55, gold=24)
stone_texture("stone-gate", (56, 53, 57), (28, 26, 30), (96, 90, 96), cracks=22, gold=70)
stone_texture("stone-gold", (174, 126, 42), (112, 73, 24), (238, 199, 103), cracks=8)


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


cloud_texture()

for name in ["stone-stair", "stone-rock", "stone-terrace", "stone-fragile",
             "stone-gate", "stone-gold", "cloud"]:
    write_mtl(name, f"{name}.png")
    write_cube(name)

write_flag()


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


write_sky()
print(f"generated assets in {OUT}")
