r"""Сборка тестового мода «Римляне»: mods_src\romans\ → mods_src\romans.zip.

Перед сборкой нужны карты (Blender, файлы ложатся в mods_src\romans\assets\maps\ и _renders\):
  $env:AOT_MAP_OUT = "D:\Age_of_Tree\mods_src\romans"
  .\blender\run.ps1 blender\maps\mod_rome.py -TimeoutSec 5400
  .\blender\run.ps1 blender\maps\mod_tartarus.py -TimeoutSec 5400
Потом: python -P tools\build_mod_romans.py
Модели юнитов и зданий (Blender, ложатся в mods_src\romans\models\):
  $env:AOT_MODEL_OUT = "D:\Age_of_Tree\mods_src\romans"
  .\blender\run.ps1 blender\units\romans\<юнит>.py;  .\blender\run.ps1 blender\buildings\romans.py
Групповой портрет для карточки фракции:
  $env:AOT_COLLAGE_MOD = "D:\Age_of_Tree\mods_src\romans"; .\blender\run.ps1 blender\ui\faction_collage.py
Скрипт делает картинки выбора карт (вид сверху 512×512) и карточку фракции (портрет на красно-золотом фоне)
и упаковывает всё, кроме _renders, в zip.
"""
import json
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "mods_src" / "romans"
OUT = ROOT / "mods_src" / "romans.zip"

# картинки выбора карт: вид сверху из рендера Blender
for map_id in ("rome", "tartarus"):
    top = SRC / "_renders" / map_id / "top.png"
    dst = SRC / "assets" / "ui" / "maps" / f"{map_id}.png"
    dst.parent.mkdir(parents=True, exist_ok=True)
    Image.open(top).convert("RGB").resize((512, 512), Image.LANCZOS).save(dst)
    print("карта:", dst)

# карточка фракции: групповой портрет римских войск (Blender: AOT_COLLAGE_MOD, blender/ui/faction_collage.py)
# на красно-золотом фоне — как карточки встроенных фракций (tools/make_faction_cards.py)
SIZE = 1000
top, bottom, glow = (0x4a, 0x0a, 0x0c), (0xc8, 0x8c, 0x3a), (0xff, 0xe2, 0x9a)
bg = Image.new("RGB", (SIZE, SIZE))
d = ImageDraw.Draw(bg)
for y in range(SIZE):
    t = y / (SIZE - 1)
    d.line([(0, y), (SIZE, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
halo = Image.new("L", (SIZE, SIZE), 0)
ImageDraw.Draw(halo).ellipse((140, 220, 860, 900), fill=150)
halo = halo.filter(ImageFilter.GaussianBlur(120))
bg = Image.composite(Image.new("RGB", (SIZE, SIZE), glow), bg, halo)
vig = Image.new("L", (SIZE, SIZE), 255)
ImageDraw.Draw(vig).ellipse((-120, -80, SIZE + 120, SIZE + 160), fill=0)
vig = vig.filter(ImageFilter.GaussianBlur(140))
bg = Image.composite(Image.new("RGB", (SIZE, SIZE), (8, 10, 16)), bg, vig.point(lambda v: v * 0.75))
art = Image.open(SRC / "_renders" / "factions" / "romans.png").convert("RGBA").resize((SIZE, SIZE), Image.LANCZOS)
card = bg.convert("RGBA")
card.alpha_composite(art)
(SRC / "ui").mkdir(exist_ok=True)
card.convert("RGB").resize((512, 512), Image.LANCZOS).save(SRC / "ui" / "romans.png", optimize=True)
print("фракция:", SRC / "ui" / "romans.png")

json.loads((SRC / "mod.json").read_text(encoding="utf-8"))  # mod.json читается
for need in ("assets/maps/rome/rome.json", "assets/maps/tartarus/tartarus.json"):
    assert (SRC / need).exists(), f"нет {need} — сначала соберите карты в Blender"

with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as z:
    for f in sorted(SRC.rglob("*")):
        rel = f.relative_to(SRC).as_posix()
        if f.is_dir() or rel.startswith("_renders"):
            continue
        z.write(f, "romans/" + rel)
print(f"мод: {OUT} ({OUT.stat().st_size / 1048576:.1f} МБ)")
