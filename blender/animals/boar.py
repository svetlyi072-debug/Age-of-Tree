r"""Кабан (джунгли) и адский кабан (Хельхейм, жаркая половина Нараки) — источники еды.

Одна фигура в двух окрасах: бурый кабан и угольно-чёрный адский с тлеющей щетиной и горящими глазами.
Скелет и анимации общие для животных (lib/beast.py). Клипы: idle (роет землю), walk (бег), death.
Запуск: .\blender\run.ps1 blender\animals\boar.py
Результат: godot/assets/models/animals/boar/boar.glb, godot/assets/models/animals/hell_boar/hell_boar.glb
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import aot
import beast
from aot import V

BODY = V((0, 0, 0.62))
NECK = (V((0, -0.40, 0.70)), V((0, -0.56, 0.68)))
HEAD = (V((0, -0.56, 0.68)), V((0, -0.92, 0.48)))
TAIL = (V((0, 0.50, 0.74)), V((0, 0.60, 0.62)))
LEGS = {}
for _s, _x in (("L", 0.13), ("R", -0.13)):
    LEGS[f"front.{_s}"] = (V((_x, -0.34, 0.55)), V((_x, -0.36, 0.28)), V((_x, -0.36, 0.05)))
    LEGS[f"back.{_s}"] = (V((_x, 0.36, 0.58)), V((_x, 0.40, 0.30)), V((_x, 0.36, 0.05)))


def build(name, coat, coat_dark, bristle, snout, tusk, hoof, eye, ground):
    u = aot.Unit(name, "animals")
    bones = beast.bones(BODY, NECK, HEAD, TAIL, LEGS)
    u.rig(bones)
    u.ellipsoid("body", (0.25, 0.50, 0.27), BODY, coat, "horse", u=20, v=12)
    u.ellipsoid("shoulders", (0.27, 0.26, 0.31), V((0, -0.28, 0.68)), coat_dark, "horse")
    for k in range(9):  # щетина по хребту
        y = -0.40 + 0.09 * k
        u.cone(f"bristle{k}", V((0, y, 0.88 - 0.02 * abs(k - 3))), V((0, y + 0.05, 1.02 - 0.03 * abs(k - 3))), 0.05,
               bristle, "horse", segs=4)
    u.limb("neck", NECK[0], NECK[1], 0.20, coat_dark, "horse_neck")
    u.limb("head", HEAD[0], HEAD[1], 0.15, coat, "horse_head")
    u.limb("snout", V((0, -0.82, 0.52)), V((0, -0.98, 0.45)), 0.075, coat, "horse_head")
    u.disc("snout_disc", V((0, -1.03, 0.44)), (0, -1, -0.3), 0.075, 0.03, snout, "horse_head", sides=12)
    for s, x in (("L", 1), ("R", -1)):
        u.ellipsoid(f"eye.{s}", (0.018, 0.018, 0.018), V((x * 0.09, -0.74, 0.64)), eye, "horse_head", u=8, v=6)
        u.cone(f"ear.{s}", V((x * 0.09, -0.62, 0.78)), V((x * 0.15, -0.60, 0.92)), 0.05, coat_dark, "horse_head", segs=5)
        base = V((x * 0.07, -0.95, 0.46))
        u.limb(f"tusk.{s}", base, base + V((x * 0.06, -0.04, 0.12)), 0.018, tusk, "horse_head", overlap=0.2, u=6, v=4)
    u.limb("tail", TAIL[0], TAIL[1], 0.025, coat_dark, "horse_tail", overlap=0.1, u=6, v=4)
    u.cone("tail_tuft", TAIL[1], TAIL[1] + V((0, 0.03, -0.10)), 0.04, bristle, "horse_tail", segs=5)
    for s in ("L", "R"):
        for part in ("front", "back"):
            top, joint, hf = LEGS[f"{part}.{s}"]
            u.limb(f"{part}_upper.{s}", top, joint, 0.075, coat_dark, f"leg_{part}_upper.{s}", overlap=0.4)
            u.limb(f"{part}_lower.{s}", joint, hf, 0.045, coat_dark, f"leg_{part}_lower.{s}")
            u.ellipsoid(f"{part}_hoof.{s}", (0.045, 0.055, 0.035), hf - V((0, 0.01, 0.02)), hoof, f"leg_{part}_lower.{s}")
    beast.clips(u, bones, graze=(25, 30))
    beast.finish(u, (0, -0.15, 0.55), 2.2, dict(center=(0.45, -0.2, 0.3), scale=2.6), V((0, -0.8, 0.6)), 1.0,
                 ground=ground, radius=1.1)


build("boar", "#5e4636", "#46342a", "#2e2420", "#c08a7a", "#efe6d0", "#1e1814", "#16110e", "#5b7a3a")
build("hell_boar", "#2e2424", "#201a1a", "!ff5a1a", "#6a3a32", "#d8c8a8", "#120e0e", "!ffb030", "#4a3a36")
