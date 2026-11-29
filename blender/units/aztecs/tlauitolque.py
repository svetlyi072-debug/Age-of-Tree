r"""Тлауитольке (Ацтеки, Юный дом): лучник.

Запуск: .\blender\run.ps1 blender\units\aztecs\tlauitolque.py
GDD: 70 HP, 18–19 колющего, дальний бой, +10 против ближней пехоты, точность 85%, скорость 3.
Образ: высокий деревянный лук, лёгкий хлопковый жилет с бирюзовой каймой, повязка с перьями,
колчан с оперёнными стрелами за спиной, без щита. Поза: лук вскинут, тетива натянута к щеке.
Выстрел: стрела мгновенно прячется, летит отдельная модель aztecs/aztec_arrow/aztec_arrow.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as az
from aot import V, HIDDEN

ROPE = "#d8c8a0"


def arrow_model(u, prefix, start, end, bone, r=0.01):
    start, end = V(start), V(end)
    d = (end - start).normalized()
    u.limb(f"{prefix}_shaft", start, end - d * 0.05, r, az.WOOD, bone, overlap=0.1, u=6, v=4)
    u.cone(f"{prefix}_tip", end - d * 0.07, end, r * 2.4, az.OBSIDIAN, bone, segs=5)
    frame = aot.tool_frame(start, d, (0, 0, 1))
    for i, ang in enumerate((0, 120, 240)):
        u.slab(f"{prefix}_fletch{i}", [(0.0, 0.0), (0.03, 0.015), (0.03, 0.08), (0.0, 0.065)], 0.004,
               (az.RED, az.JADE, az.GOLD)[i], bone, frame @ aot.rot_m((0, 0, ang)), rough=0.8)


u = aot.Unit("tlauitolque", "aztecs")
P = dict(
    SH={"L": V((0.24, 0.0, 1.37)), "R": V((-0.24, 0.0, 1.37))},
    EL={"L": V((0.27, -0.24, 1.32)), "R": V((-0.30, 0.10, 1.30))},
    HA={"L": V((0.22, -0.50, 1.32)), "R": V((-0.06, -0.10, 1.40))},   # левая держит лук, правая у щеки
    HIP={"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))},
    KN={"L": V((0.14, -0.08, 0.48)), "R": V((-0.14, 0.05, 0.47))},
    AN={"L": V((0.15, -0.10, 0.12)), "R": V((-0.15, 0.08, 0.12))},
)
BOW_TOP, BOW_MID, BOW_BOT = V((0.22, -0.43, 1.92)), V((0.22, -0.54, 1.32)), V((0.22, -0.43, 0.72))
az.rig(u, P, {"bow": (P["HA"]["L"], P["HA"]["L"] + V((0, 0, 0.3)), "hand.L"),
              "arrow": (P["HA"]["R"], P["HA"]["R"] + V((0.3, -0.5, 0)), "hand.R")})

az.body(u, P, torso=az.COTTON, torso_r=(0.21, 0.155, 0.25), belt=az.TURQ, loincloth=az.COTTON)
u.ellipsoid("vest_trim", (0.215, 0.16, 0.025), (0, 0, 0.96), az.TURQ, "spine", u=20, v=6)
u.ellipsoid("collar_trim", (0.17, 0.13, 0.025), (0, 0, 1.38), az.TURQ, "spine", u=20, v=6)
az.headband(u, az.TURQ, feathers=(az.RED, az.JADE, az.GOLD))
# колчан за спиной
q0, q1 = V((-0.10, 0.20, 0.95)), V((0.10, 0.22, 1.48))
u.limb("quiver", q0, q1, 0.06, az.LEATHER, "spine", overlap=0.1)
u.limb("quiver_strap", V((0.20, -0.12, 1.36)), V((-0.18, -0.13, 1.00)), 0.02, az.LEATHER, "spine", overlap=0.1, u=8, v=6)
for k in range(4):
    p = q1 + V((0.02 * (k - 1.5), 0.0, 0.0))
    u.limb(f"quiver_arrow{k}", p - V((0, 0, 0.1)), p + V((0.03, 0.02, 0.10)), 0.008, az.WOOD, "spine", overlap=0.05, u=6, v=4)
    u.cone(f"quiver_fletch{k}", p + V((0.03, 0.02, 0.06)), p + V((0.04, 0.03, 0.16)), 0.02, (az.RED, az.JADE)[k % 2],
           "spine", segs=4)
# высокий лук и натянутая тетива
for i, (a, b) in enumerate(((BOW_TOP, BOW_MID), (BOW_MID, BOW_BOT))):
    u.limb(f"bow{i}", a, b, 0.02, az.WOOD_DARK, "bow", overlap=0.15, u=8, v=6)
for i, end in enumerate((BOW_TOP, BOW_BOT)):
    u.limb(f"string{i}", end, P["HA"]["R"], 0.005, ROPE, "bow", overlap=0.0, u=6, v=4)
arrow_model(u, "arrow", P["HA"]["R"] + V((0.02, 0.0, 0.0)), V((0.26, -0.74, 1.33)), "arrow")

u.stage()
u.renders(closeup_center=(0, -0.10, 1.38))
G = aot.merge
GONE = {"scale": {"arrow": HIDDEN}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=26, knee=45, lean=8), loop=True)
u.clip("attack", [
    (0, {}),
    (5, {"rot": {"spine": (-4, 0, 0), "upperarm.L": (-6, 0, 0), "upperarm.R": (-6, 0, 8)}}),     # прицел чуть вверх
    (8, {"rot": {"spine": (-4, 0, 0), "upperarm.L": (-6, 0, 0), "upperarm.R": (-2, 0, 22)}}),    # выстрел
    (9, G(GONE, {"rot": {"spine": (-4, 0, 0), "upperarm.L": (-6, 0, 0), "upperarm.R": (-2, 0, 22)}})),
    (14, G(GONE, {"rot": {"upperarm.R": (40, 0, 10), "forearm.R": (-20, 0, 0)}})),               # рука к колчану
], loop=True, end=19)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()

p = aot.Unit("aztec_arrow", "aztecs")
p.single_bone_rig()
arrow_model(p, "arrow", (0, 0.36, 0), (0, -0.36, 0), "root", r=0.012)
p.save_and_export()
