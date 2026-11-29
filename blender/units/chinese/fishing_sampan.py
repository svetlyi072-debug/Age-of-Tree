r"""Рыбацкий сампан (Китайцы, Порт): добывает еду в рыбных местах.

Запуск: .\blender\run.ps1 blender\units\chinese\fishing_sampan.py
GDD: 50 HP, скорость 1, атаки нет.
Образ: небольшая лодка с плоским носом и навесом из плетёных бамбуковых циновок, рыбак в конической шляпе
стоит с длинным кормовым веслом, сеть и корзины с рыбой, на носу сидит чёрный баклан.
Анимации: idle, walk (кормовое весло раскачивается из стороны в сторону), gather_food (сеть), death (тонет).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V, HIDDEN

HULL, HULL_IN, MAT, MAT_RIB = "#7e5128", "#9a6a3c", "#c9a86a", "#8f7440"
NET, NET_KNOT, WICKER, FISH, FISH_DARK = "#b9ab88", "#6a5c48", "#b08a50", "#b9c3cc", "#6f7d8a"
L, BEAM, GUN, KEEL = 2.4, 0.85, 0.16, -0.18
DZ, DY = -0.12, 0.85
NET_CAST = V((0.0, -1.75, 0.02))

u = aot.Unit("fishing_sampan", "chinese")
u.view_center, u.view_scale = V((0, 0.1, 0.5)), 3.8
u.death_view = dict(center=(0, 0, 0.0), scale=3.8)

H, PIV, BL = V((-0.40, 0.62, 0.98)), V((-0.25, 1.20, 0.30)), V((-0.15, 1.72, -0.12))
od = (BL - H).normalized()
shift = V((0, DY, DZ))
P = dict(SH={"L": V((0.24, 0.0, 1.36)) + shift, "R": V((-0.24, 0.0, 1.36)) + shift},
         EL={"L": V((0.10, -0.12, 1.10)) + shift, "R": V((-0.36, -0.05, 1.12)) + shift},
         HA={"L": H + od * 0.22, "R": H},
         HIP={"L": V((0.10, 0.0, 0.84)) + shift, "R": V((-0.10, 0.0, 0.84)) + shift},
         KN={"L": V((0.12, -0.04, 0.47)) + shift, "R": V((-0.12, 0.02, 0.47)) + shift},
         AN={"L": V((0.12, -0.02, 0.12)) + shift, "R": V((-0.12, 0.04, 0.12)) + shift})
bones = aot.humanoid_bones(P["SH"], P["EL"], P["HA"], P["HIP"], P["KN"], P["AN"], root_parent="boat", dz=DZ)
for name in ("hips", "spine", "neck", "head"):
    h, t, par = bones[name]
    bones[name] = (V(h) + V((0, DY, 0)), V(t) + V((0, DY, 0)), par)
bones["root"] = (V((0, DY, DZ)), V((0, DY, DZ + 0.1)), "boat")
bones.update({
    "boat_root": ((0, 0, 0), (0, 0, 0.1), None),
    "boat": ((0, 0, 0), (0, -0.3, 0), "boat_root"),
    "oar": (PIV, BL, "boat"),
    "net": (P["HA"]["R"], P["HA"]["R"] + V((0, -0.1, 0)), "hand.R"),
    "fish": (P["HA"]["L"], P["HA"]["L"] + V((0, -0.1, 0)), "hand.L"),
    "net_cast": (NET_CAST, NET_CAST + V((0, 0, 0.1)), "boat"),
})
u.rig(bones)
u.default_pose = {"scale": {"net": HIDDEN, "fish": HIDDEN, "net_cast": HIDDEN}}

# лодка, плоский нос, навес из циновок
u.hull("hull", L, BEAM, GUN, KEEL, HULL, "boat", inner_color=HULL_IN, sheer=0.12, keel_rise=0.4, strake_color=cn.WOOD_DARK,
       strakes=(0.25,))
u.rbox("bow_board", (0.42, 0.06, 0.20), (0, -1.12, 0.20), HULL, "boat", rot=(-15, 0, 0), roundness=0.4)
u.ellipsoid("canopy", (0.34, 0.42, 0.24), (0, -0.05, 0.12), MAT, "boat", rough=0.9)
for i, y in enumerate((-0.35, -0.12, 0.12, 0.35)):
    k = math.sqrt(max(0.0, 1 - ((y + 0.05) / 0.42) ** 2))
    u.ellipsoid(f"canopy_rib{i}", (0.34 * k + 0.007, 0.02, 0.24 * k + 0.007), (0, y, 0.12), MAT_RIB, "boat", u=20, v=8)
for i, (x, y) in enumerate(((0.14, -0.78), (-0.12, -0.80))):
    c = V((x, y, -0.04))
    u.ellipsoid(f"basket{i}", (0.10, 0.10, 0.07), c, WICKER, "boat")
    for j in range(2):
        u.ellipsoid(f"basket{i}_fish{j}", (0.03, 0.08, 0.03), c + V((0.04 * (j - 0.5), 0, 0.06)), FISH, "boat", u=10, v=6, rough=0.35)
# баклан на носу
cb = V((0.0, -1.02, 0.36))
u.ellipsoid("cormorant", (0.06, 0.11, 0.07), cb, "#1c1e22", "boat")
u.limb("cormorant_neck", cb + V((0, -0.06, 0.03)), cb + V((0, -0.10, 0.17)), 0.025, "#1c1e22", "boat", overlap=0.3)
u.ellipsoid("cormorant_head", (0.03, 0.045, 0.03), cb + V((0, -0.12, 0.19)), "#1c1e22", "boat")
u.cone("cormorant_beak", cb + V((0, -0.15, 0.19)), cb + V((0, -0.21, 0.17)), 0.012, "#c9a050", "boat", segs=5)
u.ellipsoid("cormorant_throat", (0.02, 0.02, 0.02), cb + V((0, -0.13, 0.17)), "#e0c070", "boat", u=8, v=6)
# рыбак
cn.body(u, P, torso="#5f748c", robe="#5f748c", trousers="#6e7b88", boots=cn.STRAW, belt=cn.WOOD_DARK, lower_arm=cn.SKIN,
        dz=DZ, dy=DY)
cn.helmet(u, "straw", dz=DZ, dy=DY)
# длинное кормовое весло
u.limb("oar_shaft", H - od * 0.05, BL - od * 0.25, 0.022, cn.WOOD, "oar", overlap=0.1, u=8, v=6)
u.slab("oar_blade", [(-0.07, -0.32), (0.07, -0.32), (0.08, 0.02), (-0.08, 0.02)], 0.02, cn.WOOD, "oar",
       aot.tool_frame(BL, od, (1, 0, 0)), rough=0.7)
u.rbox("oar_pin", (0.05, 0.05, 0.08), PIV, cn.WOOD_DARK, "boat", roundness=0.5)
# сеть и улов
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
    u.limb(f"net_spoke{i}", NET_CAST - dd + V((0, 0, 0.012)), NET_CAST + dd + V((0, 0, 0.012)), 0.007, NET_KNOT, "net_cast",
           overlap=0.02, u=6, v=4)

u.stage(radius=6.0, water=True)
u.renders(closeup_center=(0, 0.6, 1.10))
G = aot.merge
SHOW = lambda *names: {"scale": {n: (1.0 if n in names else HIDDEN) for n in ("net", "fish", "net_cast", "oar")}}


def bob(p, amp=1.0):
    return {"rot": {"boat": (1.2 * amp * math.sin(p), 2.0 * amp * math.cos(p), 0)},
            "loc": {"boat": (0, 0, 0.02 * amp * math.sin(2 * p))}}


u.clip("idle", [(i * 12, G(bob(2 * math.pi * i / 4), {"rot": {"spine": (2 * math.sin(2 * math.pi * i / 4), 0, 0)}}))
                for i in range(4)], loop=True)
u.clip("walk", [(i * 3, G(bob(2 * math.pi * i / 8, 0.6),
                          {"rot": {"oar": (0, 0, 16 * math.sin(2 * math.pi * i / 8)),
                                   "spine": (4, 0, -8 * math.sin(2 * math.pi * i / 8))}}))
                for i in range(8)], loop=True)
ARMS = aot.arms_x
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
    (4, {"rot": {"boat": (0, 14, 0), "spine": (-20, 0, -20)}, "loc": {"boat": (0, 0, -0.05)}}),
    (8, {"rot": {"boat": (6, 28, 0), "spine": (-25, 0, -30)}, "loc": {"boat": (0, 0, -0.25)}}),
    (13, {"rot": {"boat": (12, 38, 0), "spine": (-30, 0, -40)}, "loc": {"boat": (0, 0, -0.60)}}),
    (19, {"rot": {"boat": (18, 45, 0), "spine": (-30, 0, -45)}, "loc": {"boat": (0, 0, -1.10)}}),
    (25, {"rot": {"boat": (20, 48, 0), "spine": (-30, 0, -45)}, "loc": {"boat": (0, 0, -1.70)}}),
], loop=False)
u.thumbnails()
u.save_and_export()
