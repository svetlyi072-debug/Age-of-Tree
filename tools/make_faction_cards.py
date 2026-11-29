r"""Карточки фракций для меню выбора: групповой портрет войск (blender/renders/factions/<фракция>.png,
прозрачный фон, делает blender/ui/faction_collage.py) на фоне в цветах фракции — градиент, мягкое свечение
за войском и затемнение по краям.

Запуск: python -P tools\make_faction_cards.py
Результат: godot/assets/ui/factions/<фракция>.png (512×512); потом импорт: godot --headless --path godot --import
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "blender" / "renders" / "factions"
DST = ROOT / "godot" / "assets" / "ui" / "factions"

# (верх, низ, свечение за войском)
COLORS = {
    "scandinavians": ((0x1c, 0x34, 0x52), (0xb8, 0xcc, 0xde), (0xe8, 0xf2, 0xff)),  # сталь и снег
    "aztecs": ((0x12, 0x4a, 0x3e), (0xd2, 0x96, 0x3c), (0xff, 0xe0, 0x9a)),  # нефрит и золото
    "chinese": ((0x5e, 0x0c, 0x10), (0xd8, 0xa4, 0x44), (0xff, 0xd8, 0x80)),  # красный лак и золото
}
SIZE = 1000


def background(top, bottom, glow):
    bg = Image.new("RGB", (SIZE, SIZE))
    d = ImageDraw.Draw(bg)
    for y in range(SIZE):
        t = y / (SIZE - 1)
        d.line([(0, y), (SIZE, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    # мягкое свечение за группой
    halo = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(halo).ellipse((140, 220, 860, 900), fill=150)
    halo = halo.filter(ImageFilter.GaussianBlur(120))
    bg = Image.composite(Image.new("RGB", (SIZE, SIZE), glow), bg, halo)
    # затемнение по краям
    vig = Image.new("L", (SIZE, SIZE), 255)
    ImageDraw.Draw(vig).ellipse((-120, -80, SIZE + 120, SIZE + 160), fill=0)
    vig = vig.filter(ImageFilter.GaussianBlur(140))
    return Image.composite(Image.new("RGB", (SIZE, SIZE), (8, 10, 16)), bg, vig.point(lambda v: v * 0.75))


DST.mkdir(parents=True, exist_ok=True)
for faction, (top, bottom, glow) in COLORS.items():
    art = Image.open(SRC / f"{faction}.png").convert("RGBA").resize((SIZE, SIZE), Image.LANCZOS)
    card = background(top, bottom, glow).convert("RGBA")
    card.alpha_composite(art)
    card.convert("RGB").resize((512, 512), Image.LANCZOS).save(DST / f"{faction}.png", optimize=True)
    print("карточка:", DST / f"{faction}.png")
