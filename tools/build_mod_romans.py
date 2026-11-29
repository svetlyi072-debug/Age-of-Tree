r"""Сборка тестового мода «Римляне»: mods_src\romans\ → mods_src\romans.zip.

Перед сборкой нужны карты (Blender, файлы ложатся в mods_src\romans\assets\maps\ и _renders\):
  $env:AOT_MAP_OUT = "D:\Age_of_Tree\mods_src\romans"
  .\blender\run.ps1 blender\maps\mod_rome.py -TimeoutSec 5400
  .\blender\run.ps1 blender\maps\mod_tartarus.py -TimeoutSec 5400
Потом: python -P tools\build_mod_romans.py
Скрипт делает картинки выбора карт (вид сверху 512×512) и карточку фракции (карточка скандинавов в римских
красно-золотых тонах — модели пока скандинавские) и упаковывает всё, кроме _renders, в zip.
"""
import json
import zipfile
from pathlib import Path

from PIL import Image, ImageEnhance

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

# карточка фракции: скандинавская, перекрашенная в римский красный с золотом
card = Image.open(ROOT / "godot" / "assets" / "ui" / "factions" / "scandinavians.png").convert("RGBA")
rgb = card.convert("RGB")
red = Image.new("RGB", rgb.size, (150, 30, 24))
gold = Image.new("RGB", rgb.size, (214, 170, 70))
gray = rgb.convert("L")
# тёмное → римский красный, светлое → золото (фон), детали сохраняются за счёт яркости
tinted = Image.composite(gold, red, gray.point(lambda v: min(255, int(v * 1.1))))
mixed = Image.blend(rgb, tinted, 0.55)
mixed = ImageEnhance.Contrast(mixed).enhance(1.1)
out = Image.merge("RGBA", (*mixed.split(), card.split()[3]))
(SRC / "ui").mkdir(exist_ok=True)
out.save(SRC / "ui" / "romans.png")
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
