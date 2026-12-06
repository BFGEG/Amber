#!/usr/bin/env python3
"""Создаёт текстуры и геометрию меню с помощью Pillow и DejaVu Sans."""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'assets/ui'
FONT = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
SCALE = 2
LANCZOS = getattr(Image, "Resampling", Image).LANCZOS
WIDTH, HEIGHT = 960, 540
CARD_WIDTH = 0.19
BUTTONS = ((210, 302, 750, 366), (210, 392, 750, 456))
GOLD = (198, 151, 83)
IVORY = (236, 230, 217)
MUTED = (180, 191, 199)
POINTS = [(12, 0), (WIDTH - 12, 0), (WIDTH, 12), (WIDTH, HEIGHT - 12),
          (WIDTH - 12, HEIGHT), (12, HEIGHT), (0, HEIGHT - 12), (0, 12)]


def box(draw, bounds, fill, radius=0, outline=None):
    draw.rounded_rectangle(tuple(v * SCALE for v in bounds),
                           radius=radius * SCALE, fill=fill, outline=outline, width=SCALE)


def text(draw, value, x, y, size, color):
    draw.text((x * SCALE, y * SCALE), value,
              font=ImageFont.truetype(FONT, size * SCALE), fill=color, anchor='mm')


def write_card(name, backdrop, labels, highlight):
    image = backdrop.copy()
    draw = ImageDraw.Draw(image)
    for index, (bounds, label) in enumerate(zip(BUTTONS, labels)):
        hovered = highlight == index
        box(draw, bounds, (65, 52, 38) if hovered else (35, 42, 51), radius=9,
            outline=GOLD if hovered else (78, 85, 93))
        _, top, _, bottom = bounds
        text(draw, label, WIDTH // 2, (top + bottom) // 2, 29, IVORY if hovered else MUTED)
    image.resize((WIDTH, HEIGHT), LANCZOS).save(OUTPUT / f'{name}.png')

    lines = [f'mtllib {name}.mtl', 'usemtl menu_card']
    for x, y in POINTS:
        px = (x / WIDTH - 0.5) * CARD_WIDTH
        py = (0.5 - y / HEIGHT) * CARD_WIDTH * HEIGHT / WIDTH
        lines.append(f'v {px:.7f} {py:.7f} 0')
    lines.extend(f'vt {x / WIDTH:.7f} {1 - y / HEIGHT:.7f}' for x, y in POINTS)
    lines.append('f ' + ' '.join(f'{index}/{index}' for index in range(len(POINTS), 0, -1)))
    (OUTPUT / f'{name}.obj').write_text('\n'.join(lines) + '\n')
    (OUTPUT / f'{name}.mtl').write_text(f'newmtl menu_card\nKd 1 1 1\nmap_Kd {name}.png\n')


def backdrop():
    image = Image.new('RGB', (WIDTH * SCALE, HEIGHT * SCALE))
    draw = ImageDraw.Draw(image)
    for y in range(HEIGHT * SCALE):
        t = y / (HEIGHT * SCALE - 1)
        color = tuple(round(a + (b - a) * t) for a, b in zip((27, 36, 47), (16, 23, 32)))
        draw.line((0, y, WIDTH * SCALE, y), fill=color)
    box(draw, (18, 18, WIDTH - 18, HEIGHT - 18), None, radius=14, outline=(76, 72, 63))
    box(draw, (444, 0, 516, 4), GOLD)
    box(draw, (186, 257, 774, 258), (69, 73, 76))
    return image, draw


def main():
    title, draw = backdrop()
    text(draw, 'Корвин', 480, 128, 84, IVORY)
    text(draw, 'Путь к Амберу', 480, 210, 38, GOLD)
    for suffix, highlight in [('', None), ('-play', 0), ('-exit', 1)]:
        write_card(f'title-card{suffix}', title, ('Начать игру', 'Выйти из игры'), highlight)

    pause, draw = backdrop()
    text(draw, 'Пауза', 480, 137, 72, IVORY)
    text(draw, 'Esc — продолжить', 480, 210, 28, MUTED)
    for suffix, highlight in [('', None), ('-menu', 0), ('-hover', 1)]:
        write_card(f'pause-card{suffix}', pause, ('В главное меню', 'Выйти из игры'), highlight)

    normalized = ',\n'.join(
        f'    [{left}.0 / {WIDTH}.0, {top}.0 / {HEIGHT}.0, '
        f'{right}.0 / {WIDTH}.0, {bottom}.0 / {HEIGHT}.0]'
        for left, top, right, bottom in BUTTONS
    )
    (ROOT / 'src/menu_layout.rs').write_text(
        '// Создано tools/generate_menu_cards.py из общего макета.\n'
        f'pub const CARD_WIDTH: f32 = {CARD_WIDTH};\n'
        f'pub const CARD_HEIGHT: f32 = CARD_WIDTH * {HEIGHT}.0 / {WIDTH}.0;\n'
        f'pub const BUTTON_BOUNDS: [[f32; 4]; 2] = [\n{normalized},\n];\n'
    )


if __name__ == '__main__':
    main()
