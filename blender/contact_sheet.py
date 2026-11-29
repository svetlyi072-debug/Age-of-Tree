"""Склейка миниатюр ключевых поз в один лист: строка на анимацию.

Запуск системным Python с Pillow (не внутри Blender):
    python -P blender\\contact_sheet.py blender\\renders\\anim blender\\renders\\berserker_anim_sheet.png
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

src, out = Path(sys.argv[1]), Path(sys.argv[2])
rows = {}
for p in sorted(src.glob("*_*.png")):
    clip, idx = p.stem.rsplit("_", 1)
    rows.setdefault(clip, []).append((int(idx), p))
PREFERRED = ("idle", "walk", "attack", "death", "gather_food", "gather_wood", "gather_mine")
order = [c for c in PREFERRED if c in rows] + [c for c in rows if c not in PREFERRED]
cell, label_w = 200, 90
cols = max(len(v) for v in rows.values())
sheet = Image.new("RGB", (label_w + cols * cell, len(order) * cell), (40, 40, 48))
draw = ImageDraw.Draw(sheet)
for r, clip in enumerate(order):
    draw.text((8, r * cell + cell // 2 - 6), clip, fill=(230, 230, 230))
    for idx, p in sorted(rows[clip]):
        im = Image.open(p).convert("RGB").resize((cell, cell))
        sheet.paste(im, (label_w + idx * cell, r * cell))
sheet.save(out)
print("sheet:", out, sheet.size)
