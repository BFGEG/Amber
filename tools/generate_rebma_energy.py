#!/usr/bin/env python3
"""Статическая подпись энергии; Python и Pillow нужны только для подготовки."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

OUTPUT = Path(__file__).resolve().parents[1] / 'assets/ui'
FONT = '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'
SCALE = 2
image = Image.new('RGB', (640*SCALE, 160*SCALE), (21, 31, 39))
draw = ImageDraw.Draw(image)
draw.rounded_rectangle((4,4,1275,315), radius=16, outline=(76,100,107), width=2)
for value, x, size, color in [('Энергия',175,28,(227,236,231)),('E — усилие',470,22,(171,195,191))]:
    draw.text((x*SCALE,35*SCALE),value,font=ImageFont.truetype(FONT,size*SCALE),fill=color,anchor='mm')
draw.rounded_rectangle((70*SCALE,92*SCALE,570*SCALE,135*SCALE),radius=6,outline=(64,85,91),width=2)
image.resize((640,160),Image.Resampling.LANCZOS).save(OUTPUT/'rebma-energy.png')
(OUTPUT/'rebma-energy.mtl').write_text('newmtl energy\nKd 1 1 1\nmap_Kd rebma-energy.png\n')
(OUTPUT/'rebma-energy.obj').write_text('mtllib rebma-energy.mtl\nusemtl energy\nv -0.09 -0.0225 0\nv 0.09 -0.0225 0\nv 0.09 0.0225 0\nv -0.09 0.0225 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\nf 1/1 2/2 3/3 4/4\n')
