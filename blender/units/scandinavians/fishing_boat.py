r"""Рыбацкая лодка (Скандинавы, Порт): добывает еду в рыбных местах.

Запуск: .\blender\run.ps1 blender\units\scandinavians\fishing_boat.py
GDD: 50 HP, скорость 1, атаки нет.
Образ: небольшая открытая лодка, обшитая внакрой, простой резной нос, рыбак в шерстяной шапке
на банке, сеть, корзины с рыбой, моток верёвки, два весла.

Анимации: idle (покачивание), walk (рыбак гребёт), gather_food (бросок сети, сеть на воде,
вытягивание с уловом), death (лодка тонет). Ватерлиния — z = 0.
Кости-«переключатели»: net (сеть в руках), fish (улов в руках), net_cast (сеть на воде) —
показываются только в gather_food, в остальных клипах сжаты в HIDDEN.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V, HIDDEN

WOOD, WOOD_IN, WOOD_DARK, WOOD_LIGHT = "#8a5a2e", "#a5764a", "#5e3a1c", "#b0844e"
SKIN, SKIN_DARK, BEARD = "#eeb091", "#d8917a", "#a89070"
TUNIC, TROUSERS, CAP, BOOT, LEATHER = "#6b7a5a", "#5a4a3a", "#3f5f8f", "#4a2e1a", "#3a2414"
NET, NET_KNOT, WICKER, ROPE, FISH, FISH_DARK = "#a89a7a", "#5e5040", "#b08a50", "#d8c8a0", "#b9c3cc", "#6f7d8a"
DARK = "#1d1410"

L, BEAM, GUN, KEEL, SHEER = 2.2, 0.80, 0.18, -0.20, 0.22

u = aot.Unit("fishing_boat", "scandinavians")
u.view_center, u.view_scale = V((0, 0, 0.20)), 3.2
u.death_view = dict(center=(0, 0, 0.0), scale=3.4)

# ---------------------------------------------------------------- ключевые точки (нос в -Y)
SH = {"L": V((0.17, 0.28, 0.50)), "R": V((-0.17, 0.28, 0.50))}
EL = {"L": V((0.26, 0.14, 0.36)), "R": V((-0.26, 0.14, 0.36))}
HA = {"L": V((0.15, 0.0, 0.28)), "R": V((-0.15, 0.0, 0.28))}       # на рукоятях вёсел
OARLOCK = {"L": V((0.38, 0.05, 0.18)), "R": V((-0.38, 0.05, 0.18))}
BLADE = {"L": V((1.05, 0.15, -0.03)), "R": V((-1.05, 0.15, -0.03))}
NET_CAST = V((0, -1.65, 0.02))

bones = {
    "root": ((0, 0, 0), (0, 0, 0.1), None),
    "boat": ((0, 0, 0), (0, -0.3, 0), "root"),
    "fisher": ((0, 0.28, 0.10), (0, 0.28, 0.48), "boat"),
    "head": ((0, 0.27, 0.52), (0, 0.27, 0.80), "fisher"),
    "net_cast": (NET_CAST, NET_CAST + V((0, 0, 0.1)), "boat"),
}
for s in ("L", "R"):
    bones[f"upperarm.{s}"] = (SH[s], EL[s], "fisher")
    bones[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
    bones[f"hand.{s}"] = (HA[s], HA[s] + V((0, -0.06, 0)), f"forearm.{s}")
    bones[f"oar.{s}"] = (OARLOCK[s], BLADE[s], "boat")
bones["net"] = (HA["R"], HA["R"] + V((0, -0.1, 0)), "hand.R")
bones["fish"] = (HA["L"], HA["L"] + V((0, -0.1, 0)), "hand.L")
u.rig(bones)
u.default_pose = {"scale": {"net": HIDDEN, "fish": HIDDEN, "net_cast": HIDDEN}}

# ---------------------------------------------------------------- лодка
u.hull("hull", L, BEAM, GUN, KEEL, WOOD, "boat", inner_color=WOOD_IN, sheer=SHEER, strake_color=WOOD_DARK)
for i, p in enumerate([V((0, -1.10, 0.40)), V((0, -1.17, 0.54)), V((0, -1.12, 0.64))][:-1]):  # завиток на носу
    q = [V((0, -1.17, 0.54)), V((0, -1.12, 0.64))][i]
    u.limb(f"prow{i}", p, q, 0.035, WOOD_DARK, "boat", overlap=0.4)
u.ellipsoid("prow_knob", (0.04, 0.04, 0.04), (0, -1.11, 0.65), WOOD_DARK, "boat")
u.limb("stern_post", V((0, 1.10, 0.40)), V((0, 1.15, 0.53)), 0.033, WOOD_DARK, "boat", overlap=0.4)
u.rbox("floor", (0.40, 1.40, 0.02), (0, 0.0, -0.13), WOOD_LIGHT, "boat", roundness=0.4)
u.rbox("thwart_aft", (0.66, 0.12, 0.04), (0, 0.28, 0.06), WOOD_DARK, "boat", roundness=0.4)
u.rbox("thwart_fore", (0.58, 0.10, 0.04), (0, -0.45, 0.06), WOOD_DARK, "boat", roundness=0.4)
for s in ("L", "R"):
    u.rbox(f"oarlock.{s}", (0.04, 0.04, 0.07), OARLOCK[s] + V((0, 0, 0.02)), WOOD_DARK, "boat", roundness=0.5)

# груз: куча сети с поплавками, корзины с рыбой, моток верёвки
u.ellipsoid("net_pile", (0.20, 0.16, 0.06), (0, -0.62, -0.06), NET, "boat")
for i in range(5):
    a = 2 * math.pi * i / 5
    u.ellipsoid(f"net_pile_knot{i}", (0.022, 0.022, 0.018), (0.13 * math.cos(a), -0.62 + 0.10 * math.sin(a), -0.02),
                NET_KNOT, "boat", u=8, v=6)
for k, x in enumerate((0.18, -0.18)):
    c = V((x, 0.66, -0.03))
    u.ellipsoid(f"basket{k}", (0.12, 0.12, 0.08), c, WICKER, "boat")
    for j in range(3):
        u.ellipsoid(f"basket{k}_fish{j}", (0.03, 0.09, 0.03), c + V((0.05 * (j - 1), 0.0, 0.07)), FISH, "boat",
                    rot=(0, 0, 25 * (j - 1)), u=10, v=6, rough=0.35)
u.ellipsoid("rope_coil", (0.09, 0.09, 0.03), (-0.2, -0.22, -0.09), ROPE, "boat", u=14, v=6)

# вёсла: древко от рукояти через уключину, плоская лопасть
for s in ("L", "R"):
    d = (BLADE[s] - OARLOCK[s]).normalized()
    handle = OARLOCK[s] - d * 0.25
    u.limb(f"oar_shaft.{s}", handle, BLADE[s] - d * 0.2, 0.02, WOOD_LIGHT, f"oar.{s}", overlap=0.1)
    u.slab(f"oar_blade.{s}", [(-0.05, -0.28), (0.05, -0.28), (0.07, 0.02), (-0.07, 0.02)], 0.016, WOOD_LIGHT,
           f"oar.{s}", aot.tool_frame(BLADE[s], d, (0, 0, 1)), rough=0.7)

# ---------------------------------------------------------------- рыбак
u.ellipsoid("pelvis", (0.15, 0.13, 0.09), (0, 0.28, 0.14), TROUSERS, "fisher")
u.ellipsoid("torso", (0.17, 0.13, 0.19), (0, 0.28, 0.36), TUNIC, "fisher")
u.ellipsoid("belt", (0.155, 0.12, 0.025), (0, 0.28, 0.24), LEATHER, "fisher", u=18)
for s, x in (("L", 0.08), ("R", -0.08)):
    knee, foot = V((x * 1.25, 0.02, 0.20)), V((x * 1.25, -0.05, -0.06))
    u.limb(f"thigh.{s}", V((x, 0.24, 0.14)), knee, 0.065, TROUSERS, "fisher")
    u.limb(f"shin.{s}", knee, foot, 0.055, TROUSERS, "fisher")
    u.rbox(f"boot.{s}", (0.10, 0.18, 0.08), foot + V((0, -0.04, -0.02)), BOOT, "fisher", roundness=0.6)
u.ellipsoid("head", (0.12, 0.115, 0.13), (0, 0.26, 0.64), SKIN, "head")
u.ellipsoid("cap", (0.13, 0.125, 0.07), (0, 0.27, 0.71), CAP, "head")
u.cone("cap_tip", (0, 0.30, 0.73), (0, 0.42, 0.80), 0.05, CAP, "head", segs=8)
u.ellipsoid("nose", (0.028, 0.03, 0.035), (0, 0.135, 0.63), SKIN_DARK, "head", u=10, v=8)
for s, x in (("L", 0.045), ("R", -0.045)):
    u.ellipsoid(f"eye.{s}", (0.017, 0.01, 0.016), (x, 0.15, 0.665), DARK, "head", u=8, v=6)
    u.ellipsoid(f"ear.{s}", (0.02, 0.03, 0.04), (x * 2.65, 0.26, 0.64), SKIN, "head", u=8, v=6)
u.ellipsoid("beard", (0.09, 0.06, 0.07), (0, 0.16, 0.56), BEARD, "head")
u.ellipsoid("mustache", (0.07, 0.03, 0.02), (0, 0.145, 0.60), BEARD, "head")
for s in ("L", "R"):
    u.ellipsoid(f"shoulder.{s}", (0.065, 0.065, 0.065), SH[s], TUNIC, f"upperarm.{s}")
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.055, TUNIC, f"upperarm.{s}")
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.045, SKIN, f"forearm.{s}")
    u.ellipsoid(f"fist.{s}", (0.045, 0.045, 0.045), HA[s], SKIN, f"hand.{s}")

# сеть и улов в руках, сеть на воде
u.ellipsoid("net_bundle", (0.13, 0.09, 0.09), (0, -0.08, 0.30), NET, "net")
for j in range(2):
    u.ellipsoid(f"catch{j}", (0.03, 0.04, 0.11), HA["L"] + V((0.04 * (j - 0.5), -0.05, -0.12)), FISH, "fish",
                u=10, v=6, rough=0.35)
    u.cone(f"catch_tail{j}", HA["L"] + V((0.04 * (j - 0.5), -0.05, -0.22)), HA["L"] + V((0.04 * (j - 0.5), -0.05, -0.27)),
           0.03, FISH_DARK, "fish", segs=4)
u.disc("net_water", NET_CAST, (0, 0, 1), 0.55, 0.01, NET, "net_cast", sides=24, rough=0.9)
for r_ in (0.20, 0.38, 0.54):  # верёвочные кольца ячеи
    u.ring(f"net_ring{int(r_ * 100)}_", NET_CAST + V((0, 0, 0.012)), r_, 0.008, NET_KNOT, "net_cast", segs=16)
for i in range(6):  # радиальные верёвки
    a = math.pi * i / 6
    d = V((math.cos(a), math.sin(a), 0)) * 0.54
    u.limb(f"net_spoke{i}", NET_CAST - d + V((0, 0, 0.012)), NET_CAST + d + V((0, 0, 0.012)), 0.007, NET_KNOT,
           "net_cast", overlap=0.02, u=6, v=4)
for i in range(8):
    a = 2 * math.pi * i / 8
    u.ellipsoid(f"net_float{i}", (0.03, 0.03, 0.025), NET_CAST + V((0.55 * math.cos(a), 0.55 * math.sin(a), 0.015)),
                WOOD_DARK, "net_cast", u=8, v=6)

# ---------------------------------------------------------------- рендер позы покоя
u.stage(radius=5.0, water=True)
u.renders(closeup_center=(0, 0.15, 0.40))

# ---------------------------------------------------------------- анимации
G = aot.merge
SHOW = lambda *names: {"scale": {n: (1.0 if n in names else HIDDEN) for n in ("net", "fish", "net_cast")}}


def bob(p, amp=1.0):
    return {"rot": {"boat": (1.5 * amp * math.sin(p), 2.0 * amp * math.cos(p), 0)},
            "loc": {"boat": (0, 0, 0.02 * amp * math.sin(2 * p))}}


u.clip("idle", [(i * 12, G(bob(2 * math.pi * i / 4), {"rot": {"fisher": (2 * math.sin(2 * math.pi * i / 4), 0, 0)}}))
                for i in range(4)], loop=True)


def oars(sweep, dip):
    return {"rot": {"oar.L": (0, dip, sweep), "oar.R": (0, -dip, -sweep)}}


row = []  # гребля: 8 поз, в проводке лопасти в воде и идут назад, на возврате подняты и идут вперёд
for i in range(8):
    p = 2 * math.pi * i / 8
    row.append((i * 3, G(bob(p, 0.6), oars(-25 * math.cos(p), 10 * math.sin(p)),
                         {"rot": {"fisher": (12 * math.cos(p), 0, 0), "upperarm.L": (-10 * math.cos(p), 0, 0),
                                  "upperarm.R": (-10 * math.cos(p), 0, 0)}})))
u.clip("walk", row, loop=True)

ARMS_UP = lambda a: {"rot": {"upperarm.L": (a, 0, 0), "upperarm.R": (a, 0, 0)}}
u.clip("gather_food", [  # бросок сети и вытягивание улова (6 поз)
    (0, G(SHOW("net"), ARMS_UP(-30), {"rot": {"fisher": (10, 0, 0)}})),
    (5, G(SHOW("net"), ARMS_UP(35), {"rot": {"fisher": (-12, 0, 20)}})),                    # замах
    (9, G(SHOW("net"), ARMS_UP(-85), {"rot": {"fisher": (20, 0, -10)}})),                   # бросок
    (10, G(SHOW("net_cast"), ARMS_UP(-85), {"rot": {"fisher": (20, 0, -10)}})),             # сеть легла на воду
    (16, G(SHOW("net_cast"), ARMS_UP(-20), {"rot": {"fisher": (-10, 0, 0), "forearm.L": (-40, 0, 0),
                                                     "forearm.R": (-40, 0, 0)},
                                            "scale": {"net_cast": 0.6}, "loc": {"net_cast": (0, 0.45, 0.02)}})),  # тянет
    (21, G(SHOW("fish"), ARMS_UP(-60), {"rot": {"fisher": (0, 0, 0)}})),                    # улов в руках
], loop=True, end=24)

u.clip("death", [  # лодка кренится, черпает воду и уходит под воду
    (0, {}),
    (4, {"rot": {"boat": (0, 12, 0), "fisher": (-20, 0, -20)}, "loc": {"boat": (0, 0, -0.05)}}),
    (8, {"rot": {"boat": (8, 25, 0), "fisher": (-25, 0, -30)}, "loc": {"boat": (0, 0, -0.20)}}),
    (13, {"rot": {"boat": (15, 35, 0), "fisher": (-30, 0, -35)}, "loc": {"boat": (0, 0, -0.45)}}),
    (19, {"rot": {"boat": (25, 40, 0), "fisher": (-30, 0, -40)}, "loc": {"boat": (0, 0, -0.80)}}),
    (25, {"rot": {"boat": (28, 42, 0), "fisher": (-30, 0, -40)}, "loc": {"boat": (0, 0, -1.20)}}),
], loop=False)

u.thumbnails()
u.save_and_export()
