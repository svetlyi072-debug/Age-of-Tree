r"""Ладья (Скандинавы, Порт): боевой корабль.

Запуск: .\blender\run.ps1 blender\units\scandinavians\longship.py
GDD: 250 HP, 15–20 колющего, дальность 8 клеток, точность 70%, скорость 3.5.
Образ: длинный корпус внакрой, резная голова дракона на носу и завиток на корме, ряд круглых
расписных щитов по бортам, одна мачта с красно-белым полосатым парусом, по пять вёсел на борт,
рулевое весло по правому борту, два лучника на палубе (они и дают дальнюю атаку).

Кости: ship, mast, sail, oar.L0-4/R0-4, archerN_body / archerN_bow / archerN_draw / archerN_arrow.
Стрела при выстреле прячется (HIDDEN), летит отдельная модель godot/assets/models/scandinavians/arrow/arrow.glb.
Ватерлиния — z = 0.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V, HIDDEN

WOOD, WOOD_IN, WOOD_DARK, WOOD_LIGHT = "#7e5128", "#a5764a", "#4e3016", "#b0844e"
SAIL_RED, SAIL_WHITE, ROPE, PAINT, GOLD, FANG = "#a8302a", "#ece3cf", "#d8c8a0", "#9e2b25", "#d4a63a", "#efeadf"
SHIELDS = ["#9e2b25", "#d9a73a", "#2f4f8a", "#e9e2cf"]
SKIN, SKIN_DARK, BEARD = "#eeb091", "#d8917a", "#8a5a30"
MAIL, HELM, TROUSERS, TUNIC, BOOT = "#878d94", "#9aa1a8", "#4d5a48", "#8e3b2a", "#4a2e1a"
METAL, METAL_EDGE, DARK = "#8d949c", "#d5dade", "#1d1410"

L, BEAM, GUN, KEEL, SHEER = 4.4, 1.05, 0.28, -0.30, 0.55


def sec(t):
    return aot.hull_section(t, BEAM, GUN, KEEL, SHEER)


def arrow_model(u, prefix, start, end, bone, r=0.01):
    start, end = V(start), V(end)
    d = (end - start).normalized()
    u.limb(f"{prefix}_shaft", start, end - d * 0.05, r, WOOD_LIGHT, bone, overlap=0.1, u=6, v=4)
    u.cone(f"{prefix}_tip", end - d * 0.06, end, r * 2.2, METAL, bone, segs=5)
    frame = aot.tool_frame(start, d, (0, 0, 1))
    for i, ang in enumerate((0, 120, 240)):
        u.slab(f"{prefix}_fletch{i}", [(0.0, 0.0), (0.03, 0.015), (0.03, 0.08), (0.0, 0.065)], 0.004, SAIL_WHITE, bone,
               frame @ aot.rot_m((0, 0, ang)), rough=0.8)


u = aot.Unit("longship", "scandinavians")
u.view_center, u.view_scale = V((0, 0, 0.90)), 6.4
u.death_view = dict(center=(0, 0, 0.2), scale=6.8)

# ---------------------------------------------------------------- ключевые точки (нос в -Y)
OAR_T = (-0.44, -0.22, 0.0, 0.22, 0.44)
OARS = {}
for s, sx in (("L", 1), ("R", -1)):
    for i, t in enumerate(OAR_T):
        w, zg, _ = sec(t)
        y = t * L / 2
        OARS[f"{s}{i}"] = (V((sx * w, y, zg - 0.10)), V((sx * (w + 1.35), y + 0.15, -0.05)))
ARCHERS = [V((0.18, -0.45, -0.08)), V((-0.20, -1.10, -0.08))]  # оба перед парусом, чтобы с RTS-камеры их было видно
MAST = V((0, 0.15, 0))

bones = {
    "root": ((0, 0, 0), (0, 0, 0.1), None),
    "ship": ((0, 0, 0), (0, -0.5, 0), "root"),
    "mast": (MAST, MAST + V((0, 0, 2.9)), "ship"),
    "sail": (MAST + V((0, 0, 2.62)), MAST + V((0, 0, 1.30)), "mast"),
}
for k, (pivot, blade) in OARS.items():
    bones[f"oar.{k}"] = (pivot, blade, "ship")
for n, b in enumerate(ARCHERS):
    bones[f"archer{n}_body"] = (b, b + V((0, 0, 1.0)), "ship")
    bones[f"archer{n}_bow"] = (b + V((0.17, 0, 1.20)), b + V((0.20, -0.45, 1.25)), f"archer{n}_body")
    bones[f"archer{n}_draw"] = (b + V((-0.17, 0, 1.20)), b + V((0.04, -0.12, 1.25)), f"archer{n}_body")
    bones[f"archer{n}_arrow"] = (b + V((0.06, -0.10, 1.25)), b + V((0.20, -0.70, 1.25)), f"archer{n}_draw")
u.rig(bones)

# ---------------------------------------------------------------- корпус, штевни, палуба
u.hull("hull", L, BEAM, GUN, KEEL, WOOD, "ship", inner_color=WOOD_IN, sheer=SHEER, stations=24,
       strake_color=WOOD_DARK, strakes=(0.18, 0.33, 0.48))
u.rbox("deck", (0.55, 2.8, 0.04), (0, -0.05, -0.10), WOOD_LIGHT, "ship", roundness=0.4)
for i, y in enumerate((-1.0, -0.2, 0.55, 1.3)):  # банки гребцов
    w, zg, _ = sec(y / (L / 2))
    u.rbox(f"thwart{i}", (2 * w - 0.08, 0.10, 0.04), (0, y, 0.02), WOOD_DARK, "ship", roundness=0.4)

# голова дракона на носу
prow = [V((0, -2.20, 0.83)), V((0, -2.32, 1.12)), V((0, -2.33, 1.40)), V((0, -2.40, 1.62))]
for i, (a, b) in enumerate(zip(prow, prow[1:])):
    u.limb(f"prow{i}", a, b, 0.07 - 0.005 * i, WOOD_DARK, "ship", overlap=0.4)
    u.limb(f"prow_paint{i}", a + V((0, -0.05, 0)), b + V((0, -0.05, 0)), 0.035, PAINT, "ship", overlap=0.3, u=8, v=6)
u.ellipsoid("dragon_head", (0.09, 0.17, 0.10), (0, -2.52, 1.70), WOOD_DARK, "ship", rot=(-10, 0, 0))
u.ellipsoid("dragon_snout", (0.07, 0.12, 0.05), (0, -2.67, 1.71), WOOD_DARK, "ship")
u.rbox("dragon_jaw", (0.10, 0.17, 0.03), (0, -2.63, 1.62), PAINT, "ship", rot=(15, 0, 0), roundness=0.6)
for s, x in (("L", 0.07), ("R", -0.07)):
    u.ellipsoid(f"dragon_eye.{s}", (0.022, 0.022, 0.022), (x, -2.56, 1.76), GOLD, "ship", u=8, v=6, rough=0.35)
    u.cone(f"dragon_horn.{s}", (x * 0.8, -2.45, 1.78), (x * 1.3, -2.30, 1.95), 0.03, WOOD_LIGHT, "ship", segs=5)
    for j in range(2):
        u.cone(f"dragon_fang{j}.{s}", (x * 0.6, -2.70 + 0.05 * j, 1.67), (x * 0.6, -2.70 + 0.05 * j, 1.61), 0.012,
               FANG, "ship", segs=4)
# завиток на корме
stern = [V((0, 2.20, 0.83)), V((0, 2.33, 1.12)), V((0, 2.32, 1.40)), V((0, 2.20, 1.58)), V((0, 2.08, 1.52))]
for i, (a, b) in enumerate(zip(stern, stern[1:])):
    u.limb(f"stern{i}", a, b, 0.065 - 0.008 * i, WOOD_DARK, "ship", overlap=0.4)
u.ellipsoid("stern_knob", (0.04, 0.04, 0.04), stern[-1], WOOD_DARK, "ship")
# рулевое весло по правому борту
u.limb("steer_shaft", V((-0.45, 1.85, 0.60)), V((-0.55, 2.10, -0.10)), 0.03, WOOD_LIGHT, "ship", overlap=0.2)
u.slab("steer_blade", [(-0.05, -0.32), (0.06, -0.32), (0.09, 0.0), (-0.05, 0.0)], 0.03, WOOD_LIGHT, "ship",
       aot.tool_frame(V((-0.55, 2.10, -0.10)), V((-0.10, 0.25, -0.70)), (0, 1, 0)))

# щиты по бортам
for s, sx in (("L", 1), ("R", -1)):
    for i, t in enumerate((-0.62, -0.42, -0.21, 0.0, 0.21, 0.42, 0.62)):
        w, zg, _ = sec(t)
        c, n = V((sx * (w + 0.025), t * L / 2, zg - 0.07)), V((sx, 0, 0.15))
        u.disc(f"shield{i}.{s}", c, n, 0.14, 0.03, SHIELDS[(i + (0 if sx > 0 else 2)) % 4], "ship", sides=16)
        u.ellipsoid(f"shield_boss{i}.{s}", (0.035, 0.035, 0.035), c + n.normalized() * 0.02, METAL, "ship",
                    u=8, v=6, rough=0.45)

# вёсла
for k, (pivot, blade) in OARS.items():
    d = (blade - pivot).normalized()
    u.limb(f"oar_shaft.{k}", pivot - d * 0.35, blade - d * 0.25, 0.022, WOOD_LIGHT, f"oar.{k}", overlap=0.1, u=8, v=6)
    u.slab(f"oar_blade.{k}", [(-0.05, -0.32), (0.05, -0.32), (0.07, 0.02), (-0.07, 0.02)], 0.016, WOOD_LIGHT,
           f"oar.{k}", aot.tool_frame(blade, d, (0, 0, 1)), rough=0.7)

# мачта, рей, полосатый парус, ванты
u.limb("mast", MAST + V((0, 0, -0.25)), MAST + V((0, 0, 2.95)), 0.055, WOOD_DARK, "mast", overlap=0.05)
u.cone("vane", MAST + V((0, 0, 2.95)), MAST + V((0, -0.18, 3.05)), 0.04, GOLD, "mast", segs=4)
for i, end in enumerate((V((0, -2.15, 0.85)), V((0, 2.15, 0.85)))):
    u.limb(f"stay{i}", MAST + V((0, 0, 2.88)), end, 0.01, ROPE, "mast", overlap=0.02, u=6, v=4)
u.limb("yard", V((-1.08, 0.10, 2.62)), V((1.08, 0.10, 2.62)), 0.04, WOOD_DARK, "sail", overlap=0.05)
for i in range(5):
    u.rbox(f"sail{i}", (0.40, 0.025, 1.28), (-0.80 + 0.40 * i, 0.12, 1.96), SAIL_RED if i % 2 == 0 else SAIL_WHITE,
           "sail", roundness=0.3, rough=0.9)
u.limb("sail_foot", V((-1.0, 0.14, 1.32)), V((1.0, 0.14, 1.32)), 0.015, ROPE, "sail", overlap=0.05, u=6, v=4)

# лучники
for n, b in enumerate(ARCHERS):
    body, bow, draw, arrow = (f"archer{n}_{p}" for p in ("body", "bow", "draw", "arrow"))
    for s, x in (("L", 0.08), ("R", -0.08)):
        u.limb(f"a{n}_leg.{s}", b + V((x, 0, 0.78)), b + V((x * 1.1, 0, 0.08)), 0.07, TROUSERS, body)
        u.rbox(f"a{n}_boot.{s}", (0.10, 0.20, 0.09), b + V((x * 1.1, -0.04, 0.04)), BOOT, body, roundness=0.6)
    u.ellipsoid(f"a{n}_torso", (0.17, 0.12, 0.23), b + V((0, 0, 1.02)), MAIL, body, rough=0.55)
    u.ellipsoid(f"a{n}_belt", (0.16, 0.115, 0.03), b + V((0, 0, 0.84)), BOOT, body, u=16)
    u.ellipsoid(f"a{n}_head", (0.11, 0.105, 0.12), b + V((0, -0.01, 1.37)), SKIN, body)
    u.ellipsoid(f"a{n}_helm_band", (0.118, 0.113, 0.02), b + V((0, -0.01, 1.41)), METAL, body, u=16, rough=0.45)
    u.cone(f"a{n}_helmet", b + V((0, -0.01, 1.41)), b + V((0, -0.01, 1.59)), 0.115, HELM, body, segs=10)
    u.ellipsoid(f"a{n}_beard", (0.08, 0.05, 0.06), b + V((0, -0.09, 1.30)), BEARD, body)
    u.ellipsoid(f"a{n}_nose", (0.022, 0.025, 0.03), b + V((0, -0.115, 1.36)), SKIN_DARK, body, u=8, v=6)
    for s, x in (("L", 0.04), ("R", -0.04)):
        u.ellipsoid(f"a{n}_eye.{s}", (0.014, 0.008, 0.013), b + V((x, -0.105, 1.385)), DARK, body, u=8, v=6)
    # лук в левой руке, вытянутой вперёд
    sh, hand = b + V((0.17, 0, 1.20)), b + V((0.20, -0.45, 1.25))
    u.limb(f"a{n}_bowarm", sh, hand, 0.045, TUNIC, bow)
    u.ellipsoid(f"a{n}_bowfist", (0.045, 0.045, 0.045), hand, SKIN, bow)
    arc = [b + V((0.20, -0.42, 1.66)), b + V((0.20, -0.49, 1.42)), hand + V((0, -0.04, 0)),
           b + V((0.20, -0.49, 1.08)), b + V((0.20, -0.42, 0.84))]
    for i, (p, q) in enumerate(zip(arc, arc[1:])):
        u.limb(f"a{n}_bow{i}", p, q, 0.018, WOOD_DARK, bow, overlap=0.3, u=8, v=6)
    u.limb(f"a{n}_string", arc[0], arc[-1], 0.005, ROPE, bow, overlap=0.0, u=6, v=4)
    # правая рука натягивает тетиву, в ней стрела
    sh2, elbow, hand2 = b + V((-0.17, 0, 1.20)), b + V((-0.15, 0.05, 1.14)), b + V((0.04, -0.12, 1.25))
    u.limb(f"a{n}_drawarm_up", sh2, elbow, 0.045, TUNIC, draw)
    u.limb(f"a{n}_drawarm_lo", elbow, hand2, 0.042, TUNIC, draw)
    u.ellipsoid(f"a{n}_drawfist", (0.045, 0.045, 0.045), hand2, SKIN, draw)
    arrow_model(u, f"a{n}_arrow", b + V((0.06, -0.10, 1.25)), b + V((0.20, -0.70, 1.25)), arrow)

# ---------------------------------------------------------------- рендер позы покоя
u.stage(radius=9.0, water=True)
u.renders(closeup_center=(0, -2.10, 1.30))

# ---------------------------------------------------------------- анимации
G = aot.merge


def bob(p, amp=1.0):
    return {"rot": {"ship": (1.0 * amp * math.sin(p), 1.8 * amp * math.cos(p), 0), "sail": (2 * amp * math.sin(2 * p), 0, 0)},
            "loc": {"ship": (0, 0, 0.03 * amp * math.sin(2 * p))}}


def oars(sweep, dip):
    rot = {}
    for k in OARS:
        rot[f"oar.{k}"] = (0, dip, sweep) if k[0] == "L" else (0, -dip, -sweep)
    return {"rot": rot}


def archers(bow_x, draw_z, arrow_visible=True):
    pose = {"rot": {}, "scale": {}}
    for n in range(len(ARCHERS)):
        pose["rot"][f"archer{n}_bow"] = (bow_x, 0, 0)
        pose["rot"][f"archer{n}_draw"] = (bow_x, 0, draw_z)
        if not arrow_visible:
            pose["scale"][f"archer{n}_arrow"] = HIDDEN
    return pose


u.clip("idle", [(i * 12, bob(2 * math.pi * i / 4)) for i in range(4)], loop=True)
u.clip("walk", [(i * 3, G(bob(2 * math.pi * i / 8, 0.7), oars(-22 * math.cos(2 * math.pi * i / 8), 9 * math.sin(2 * math.pi * i / 8))))
                for i in range(8)], loop=True)
u.clip("attack", [  # лучники поднимают луки, натягивают, стреляют
    (0, {}),
    (5, G(bob(0.5, 0.4), archers(-18, -14))),        # прицел вверх, тетива натянута
    (9, G(bob(1.0, 0.4), archers(-18, 6))),          # выстрел
    (10, G(bob(1.1, 0.4), archers(-18, 6, False))),  # стрелы летят
    (15, G(bob(1.6, 0.4), archers(-6, 0, False))),   # опускают луки
], loop=True, end=20)                                 # кадр 20: новые стрелы на тетиве
u.clip("death", [  # кренится, мачта падает, корабль уходит под воду
    (0, {}),
    (4, {"rot": {"ship": (0, 10, 0), "mast": (0, 8, 0)}, "loc": {"ship": (0, 0, -0.08)}}),
    (9, {"rot": {"ship": (4, 20, 0), "mast": (0, 25, 0)}, "loc": {"ship": (0, 0, -0.35)}}),
    (14, {"rot": {"ship": (8, 28, 0), "mast": (0, 45, 0)}, "loc": {"ship": (0, 0, -0.85)}}),
    (20, {"rot": {"ship": (12, 34, 0), "mast": (0, 55, 0)}, "loc": {"ship": (0, 0, -1.60)}}),
    (26, {"rot": {"ship": (14, 36, 0), "mast": (0, 58, 0)}, "loc": {"ship": (0, 0, -2.60)}}),
], loop=False)

u.thumbnails()
u.save_and_export()

# ---------------------------------------------------------------- отдельная модель: стрела (центр в середине)
p = aot.Unit("arrow", "scandinavians")
p.single_bone_rig()
arrow_model(p, "arrow", (0, 0.32, 0), (0, -0.32, 0), "root", r=0.012)
p.save_and_export()
