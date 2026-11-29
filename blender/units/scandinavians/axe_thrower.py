r"""Топорометатель (Скандинавы, Длинный дом): метатель топоров.

Запуск: .\blender\run.ps1 blender\units\scandinavians\axe_thrower.py
GDD: 100 HP, 10–15 рубящего (дальний/ближний бой), +7 против пехоты, скорость 2.
Образ: поджарый воин в короткой кольчуге и круглом железном шлеме с наносником,
перевязь через грудь, три метательных топора за поясом, один наготове в правой руке,
круглый щит за спиной.

Атака — бросок. В момент броска топор в руке мгновенно исчезает (кость weapon сжимается
в HIDDEN за один кадр), летит уже отдельная модель-снаряд: godot/assets/models/scandinavians/
throwing_axe/throwing_axe.glb. В конце цикла в руке появляется новый топор «с пояса».
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V, HIDDEN

SKIN, SKIN_DARK = "#eeb091", "#d8917a"
MAIL, MAIL_DARK, HELM, HELM_BAND = "#878d94", "#6a7077", "#9aa1a8", "#6b6f75"
TUNIC, TROUSERS, WRAPS, LEATHER, BOOT = "#8e3b2a", "#4d5a48", "#9a8a6e", "#4a2e1a", "#5a3a22"
BEARD = "#7a4a2a"
WOOD, SHIELD_PAINT, SHIELD_STRIPE = "#8a5a2e", "#9e2b25", "#e9e2cf"
METAL, METAL_EDGE, DARK = "#8d949c", "#d5dade", "#1d1410"


def throwing_axe(u, prefix, frame, bone):
    """Метательный топор: древко по локальной Z от 0 до 0.42, лезвие на конце смотрит в локальную +X."""
    u.prism(f"{prefix}_handle", 0.017, -0.02, 0.42, 8, WOOD, bone, frame)
    head = frame @ aot.Matrix.Translation((0, 0, 0.37))
    u.slab(f"{prefix}_blade", [(0.015, 0.045), (0.08, 0.05), (0.12, 0.075), (0.135, 0.0), (0.12, -0.07),
                               (0.07, -0.04), (0.015, -0.03)], 0.02, METAL, bone, head)
    u.slab(f"{prefix}_edge", [(0.11, 0.072), (0.138, 0.0), (0.12, -0.072), (0.106, -0.064), (0.122, 0.0), (0.098, 0.064)],
           0.016, METAL_EDGE, bone, head, rough=0.3)
    u.rbox(f"{prefix}_cap", (0.035, 0.035, 0.05), (0, 0, 0.39), METAL, bone, matrix=frame, roundness=0.5)


u = aot.Unit("axe_thrower", "scandinavians")

# ---------------------------------------------------------------- ключевые точки позы: полубоком, топор занесён
SH = {"L": V((0.26, 0.0, 1.37)), "R": V((-0.26, 0.0, 1.37))}
EL = {"L": V((0.34, -0.10, 1.12)), "R": V((-0.36, 0.04, 1.12))}
HA = {"L": V((0.26, -0.28, 1.10)), "R": V((-0.33, -0.08, 1.30))}
HIP = {"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))}
KN = {"L": V((0.13, -0.10, 0.48)), "R": V((-0.13, 0.06, 0.47))}
AN = {"L": V((0.15, -0.14, 0.12)), "R": V((-0.15, 0.12, 0.12))}
AXE_DIR = V((0, 0.15, 1)).normalized()
AXE_BASE = HA["R"] - AXE_DIR * 0.08

bones = {
    "root": ((0, 0, 0), (0, 0, 0.12), None),
    "hips": ((0, 0, 0.80), (0, 0, 0.98), "root"),
    "spine": ((0, 0, 0.98), (0, 0, 1.36), "hips"),
    "neck": ((0, 0, 1.36), (0, 0, 1.44), "spine"),
    "head": ((0, 0, 1.44), (0, 0, 1.80), "neck"),
}
for s in ("L", "R"):
    bones[f"upperarm.{s}"] = (SH[s], EL[s], "spine")
    bones[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
    bones[f"hand.{s}"] = (HA[s], HA[s] + (HA[s] - EL[s]).normalized() * 0.08, f"forearm.{s}")
    bones[f"thigh.{s}"] = (HIP[s], KN[s], "hips")
    bones[f"shin.{s}"] = (KN[s], AN[s], f"thigh.{s}")
    bones[f"foot.{s}"] = (AN[s], AN[s] + V((0, -0.20, -0.05)), f"shin.{s}")
bones["weapon"] = (AXE_BASE, AXE_BASE + AXE_DIR * 0.42, "hand.R")
u.rig(bones)

# ---------------------------------------------------------------- тело: кольчуга, рубаха, штаны
u.ellipsoid("pelvis", (0.18, 0.13, 0.12), (0, 0, 0.86), TROUSERS, "hips")
u.ellipsoid("torso", (0.24, 0.17, 0.27), (0, 0, 1.17), MAIL, "spine", rough=0.55)
u.ellipsoid("mail_skirt", (0.22, 0.165, 0.09), (0, 0, 0.90), MAIL, "hips", rough=0.55)
u.ellipsoid("mail_hem", (0.225, 0.17, 0.022), (0, 0, 0.83), MAIL_DARK, "hips", u=20, rough=0.55)
u.ellipsoid("belt", (0.21, 0.155, 0.035), (0, 0, 0.98), LEATHER, "hips", u=20)
u.rbox("buckle", (0.07, 0.03, 0.06), (0, -0.155, 0.98), METAL, "hips", rough=0.45)
def on_chest(x, z, lift):
    """Точка на передней поверхности кольчуги (эллипсоид торса) с отступом lift наружу."""
    k = 1 - (x / 0.24) ** 2 - ((z - 1.17) / 0.27) ** 2
    return V((x, -0.17 * math.sqrt(max(0.0, k)) - lift, z))


# перевязь через грудь от левого плеча к правому бедру: цепочка коротких отрезков по поверхности
strap = [on_chest(0.19 - 0.38 * t, 1.36 - 0.36 * t, 0.012) for t in [i / 6 for i in range(7)]]
for i, (a, b) in enumerate(zip(strap, strap[1:])):
    u.limb(f"bandolier{i}", a, b, 0.026, LEATHER, "spine", overlap=0.6)
for i, t in enumerate((0.3, 0.5, 0.7)):  # заклёпки на перевязи
    u.ellipsoid(f"rivet{i}", (0.015, 0.012, 0.015), on_chest(0.19 - 0.38 * t, 1.36 - 0.36 * t, 0.035), METAL,
                "spine", u=8, v=6, rough=0.4)

# щит за спиной: красное поле с белыми полосами и умбоном
back_c, back_n = V((0, 0.235, 1.18)), V((0, 1, 0.05)).normalized()
u.disc("shield_rim", back_c - back_n * 0.006, back_n, 0.245, 0.024, METAL, "spine", sides=24, rough=0.5)
u.disc("shield", back_c, back_n, 0.235, 0.034, WOOD, "spine", sides=24)
u.disc("shield_paint", back_c + back_n * 0.019, back_n, 0.20, 0.006, SHIELD_PAINT, "spine", sides=24)
for i, rot in enumerate((0, 90)):
    u.rbox(f"shield_stripe{i}", (0.40, 0.006, 0.045), back_c + back_n * 0.023, SHIELD_STRIPE, "spine",
           rot=(0, rot, 0), roundness=0.4)
u.ellipsoid("shield_boss", (0.05, 0.05, 0.05), back_c + back_n * 0.03, METAL, "spine", rough=0.4)

# голова: круглый шлем с наносником, короткая каштановая борода
u.ellipsoid("head", (0.15, 0.145, 0.165), (0, -0.02, 1.58), SKIN, "head")
u.ellipsoid("helmet", (0.162, 0.158, 0.11), (0, -0.015, 1.655), HELM, "head", rough=0.45)
u.ellipsoid("helmet_band", (0.165, 0.161, 0.024), (0, -0.015, 1.625), HELM_BAND, "head", u=20, rough=0.45)
u.ellipsoid("helmet_ridge", (0.026, 0.165, 0.117), (0, -0.015, 1.655), HELM_BAND, "head", rough=0.45)  # гребень по куполу
u.rbox("nasal", (0.028, 0.022, 0.10), (0, -0.168, 1.585), HELM_BAND, "head", roundness=0.5, rough=0.45)
u.ellipsoid("nose", (0.03, 0.035, 0.04), (0, -0.165, 1.555), SKIN_DARK, "head", u=10, v=8)
for s, x in (("L", 0.055), ("R", -0.055)):
    u.ellipsoid(f"eye.{s}", (0.02, 0.011, 0.018), (x, -0.15, 1.595), DARK, "head", u=8, v=6)
    u.ellipsoid(f"ear.{s}", (0.022, 0.035, 0.045), (x * 2.7, 0.0, 1.57), SKIN, "head", u=10, v=8)
u.ellipsoid("mustache", (0.085, 0.03, 0.022), (0, -0.16, 1.515), BEARD, "head")
u.ellipsoid("beard", (0.11, 0.065, 0.075), (0, -0.12, 1.465), BEARD, "head")
u.limb("ponytail", (0, 0.13, 1.60), (0, 0.18, 1.42), 0.04, BEARD, "head")

# руки: короткие рукава кольчуги, красные рукава рубахи, кожаные наручи
for s in ("L", "R"):
    u.ellipsoid(f"deltoid.{s}", (0.085, 0.085, 0.085), SH[s], MAIL, f"upperarm.{s}", rough=0.55)
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.068, TUNIC, f"upperarm.{s}")
    u.limb(f"sleeve_mail.{s}", SH[s], SH[s].lerp(EL[s], 0.5), 0.075, MAIL, f"upperarm.{s}", overlap=0.1)
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.058, TUNIC, f"forearm.{s}")
    u.limb(f"bracer.{s}", EL[s].lerp(HA[s], 0.45), EL[s].lerp(HA[s], 0.9), 0.066, LEATHER, f"forearm.{s}", overlap=0.1)
    u.ellipsoid(f"fist.{s}", (0.055, 0.055, 0.055), HA[s], SKIN, f"hand.{s}")

# ноги
for s in ("L", "R"):
    u.limb(f"thigh.{s}", HIP[s], KN[s], 0.085, TROUSERS, f"thigh.{s}")
    u.limb(f"shin.{s}", KN[s], AN[s], 0.068, WRAPS, f"shin.{s}")
    for i, t in enumerate((0.25, 0.5, 0.75)):
        u.limb(f"shin_strap{i}.{s}", KN[s].lerp(AN[s], t), KN[s].lerp(AN[s], t + 0.05), 0.071, LEATHER,
               f"shin.{s}", overlap=0.05)
    u.rbox(f"boot.{s}", (0.115, 0.23, 0.10), AN[s] + V((0, -0.05, -0.055)), BOOT, f"foot.{s}", roundness=0.6)

# топор в руке и три запасных за поясом (головой вверх, лезвием наружу)
throwing_axe(u, "axe", aot.tool_frame(AXE_BASE, AXE_DIR, (0, -1, 0)), "weapon")
for i, (p, out) in enumerate([(V((0.20, -0.06, 0.96)), V((1, -0.3, 0))), (V((0.19, 0.08, 0.96)), V((1, 0.4, 0))),
                              (V((-0.17, 0.10, 0.96)), V((-1, 0.5, 0)))]):
    # головой над поясом, чуть отставлен от тела, чтобы лезвие было видно
    throwing_axe(u, f"belt_axe{i}", aot.tool_frame(p + out.normalized() * 0.03 - V((0, 0, 0.27)), (0, 0, 1), out), "hips")

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders(closeup_center=(0, -0.05, 1.32))

# ---------------------------------------------------------------- анимации (GDD §7: покой 4, ходьба 8, атака 4, смерть 6)
G = aot.merge
GONE = {"scale": {"weapon": HIDDEN}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=24, knee=42, lean=6,
                             upper=lambda p: {"upperarm.L": (-12 * math.cos(p), 0, 0),
                                              "upperarm.R": (6 * math.cos(p), 0, 0)}), loop=True)
THROW = {"rot": {"upperarm.R": (-60, 0, 10), "forearm.R": (30, 0, 0), "upperarm.L": (25, 0, 0),
                 "spine": (15, 0, 20), "hips": (0, 0, 8), "thigh.L": (-15, 0, 0), "shin.L": (12, 0, 0)},
         "loc": {"hips": (0, 0, -0.04)}}
FOLLOW = {"rot": {"upperarm.R": (-20, 0, 15), "forearm.R": (40, 0, 0), "upperarm.L": (30, 0, 0),
                  "spine": (20, 0, 15), "hips": (0, 0, 6), "thigh.L": (-12, 0, 0), "shin.L": (10, 0, 0)},
          "loc": {"hips": (0, 0, -0.03)}}
u.clip("attack", [
    (0, {}),
    (6, {"rot": {"upperarm.R": (150, 0, -10), "forearm.R": (0, 0, 0), "upperarm.L": (-50, 0, 0),
                 "spine": (-8, 0, -25), "hips": (0, 0, -10), "thigh.R": (6, 0, 0)}}),   # замах: топор за головой
    (10, THROW),                                                                         # бросок: топор ещё в руке
    (11, G(THROW, GONE)),                                                                # ...и в следующем кадре уже летит
    (16, G(FOLLOW, GONE)),                                                               # проводка руки
    (21, G({}, GONE)),                                                                   # стойка, рука пустая
], loop=True, end=22)                                                                    # кадр 22: новый топор с пояса
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()

# ---------------------------------------------------------------- отдельная модель: летящий топор (снаряд)
# Центр модели — примерно центр масс; вращение в полёте задаёт игра.
p = aot.Unit("throwing_axe", "scandinavians")
p.single_bone_rig()
throwing_axe(p, "axe", aot.tool_frame(V((0, 0, -0.25)), (0, 0, 1), (0, -1, 0)), "root")
p.save_and_export()
