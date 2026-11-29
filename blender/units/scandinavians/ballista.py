r"""Баллиста (Скандинавы, Осадная мастерская): осадное орудие без расчёта.

Запуск: .\blender\run.ps1 blender\units\scandinavians\ballista.py
GDD: 20–25 осадного/рубящего, дальний бой, +10 против зданий, скорость 1.
Образ: торсионная баллиста на низкой четырёхколёсной повозке, плечи в железных обоймах,
пучки скрученных жил, длинный болт с железным наконечником, резная голова дракона спереди.

Кости механизма:
  carriage            — повозка; wheel.FL/FR/BL/BR — колёса (вращаются вокруг оси X);
  turret              — станок с ложем (может поворачиваться для наводки, игре пригодится);
  arm.L / arm.R       — плечи лука, на них же половинки тетивы;
  slider, bolt        — ползун и болт; winch — ворот для взвода.
Выстрел: болт в ложе мгновенно прячется (HIDDEN), летит отдельная модель
godot/assets/models/scandinavians/ballista_bolt/ballista_bolt.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V, HIDDEN

WOOD, WOOD_DARK, WOOD_LIGHT = "#8a5a2e", "#5e3a1c", "#b0844e"
SINEW, ROPE, PAINT = "#c9b48a", "#d8c8a0", "#9e2b25"
METAL, METAL_DARK, METAL_EDGE, DARK, GOLD = "#8d949c", "#5f656c", "#d5dade", "#1d1410", "#d4a63a"


def bolt_model(u, prefix, start, end, bone):
    """Болт от хвоста start к острию end: древко, железный наконечник, три пера."""
    start, end = V(start), V(end)
    d = (end - start).normalized()
    u.limb(f"{prefix}_shaft", start, end - d * 0.10, 0.02, WOOD_LIGHT, bone, overlap=0.1)
    u.cone(f"{prefix}_tip", end - d * 0.12, end, 0.035, METAL, bone, segs=6)
    frame = aot.tool_frame(start, d, (0, 0, 1))
    for i, ang in enumerate((0, 120, 240)):
        u.slab(f"{prefix}_fletch{i}", [(0.0, 0.0), (0.06, 0.03), (0.06, 0.16), (0.0, 0.13)], 0.006, PAINT, bone,
               frame @ aot.rot_m((0, 0, ang)), rough=0.8)


u = aot.Unit("ballista", "scandinavians")
u.view_center, u.view_scale = V((0, -0.10, 0.55)), 2.6
u.death_view = dict(center=(0.1, -0.2, 0.35), scale=2.9)

# ---------------------------------------------------------------- скелет механизма (стреляет в -Y)
WHEELS = {"FL": V((0.44, -0.42, 0.22)), "FR": V((-0.44, -0.42, 0.22)),
          "BL": V((0.44, 0.42, 0.22)), "BR": V((-0.44, 0.42, 0.22))}
PIVOT = {"L": V((0.20, -0.45, 0.75)), "R": V((-0.20, -0.45, 0.75))}   # пучки жил: оси плеч
TIP = {"L": V((0.62, -0.25, 0.75)), "R": V((-0.62, -0.25, 0.75))}     # концы плеч во взведённом положении
NOCK = V((0, 0.20, 0.785))                                            # тетива оттянута к ползуну

bones = {
    "root": ((0, 0, 0), (0, 0, 0.1), None),
    "carriage": ((0, 0, 0.42), (0, -0.3, 0.42), "root"),
    "turret": ((0, 0, 0.55), (0, 0, 0.70), "carriage"),
    "slider": (NOCK, NOCK + V((0, -0.2, 0)), "turret"),
    "bolt": (V((0, 0.25, 0.82)), V((0, -0.90, 0.82)), "slider"),
    "winch": (V((0, 0.62, 0.70)), V((0.12, 0.62, 0.70)), "turret"),
}
for k, p in WHEELS.items():
    bones[f"wheel.{k}"] = (p, p + V((0.1 if p.x > 0 else -0.1, 0, 0)), "carriage")
for s in ("L", "R"):
    bones[f"arm.{s}"] = (PIVOT[s], TIP[s], "turret")
u.rig(bones)

# ---------------------------------------------------------------- повозка и колёса
u.rbox("platform", (0.66, 1.16, 0.08), (0, 0, 0.42), WOOD, "carriage", roundness=0.3)
for s, x in (("L", 0.36), ("R", -0.36)):
    u.rbox(f"side_beam.{s}", (0.08, 1.28, 0.13), (x, 0, 0.39), WOOD_DARK, "carriage", roundness=0.3)
    for i, y in enumerate((-0.42, 0.42)):
        u.rbox(f"bracket{i}.{s}", (0.10, 0.10, 0.16), (x, y, 0.30), METAL_DARK, "carriage", roundness=0.4, rough=0.5)
for i, y in enumerate((-0.42, 0.42)):
    u.prism(f"axle{i}", 0.03, -0.50, 0.50, 8, WOOD_DARK, "carriage",
            aot.Matrix.Translation((0, y, 0.22)) @ aot.rot_m((0, 90, 0)))
for k, p in WHEELS.items():
    b = f"wheel.{k}"
    out = V((1 if p.x > 0 else -1, 0, 0))
    u.disc(f"wheel_rim.{k}", p, out, 0.23, 0.05, METAL_DARK, b, sides=18, rough=0.5)
    u.disc(f"wheel.{k}", p + out * 0.004, out, 0.205, 0.06, WOOD, b, sides=18)
    for j, ang in enumerate((0, 90)):  # две перекрещенные спицы: колесо симметрично при повороте на 90°
        u.rbox(f"spoke{j}.{k}", (0.03, 0.40, 0.04), p + out * 0.035, WOOD_DARK, b, rot=(ang, 0, 0), roundness=0.4)
    u.ellipsoid(f"hub.{k}", (0.05, 0.05, 0.05), p + out * 0.04, METAL, b, rough=0.45)

# ---------------------------------------------------------------- станок, ложе, торсионная рама
u.rbox("post", (0.18, 0.18, 0.24), (0, 0, 0.56), WOOD_DARK, "turret", roundness=0.3)
u.rbox("stock", (0.16, 1.32, 0.11), (0, -0.02, 0.72), WOOD, "turret", roundness=0.3)
u.rbox("trough", (0.06, 1.10, 0.02), (0, -0.05, 0.778), WOOD_DARK, "turret", roundness=0.3)
for i, y in enumerate((-0.30, 0.10, 0.45)):
    u.rbox(f"stock_band{i}", (0.18, 0.04, 0.13), (0, y, 0.72), METAL_DARK, "turret", roundness=0.3, rough=0.5)
u.rbox("frame_top", (0.58, 0.13, 0.07), (0, -0.45, 0.97), WOOD_DARK, "turret", roundness=0.3)
u.rbox("frame_bottom", (0.58, 0.13, 0.07), (0, -0.45, 0.53), WOOD_DARK, "turret", roundness=0.3)
for s, x in (("L", 0.31), ("R", -0.31)):
    u.rbox(f"frame_post.{s}", (0.06, 0.12, 0.48), (x, -0.45, 0.75), WOOD_DARK, "turret", roundness=0.3)
    u.rbox(f"frame_cap_top.{s}", (0.10, 0.15, 0.04), (x, -0.45, 1.01), METAL, "turret", roundness=0.4, rough=0.45)
for s in ("L", "R"):
    p = PIVOT[s]
    u.limb(f"sinew.{s}", p - V((0, 0, 0.20)), p + V((0, 0, 0.20)), 0.06, SINEW, "turret", overlap=0.1)
    for j, dz in enumerate((-0.17, 0.0, 0.17)):
        u.ellipsoid(f"sinew_band{j}.{s}", (0.068, 0.068, 0.018), p + V((0, 0, dz)), METAL, "turret", u=14, v=6, rough=0.45)

# голова дракона под ложем спереди
u.ellipsoid("dragon_head", (0.075, 0.13, 0.075), (0, -0.74, 0.66), WOOD_DARK, "turret")
u.ellipsoid("dragon_snout", (0.05, 0.08, 0.045), (0, -0.86, 0.64), WOOD_DARK, "turret")
u.rbox("dragon_jaw", (0.08, 0.10, 0.02), (0, -0.84, 0.60), PAINT, "turret", roundness=0.6)
for s, x in (("L", 0.04), ("R", -0.04)):
    u.ellipsoid(f"dragon_eye.{s}", (0.015, 0.015, 0.015), (x * 1.3, -0.82, 0.69), GOLD, "turret", u=8, v=6, rough=0.35)
    u.cone(f"dragon_horn.{s}", (x, -0.70, 0.72), (x * 1.8, -0.60, 0.80), 0.02, WOOD_LIGHT, "turret", segs=5)

# ворот сзади
u.prism("winch_drum", 0.045, -0.14, 0.14, 10, WOOD, "winch", aot.Matrix.Translation((0, 0.62, 0.70)) @ aot.rot_m((0, 90, 0)))
for s, x in (("L", 0.16), ("R", -0.16)):
    for j, ang in enumerate((0, 90)):
        u.rbox(f"winch_handle{j}.{s}", (0.025, 0.025, 0.26), (x, 0.62, 0.70), WOOD_LIGHT, "winch",
               rot=(ang, 0, 0), roundness=0.5)
u.limb("winch_rope", V((0, 0.60, 0.74)), NOCK + V((0, 0.06, 0.0)), 0.012, ROPE, "slider", overlap=0.05)

# плечи и тетива (половинки тетивы едут вместе с плечами)
for s in ("L", "R"):
    u.limb(f"arm.{s}", PIVOT[s], TIP[s], 0.035, WOOD, f"arm.{s}", overlap=0.2)
    for j, t in enumerate((0.35, 0.7)):
        u.limb(f"arm_band{j}.{s}", PIVOT[s].lerp(TIP[s], t), PIVOT[s].lerp(TIP[s], t + 0.06), 0.04, METAL,
               f"arm.{s}", overlap=0.05)
    u.ellipsoid(f"arm_tip.{s}", (0.03, 0.03, 0.03), TIP[s], METAL, f"arm.{s}", rough=0.45)
    u.limb(f"string.{s}", TIP[s], NOCK, 0.008, ROPE, f"arm.{s}", overlap=0.02)

u.rbox("slider", (0.10, 0.20, 0.05), NOCK + V((0, 0.02, 0.0)), WOOD_LIGHT, "slider", roundness=0.4)
u.rbox("trigger", (0.04, 0.05, 0.06), NOCK + V((0, 0.09, -0.04)), METAL, "slider", roundness=0.5, rough=0.45)
bolt_model(u, "bolt", (0, 0.25, 0.82), (0, -0.92, 0.82), "bolt")

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders(closeup_center=(0, -0.45, 0.72))

# ---------------------------------------------------------------- анимации
G = aot.merge
GONE = {"scale": {"bolt": HIDDEN}}


def wheels(angle):
    return {"rot": {f"wheel.{k}": (angle, 0, 0) for k in WHEELS}}


def arms(a):
    """Распрямление плеч вперёд на угол a (0 — взведено)."""
    return {"rot": {"arm.L": (0, 0, -a), "arm.R": (0, 0, a)}}


u.clip("idle", [  # орудие почти неподвижно: лёгкое оседание и дрожь тетивы
    (0, {}),
    (12, {"rot": {"carriage": (0.4, 0, 0)}, "loc": {"carriage": (0, 0, -0.004)}}),
    (24, G(arms(0.8), {"loc": {"carriage": (0, 0, -0.006)}})),
    (36, {"rot": {"carriage": (-0.3, 0, 0)}}),
], loop=True)

# ход: колёса проворачиваются на 90° за цикл (спицы симметричны), повозка покачивается на кочках
roll = []
for i in range(9):
    p = 2 * math.pi * i / 8
    roll.append((i * 3, G(wheels(-90 * i / 8),
                          {"rot": {"carriage": (1.2 * math.sin(2 * p), 0.8 * math.sin(p), 0), "turret": (0, 0, 0.6 * math.sin(p))},
                           "loc": {"carriage": (0, 0, 0.012 * abs(math.sin(2 * p)))}})))
u.clip("walk", roll, loop=True, close=False)

u.clip("attack", [  # выстрел: спуск, отдача, взвод воротом, новый болт
    (0, {}),
    (4, G(arms(-3), {"loc": {"slider": (0, 0.02, 0)}})),                                         # натяжение перед спуском
    (6, G(arms(30), {"loc": {"slider": (0, -0.50, 0)}})),                                        # спуск: плечи вперёд, болт уходит
    (7, G(arms(30), GONE, {"loc": {"slider": (0, -0.50, 0)}})),                                  # болт уже летит
    (10, G(arms(26), GONE, {"rot": {"carriage": (-3, 0, 0)}, "loc": {"slider": (0, -0.48, 0), "carriage": (0, 0.06, 0)}})),  # отдача
    (16, G(arms(14), GONE, {"rot": {"winch": (-120, 0, 0)}, "loc": {"slider": (0, -0.25, 0), "carriage": (0, 0.02, 0)}})),   # взвод
    (22, G(GONE, {"rot": {"winch": (-240, 0, 0)}})),                                            # взведено, болта ещё нет
], loop=True, end=23)                                                                              # кадр 23: болт уложен

u.clip("death", [  # ось колеса ломается, плечо ломается, станок заваливается в груду
    (0, {}),
    (4, G({"rot": {"carriage": (0, 8, 0), "arm.L": (0, 0, -40)}, "loc": {"wheel.FL": (0.05, 0, 0.0)}})),
    (8, G(GONE, {"rot": {"carriage": (0, 15, 0), "turret": (8, 0, 10), "arm.L": (25, 0, -60), "arm.R": (0, 0, 30),
                         "wheel.FL": (0, 12, 12)},
                 "loc": {"carriage": (0, 0, -0.10), "wheel.FL": (0.07, 0, -0.02)}})),
    (13, G(GONE, {"rot": {"carriage": (0, 22, 3), "turret": (25, 0, 20), "arm.L": (40, 0, -70), "arm.R": (-20, 0, 45),
                          "wheel.FL": (0, 20, 22)},
                  "loc": {"carriage": (0, 0, -0.15), "wheel.FL": (0.08, 0, -0.04)}})),
    (18, G(GONE, {"rot": {"carriage": (0, 24, 4), "turret": (45, 0, 25), "arm.L": (50, 0, -75), "arm.R": (-30, 0, 55),
                          "wheel.FL": (0, 22, 25), "wheel.FR": (0, 0, 8)},
                  "loc": {"carriage": (0, 0, -0.17), "turret": (0, 0, -0.08), "wheel.FL": (0.08, 0, -0.05)}})),
    (24, G(GONE, {"rot": {"carriage": (0, 24, 4), "turret": (60, 0, 30), "arm.L": (55, 0, -78), "arm.R": (-35, 0, 60),
                          "wheel.FL": (0, 22, 26), "wheel.FR": (0, 0, 10)},
                  "loc": {"carriage": (0, 0, -0.18), "turret": (0, 0, -0.18), "wheel.FL": (0.08, 0, -0.05)}})),
], loop=False)

u.thumbnails()
u.save_and_export()

# ---------------------------------------------------------------- отдельная модель: летящий болт (центр в середине)
p = aot.Unit("ballista_bolt", "scandinavians")
p.single_bone_rig()
bolt_model(p, "bolt", (0, 0.58, 0), (0, -0.59, 0), "root")
p.save_and_export()
