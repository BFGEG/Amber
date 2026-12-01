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
    size = 256
    image = Image.new("RGB", (size, size), base)
    draw = ImageDraw.Draw(image)
    for _ in range(9000):
        x, y = random.randrange(size), random.randrange(size)
        shade = random.choice([dark, light, base])
        draw.point((x, y), fill=shade)
    for i in range(seams):
        y = (i + 1) * size // (seams + 1)
        draw.line((0, y, size, y), fill=dark, width=3)
        draw.line((0, y + 2, size, y + 2), fill=light, width=1)
    for _ in range(cracks):
        x, y = random.randrange(size), random.randrange(size)
        points = [(x, y)]
        for _ in range(random.randint(3, 8)):
            x += random.randint(-18, 18)
            y += random.randint(6, 22)
            points.append((x, y))
        draw.line(points, fill=dark, width=2)
    if moss:
        for _ in range(int(size * size * moss)):
            x, y = random.randrange(size), random.randrange(size)
            draw.ellipse((x, y, x + random.randint(2, 9), y + random.randint(2, 7)),
                         fill=(46, 74, 43))
    if gold:
        for _ in range(gold):
            x, y = random.randrange(size), random.randrange(size)
            points = [(x, y)]
            for _ in range(random.randint(2, 5)):
                x += random.randint(-14, 14)
                y += random.randint(-5, 18)
                points.append((x, y))
            draw.line(points, fill=(196, 148, 61), width=1)
    image = image.filter(ImageFilter.SMOOTH)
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
    w, h = 128, 72
    image = Image.new("RGB", (w, h), (136, 34, 38))
    draw = ImageDraw.Draw(image)
    draw.rectangle((3, 3, w - 4, h - 4), outline=(221, 178, 89), width=3)
    draw.polygon([(w // 2, 18), (w // 2 + 24, h - 18), (w // 2, h - 27),
                  (w // 2 - 24, h - 18)], fill=(226, 181, 92))
    draw.polygon([(w // 2, 28), (w // 2 + 12, h - 22), (w // 2, h - 26),
                  (w // 2 - 12, h - 22)], fill=(136, 34, 38))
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
stone_texture("cloud", (196, 211, 224), (170, 190, 210), (235, 243, 248), cracks=0)

for name in ["stone-stair", "stone-rock", "stone-terrace", "stone-fragile",
             "stone-gate", "stone-gold", "cloud"]:
    write_mtl(name, f"{name}.png")
    write_cube(name)

write_flag()
print(f"generated assets in {OUT}")
