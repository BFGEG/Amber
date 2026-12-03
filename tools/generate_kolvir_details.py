#!/usr/bin/env python3
"""Пересоздать модели и материалы лестницы, алтарей и архитектуры Колвира."""
import gzip
import math
import random

from PIL import Image, ImageChops, ImageDraw

from generate_kolvir_assets import OUT, write_sky


class Mesh:
    def __init__(self):
        self.vertices = []
        self.uvs = []
        self.groups = {}

    def vertex(self, point, uv):
        self.vertices.append("v {:.5f} {:.5f} {:.5f}".format(*point))
        self.uvs.append("vt {:.5f} {:.5f}".format(*uv))
        n = len(self.vertices)
        return f"{n}/{n}"

    def face(self, material, points, uv=None):
        uv = uv or [(0, 0), (0, 1), (1, 1), (1, 0)]
        indices = [self.vertex(p, t) for p, t in zip(points, uv)]
        self.polygon(material, indices)

    def polygon(self, material, indices):
        faces = self.groups.setdefault(material, [])
        for i in range(1, len(indices) - 1):
            faces.append(f"f {indices[0]} {indices[i]} {indices[i+1]}")

    def save(self, name):
        lines = ["mtllib details.mtl", *self.vertices, *self.uvs]
        for material, faces in self.groups.items():
            lines.extend([f"usemtl {material}", *faces])
        (OUT / f"{name}.obj.gz").write_bytes(gzip.compress(
            ("\n".join(lines) + "\n").encode("ascii"), mtime=0))


def solid(mesh, outline, rings, sides, top, bottom, offset=(0, 0, 0)):
    """Замкнутое тело. Кольцо задаёт высоту, полуоси, угловой сдвиг."""
    ox, oy, oz = offset
    shell = []
    for y, rx, rz, angle in rings:
        c, s = math.cos(angle), math.sin(angle)
        shell.append([(ox + rx * x * c - rz * z * s, oy + y, oz + rx * x * s + rz * z * c)
                      for x, z in outline])
    for low, high, material in zip(shell, shell[1:], sides):
        for i in range(len(outline)):
            j = (i + 1) % len(outline)
            mesh.face(material, (low[i], high[i], high[j], low[j]))
    for boundary, material, reverse in ((shell[0], bottom, False), (shell[-1], top, True)):
        if material is not None:
            order = range(len(outline) - 1, -1, -1) if reverse else range(len(outline))
            mesh.face(material, [boundary[i] for i in order],
                      [(0.5 + outline[i][0] / 2, 0.5 + outline[i][1] / 2) for i in order])


SQUARE = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
OCTAGON = [(-.72, -1), (.72, -1), (1, -.72), (1, .72),
           (.72, 1), (-.72, 1), (-1, .72), (-1, -.72)]


def block(mesh, center, size, material):
    x, y, z = (s / 2 for s in size)
    solid(mesh, SQUARE, [(-y, x, z, 0), (y, x, z, 0)], [material], material, material, center)


def stonework():
    rng = random.Random(127)
    size = 768
    sheet = Image.new("RGB", (size, size), (68, 61, 58))
    draw = ImageDraw.Draw(sheet)
    for row in range(5):
        x = -70 * (row % 2)
        y = size * row // 5
        h = size * (row + 1) // 5 - y
        while x < size:
            w = rng.randrange(142, 212)
            g = rng.randrange(123, 154)
            corners = [(x+3, y+7), (x+w-7, y+3), (x+w-4, y+h-6), (x+5, y+h-4)]
            draw.polygon(corners, fill=(g+11, g+5, g-5))
            draw.line(corners[:2], fill=(g+28, g+22, g+11), width=3)
            draw.line([corners[1], corners[2], corners[3]], fill=(g-8, g-14, g-22), width=3)
            x += w
    grain = Image.new("L", (128, 128))
    grain.putdata([rng.randrange(85, 180) for _ in range(128**2)])
    grain = grain.resize(sheet.size, Image.Resampling.BICUBIC).convert("RGB")
    Image.blend(sheet, ImageChops.multiply(sheet, grain), .21).save(OUT / "paving.png")


def platforms():
    for name, top, edge, core in [
        ("stairs", "paving", "rim", "quarry"),
        ("landing", "paving", "rim", "slate"),
        ("ledge", "slate", "slate", "quarry"),
        ("fractured", "fracture", "fracture", "quarry"),
    ]:
        mesh = Mesh()
        # Верхний прямоугольник совпадает с опорой; скосы направлены внутрь.
        solid(mesh, SQUARE, [
            (-.5, .49, .49, 0), (-.30, .50, .50, 0), (.19, .50, .50, 0),
            (.28, .50, .50, 0), (.5, .50, .50, 0),
        ], [core, core, edge, edge], top, core)
        mesh.save(name)


def rock(mesh, center, size, seed):
    rng = random.Random(seed)
    ox, oy, oz = center
    sx, sy, sz = size
    phases = [rng.uniform(0, math.tau) for _ in range(3)]
    width, height = 22, 12
    rings = []
    for j in range(1, height):
        t = j / height
        y = -math.cos(math.pi * t)
        ring = []
        for i in range(width + 1):
            a = math.tau * (i % width) / width
            ridge = .80 + .12 * math.sin(3*a + 4*t + phases[0])
            ridge += .07 * math.cos(8*a + 8*t + phases[1])
            radius = math.sin(math.pi*t)**.69 * ridge
            x = radius*math.cos(a) + .16*y
            z = radius*math.sin(a) - .10*y
            bump = .10 * math.sin(math.pi*t) * math.cos(4*a + phases[2])
            ring.append(mesh.vertex((ox+sx*x*.48, oy+sy*(y*.5+bump), oz+sz*z*.48),
                                    (i/width, t)))
        rings.append(ring)
    top = mesh.vertex((ox+sx*.077, oy+sy*.5, oz-sz*.048), (.5, 1))
    foot = mesh.vertex((ox-sx*.077, oy-sy*.5, oz+sz*.048), (.5, 0))
    for i in range(width):
        mesh.polygon("quarry", [foot, rings[0][i], rings[0][i+1]])
        mesh.polygon("quarry", [top, rings[-1][i+1], rings[-1][i]])
        for lo, hi in zip(rings, rings[1:]):
            mesh.polygon("quarry", [lo[i], hi[i], hi[i+1], lo[i+1]])


def rocks():
    mesh = Mesh()
    rock(mesh, (0, 0, 0), (1, 1, 1), 141)
    mesh.save("rolling-rock")
    mesh = Mesh()
    for center, size, seed in [
        ((-.14, -.03, -.10), (.70, .94, .72), 301),
        ((.19, -.19, .24), (.62, .61, .52), 212),
        ((.17, -.23, -.28), (.58, .54, .38), 281),
        ((-.29, -.25, .26), (.37, .49, .40), 401),
    ]:
        rock(mesh, center, size, seed)
    mesh.save("rubble")


def altars():
    mesh = Mesh()
    # Три яруса ограничены прежними коробками коллизий.
    solid(mesh, OCTAGON, [(0, .57, .57, 0), (.07, .60, .60, 0),
                          (.37, .58, .58, 0), (.50, .54, .54, 0)],
          ["rim", "quarry", "slate"], "rim", "slate")
    solid(mesh, OCTAGON, [(.50, .43, .43, 0), (.57, .45, .45, 0),
                          (.78, .43, .43, 0), (.90, .38, .38, 0)],
          ["rim", "quarry", "slate"], "rim", "slate")
    solid(mesh, OCTAGON, [(.90, .28, .28, 0), (.95, .30, .30, 0),
                          (1.14, .29, .29, 0), (1.20, .24, .24, 0)],
          ["gold", "slate", "rim"], "gold", "slate")
    mesh.save("cairn")
    mesh = Mesh()
    solid(mesh, OCTAGON, [(0, .30, .30, 0), (.12, .325, .325, 0),
                          (.22, .25, .25, 0), (.83, .215, .215, 0), (1, .30, .30, 0)],
          ["rim", "slate", "quarry", "rim"], "slate", "slate")
    basin = [(1, .24, .24, 0), (1.10, .35, .35, 0), (1.24, .425, .425, 0),
             (1.29, .42, .42, 0), (1.29, .34, .34, 0), (1.17, .24, .24, 0)]
    solid(mesh, OCTAGON, basin, ["bronze", "bronze", "gold", "gold", "bronze"], "ember", "bronze")
    mesh.save("brazier")


def vault(mesh, material, x, width, left, right, y, radius, thickness):
    def point(a, r):
        return (y + r*math.sin(a), r*math.cos(a))
    outline = [point(left, radius), point(left, radius+thickness),
               point(right, radius+thickness), point(right, radius)]
    front, back = [[(xx, yy, z) for yy, z in outline] for xx in (x+width/2, x-width/2)]
    mesh.face(material, front[::-1])
    mesh.face(material, back)
    for i in range(4):
        j = (i+1) % 4
        mesh.face(material, [front[j], back[j], back[i], front[i]])


def entry_arch():
    mesh = Mesh()
    for z in (-2.21, 2.21):
        solid(mesh, OCTAGON, [
            (-.87, .50, .49, 0), (-.40, .59, .54, 0), (0, .56, .53, 0),
            (.32, .48, .43, 0), (.45, .39, .36, 0), (2.70, .35, .31, 0),
            (2.88, .44, .40, 0), (3.00, .44, .40, 0),
        ], ["quarry", "slate", "rim", "slate", "gate", "rim", "gold"], "rim", "quarry",
            offset=(0, 0, z))
        block(mesh, (.37, 1.86, z), (.10, .30, .30), "bronze")
    n = 13
    for i in range(n):
        left, right = math.pi*i/n + .003, math.pi*(i+1)/n - .003
        keystone = i == n//2
        vault(mesh, "rim" if i % 2 else "gate", 0, .9 if not keystone else 1.07,
              left, right, 2.88, 1.84, .64 if not keystone else .83)
        vault(mesh, "gold" if keystone else "bronze", .45, .16,
              left, right, 2.88, 2.30, .11)
    mesh.save("trail-arch")


def castle():
    mesh = Mesh()
    block(mesh, (-2, 6, 0), (10, 12, 21), "castle")
    block(mesh, (-7, 9.5, 0), (12, 19, 13), "castle")
    for x, z, h, r in [(0, -11, 16, 2.8), (0, 11, 18, 3.2),
                       (-7, -6, 22, 2.5), (-6, 5, 25, 3.2), (-10, 0, 29, 2.1)]:
        solid(mesh, OCTAGON, [
            (0, r*1.1, r*1.1, 0), (h-1, r, r, 0), (h, 1.16*r, 1.16*r, 0),
        ], ["castle", "castle"], "castle", "castle", offset=(x, 0, z))
        solid(mesh, OCTAGON, [(h, r*1.18, r*1.18, 0), (h+5, .32, .32, 0)],
              ["roof"], "roof", "castle", offset=(x, 0, z))
        for y in (h-3, h-6, h-9):
            block(mesh, (x+r, y, z), (.09, 1.0, .44), "ember")
    for z in range(-9, 10, 2):
        block(mesh, (2.8, 12.35, z), (1.0, 1.0, 1.03), "castle")
    mesh.save("amber-castle")


def main():
    stonework()
    swatches = {
        "bronze": (132, 95, 57), "ember": (255, 170, 72),
        "castle": (109, 124, 144), "roof": (67, 83, 106),
    }
    for name, color in swatches.items():
        Image.new("RGB", (4, 4), color).save(OUT / f"detail-{name}.png")
    (OUT / "details.mtl").write_text(
        "".join(f"newmtl {name}\nKd 1 1 1\nmap_Kd {texture}\n" for name, texture in [
            ("paving", "paving.png"), ("rim", "stone-stair.png"), ("slate", "stone-rock.png"),
            ("quarry", "mountain-rock.png"), ("fracture", "stone-fragile.png"),
            ("gold", "stone-gold.png"), ("gate", "stone-gate.png"),
        ]) + "".join(f"newmtl {name}\nKd 1 1 1\nmap_Kd detail-{name}.png\n" for name in swatches)
    )
    platforms()
    rocks()
    altars()
    entry_arch()
    castle()
    write_sky()


if __name__ == "__main__":
    main()
