r"""Рыбацкое каноэ (Ацтеки, Порт): добывает еду в рыбных местах.

Запуск: .\blender\run.ps1 blender\units\aztecs\fishing_canoe.py
GDD: 50 HP, скорость 1, атаки нет.
Образ: каноэ-долблёнка (акалли) с плоским приподнятым носом и синей полосой по борту,
рыбак в набедренной повязке стоит с веслом, плетёная сеть, корзина с рыбой.

Анимации: idle (покачивание), walk (гребёт одним веслом то справа, то слева не меняя хвата —
весло и обе руки поворачиваются вместе, хват не ломается), gather_food (бросок сети, сеть на воде,
вытягивание с уловом; весло на это время прячется), death (каноэ тонет). Ватерлиния — z = 0.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as az
from aot import V, HIDDEN

HULL, HULL_IN = "#7e5128", "#9a6a3c"
NET, NET_KNOT, WICKER, FISH, FISH_DARK = "#b9ab88", "#6a5c48", "#b08a50", "#b9c3cc", "#6f7d8a"
L, BEAM, GUN, KEEL = 2.7, 0.62, 0.14, -0.16
DZ = -0.10  # рыбак стоит на дне каноэ
NET_CAST = V((0.0, -1.85, 0.02))

u = aot.Unit("fishing_canoe", "aztecs")
u.view_center, u.view_scale = V((0, 0, 0.55)), 3.6
u.death_view = dict(center=(0, 0, 0.0), scale=3.6)

PADDLE_TOP, PADDLE_BOT = V((-0.18, -0.06, 1.10 + DZ)), V((-0.44, -0.28, -0.25))
on_p = lambda t: PADDLE_TOP.lerp(PADDLE_BOT, t)
shift = V((0, 0.55, DZ))
P = dict(
    SH={"L": V((0.24, 0.0, 1.36)) + shift, "R": V((-0.24, 0.0, 1.36)) + shift},
    EL={"L": V((0.08, -0.22, 1.08)) + shift, "R": V((-0.36, 0.04, 1.18)) + shift},
    HA={"L": on_p(0.36) + V((0, 0.55, 0)), "R": on_p(0.06) + V((0, 0.55, 0))},
    HIP={"L": V((0.10, 0.0, 0.84)) + shift, "R": V((-0.10, 0.0, 0.84)) + shift},
    KN={"L": V((0.12, -0.04, 0.47)) + shift, "R": V((-0.12, 0.02, 0.47)) + shift},
    AN={"L": V((0.12, -0.02, 0.12)) + shift, "R": V((-0.12, 0.04, 0.12)) + shift},
)
PT, PB = PADDLE_TOP + V((0, 0.55, 0)), PADDLE_BOT + V((0, 0.55, 0))
bones = aot.humanoid_bones(P["SH"], P["EL"], P["HA"], P["HIP"], P["KN"], P["AN"], root_parent="canoe", dz=DZ)
for name in ("hips", "spine", "neck", "head"):  # человек стоит в каноэ чуть позади середины
    h, t, par = bones[name]
    bones[name] = (V(h) + V((0, 0.55, 0)), V(t) + V((0, 0.55, 0)), par)
bones["root"] = (V((0, 0.55, DZ)), V((0, 0.55, DZ + 0.1)), "canoe")
bones.update({
    "canoe_root": ((0, 0, 0), (0, 0, 0.1), None),
    "canoe": ((0, 0, 0), (0, -0.3, 0), "canoe_root"),
    "paddle": (P["HA"]["R"], P["HA"]["R"] + (PB - PT).normalized() * 0.2, "hand.R"),
    "net": (P["HA"]["R"], P["HA"]["R"] + V((0, -0.1, 0)), "hand.R"),
    "fish": (P["HA"]["L"], P["HA"]["L"] + V((0, -0.1, 0)), "hand.L"),
    "net_cast": (NET_CAST, NET_CAST + V((0, 0, 0.1)), "canoe"),
})
u.rig(bones)
u.default_pose = {"scale": {"net": HIDDEN, "fish": HIDDEN, "net_cast": HIDDEN}}

# ---------------------------------------------------------------- каноэ
u.hull("hull", L, BEAM, GUN, KEEL, HULL, "canoe", inner_color=HULL_IN, sheer=0.08, keel_rise=0.3,
       strake_color=az.BLUE, strakes=(0.12,))
u.rbox("prow", (0.16, 0.14, 0.08), (0, -1.36, 0.22), HULL, "canoe", rot=(-10, 0, 0), roundness=0.5)
u.rbox("prow_paint", (0.165, 0.02, 0.05), (0, -1.43, 0.22), az.BLUE, "canoe", rot=(-10, 0, 0), roundness=0.5)
u.rbox("stern", (0.12, 0.10, 0.06), (0, 1.36, 0.20), HULL, "canoe", roundness=0.5)
u.ellipsoid("basket", (0.13, 0.13, 0.08), (0.0, -0.50, -0.05), WICKER, "canoe")
for j in range(3):
    u.ellipsoid(f"basket_fish{j}", (0.03, 0.09, 0.03), (0.05 * (j - 1), -0.50, 0.03), FISH, "canoe",
                rot=(0, 0, 25 * (j - 1)), u=10, v=6, rough=0.35)
u.ellipsoid("net_pile", (0.16, 0.13, 0.05), (0.0, -0.95, -0.06), NET, "canoe")

# ---------------------------------------------------------------- рыбак
az.body(u, P, torso=az.SKIN, torso_r=(0.21, 0.15, 0.25), pelvis=az.COTTON, belt=az.TERRA, loincloth=az.COTTON,
        sandals=False, dz=DZ, dy=0.55)
az.headband(u, az.TURQ, feathers=(az.WHITE,), dz=DZ, dy=0.55)
# весло: древко между кулаками и лопасть в воде
d = (PB - PT).normalized()
u.limb("paddle_shaft", PT, PB - d * 0.25, 0.02, az.WOOD, "paddle", overlap=0.1, u=8, v=6)
u.slab("paddle_blade", [(-0.07, -0.30), (0.07, -0.30), (0.08, 0.02), (-0.08, 0.02)], 0.02, az.WOOD, "paddle",
       aot.tool_frame(PB, d, (0, -1, 0)), rough=0.7)
# сеть в руках, улов, сеть на воде
u.ellipsoid("net_bundle", (0.13, 0.09, 0.09), P["HA"]["R"] + V((0.1, -0.1, -0.05)), NET, "net")
for j in range(2):
    base = P["HA"]["L"] + V((0.04 * (j - 0.5), -0.05, -0.12))
    u.ellipsoid(f"catch{j}", (0.03, 0.04, 0.11), base, FISH, "fish", u=10, v=6, rough=0.35)
    u.cone(f"catch_tail{j}", base - V((0, 0, 0.10)), base - V((0, 0, 0.15)), 0.03, FISH_DARK, "fish", segs=4)
u.disc("net_water", NET_CAST, (0, 0, 1), 0.55, 0.01, NET, "net_cast", sides=24, rough=0.9)
for r_ in (0.20, 0.38, 0.54):
    u.ring(f"net_ring{int(r_ * 100)}_", NET_CAST + V((0, 0, 0.012)), r_, 0.008, NET_KNOT, "net_cast", segs=16)
for i in range(6):
    a = math.pi * i / 6
    dd = V((math.cos(a), math.sin(a), 0)) * 0.54
    u.limb(f"net_spoke{i}", NET_CAST - dd + V((0, 0, 0.012)), NET_CAST + dd + V((0, 0, 0.012)), 0.007, NET_KNOT,
           "net_cast", overlap=0.02, u=6, v=4)

u.stage(radius=6.0, water=True)
u.renders(closeup_center=(0, 0.45, 1.20))

G = aot.merge
SHOW = lambda *names: {"scale": {n: (1.0 if n in names else HIDDEN) for n in ("net", "fish", "net_cast", "paddle")}}


def bob(p, amp=1.0):
    return {"rot": {"canoe": (1.2 * amp * math.sin(p), 2.2 * amp * math.cos(p), 0)},
            "loc": {"canoe": (0, 0, 0.02 * amp * math.sin(2 * p))}}


u.clip("idle", [(i * 12, G(bob(2 * math.pi * i / 4), {"rot": {"spine": (2 * math.sin(2 * math.pi * i / 4), 0, 0)}}))
                for i in range(4)], loop=True)
u.clip("walk", [(i * 3, G(bob(2 * math.pi * i / 8, 0.6), aot.arms_x(-30 * math.cos(2 * math.pi * i / 8)),
                          {"rot": {"spine": (10 * math.cos(2 * math.pi * i / 8), 0, -6 * math.sin(2 * math.pi * i / 8))}}))
                for i in range(8)], loop=True)
ARMS = lambda a: aot.arms_x(a)
u.clip("gather_food", [
    (0, G(SHOW("net"), ARMS(-30), {"rot": {"spine": (10, 0, 0)}})),
    (5, G(SHOW("net"), ARMS(35), {"rot": {"spine": (-12, 0, 20)}})),
    (9, G(SHOW("net"), ARMS(-85), {"rot": {"spine": (20, 0, -10)}})),
    (10, G(SHOW("net_cast"), ARMS(-85), {"rot": {"spine": (20, 0, -10)}})),
    (16, G(SHOW("net_cast"), ARMS(-20), {"rot": {"spine": (-10, 0, 0)}, "scale": {"net_cast": 0.6},
                                         "loc": {"net_cast": (0, 0.45, 0.02)}})),
    (21, G(SHOW("fish"), ARMS(-60), {"rot": {"spine": (0, 0, 0)}})),
], loop=True, end=24)
u.clip("death", [
    (0, {}),
    (4, {"rot": {"canoe": (0, 14, 0), "spine": (-20, 0, -20)}, "loc": {"canoe": (0, 0, -0.05)}}),
    (8, {"rot": {"canoe": (6, 28, 0), "spine": (-25, 0, -30)}, "loc": {"canoe": (0, 0, -0.25)}}),
    (13, {"rot": {"canoe": (12, 40, 0), "spine": (-30, 0, -40)}, "loc": {"canoe": (0, 0, -0.60)}}),
    (19, {"rot": {"canoe": (18, 48, 0), "spine": (-30, 0, -45)}, "loc": {"canoe": (0, 0, -1.10)}}),
    (25, {"rot": {"canoe": (20, 50, 0), "spine": (-30, 0, -45)}, "loc": {"canoe": (0, 0, -1.70)}}),
], loop=False)
u.thumbnails()
u.save_and_export()
