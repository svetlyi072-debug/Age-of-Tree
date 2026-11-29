r"""Тематлатлаке (Ацтеки, Юный дом): пращник.

Запуск: .\blender\run.ps1 blender\units\aztecs\tematlatlaque.py
GDD: 80 HP, 19–21 колющего, дальний бой, +7 против ближней пехоты, точность 60%, скорость 3.
Образ: праща из плетёного шнура раскручена над головой правой рукой, сумка с камнями на бедре,
лёгкая зелёная туника с тканой каймой, повязка с пером, без щита.
Бросок: камень в праще мгновенно прячется, летит отдельная модель aztecs/sling_stone/sling_stone.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as az
from aot import V, HIDDEN

CORD, STONE = "#d8c8a0", "#8f8a82"

u = aot.Unit("tematlatlaque", "aztecs")
P = dict(
    SH={"L": V((0.24, 0.0, 1.37)), "R": V((-0.24, 0.0, 1.37))},
    EL={"L": V((0.33, -0.10, 1.14)), "R": V((-0.40, 0.0, 1.62))},
    HA={"L": V((0.24, -0.26, 1.06)), "R": V((-0.30, -0.05, 1.86))},   # правая рука над головой с пращой
    HIP={"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))},
    KN={"L": V((0.14, -0.10, 0.48)), "R": V((-0.14, 0.06, 0.47))},
    AN={"L": V((0.15, -0.12, 0.12)), "R": V((-0.15, 0.10, 0.12))},
)
HR = P["HA"]["R"]
POUCH = HR + V((0.05, -0.18, -0.38))
az.rig(u, P, {"sling": (HR, HR + V((0, 0, 0.15)), "hand.R"),
              "stone": (POUCH, POUCH + V((0, 0, 0.06)), "sling")})

az.body(u, P, torso=az.GREEN, torso_r=(0.21, 0.155, 0.25), belt=az.GOLD, loincloth=az.COTTON)
u.ellipsoid("tunic_hem", (0.215, 0.16, 0.03), (0, 0, 0.95), az.GOLD, "spine", u=20, v=6)
u.ellipsoid("tunic_hem2", (0.212, 0.158, 0.015), (0, 0, 0.99), az.RED, "spine", u=20, v=6)
az.headband(u, az.GOLD, feathers=(az.JADE,))
u.ellipsoid("stone_bag", (0.07, 0.05, 0.08), (0.20, -0.06, 0.84), az.LEATHER, "hips")
u.ellipsoid("stone_bag_flap", (0.072, 0.052, 0.025), (0.20, -0.06, 0.91), az.TERRA, "hips")
# праща: два шнура от кулака к кожаной ложке с камнем
for i, dx in enumerate((-0.03, 0.03)):
    u.limb(f"sling_cord{i}", HR, POUCH + V((dx, 0, 0.03)), 0.007, CORD, "sling", overlap=0.0, u=6, v=4)
u.ellipsoid("sling_cup", (0.045, 0.035, 0.03), POUCH, az.LEATHER, "sling", u=10, v=6)
u.ellipsoid("sling_stone", (0.033, 0.033, 0.03), POUCH + V((0, 0, 0.02)), STONE, "stone", u=10, v=6)

u.stage()
u.renders(closeup_center=(0, -0.05, 1.45))
G = aot.merge
GONE = {"scale": {"stone": HIDDEN}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=26, knee=45, lean=8), loop=True)
u.clip("attack", [  # раскрутка над головой и бросок
    (0, {}),
    (4, {"rot": {"sling": (0, 0, 120), "spine": (-4, 0, -8)}}),
    (8, {"rot": {"sling": (0, 0, 240), "spine": (-6, 0, -14)}}),
    (11, {"rot": {"sling": (0, 0, 300), "upperarm.R": (-40, 0, 0), "spine": (14, 0, 14), "thigh.L": (-12, 0, 0)}}),
    (12, G(GONE, {"rot": {"sling": (0, 0, 330), "upperarm.R": (-55, 0, 0), "spine": (16, 0, 16), "thigh.L": (-12, 0, 0)}})),
    (17, G(GONE, {"rot": {"sling": (0, 0, 360), "upperarm.R": (-10, 0, 0), "spine": (4, 0, 4)}})),
], loop=True, close=False)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()

p = aot.Unit("sling_stone", "aztecs")
p.single_bone_rig()
p.ellipsoid("stone", (0.035, 0.035, 0.032), (0, 0, 0), STONE, "root", u=10, v=6)
p.save_and_export()
