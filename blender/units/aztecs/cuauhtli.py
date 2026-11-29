r"""Куаухтли (Ацтеки, Юный дом): воин-орёл.

Запуск: .\blender\run.ps1 blender\units\aztecs\cuauhtli.py
GDD: 140 HP, 15–17 рубящего, +10 против всадников, скорость 2.
Образ: костюм из перьев (бурые, белые, золотые), шлем в виде головы орла — лицо в раскрытом клюве,
высокий гребень из перьев, «крылья» из перьев на предплечьях, макуауитль, щит с бахромой.
Силуэт: клюв и гребень (у Оселотля — кошачьи уши).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as az
from aot import V

BROWN, BROWN_DARK, CREAM, BEAK = "#6b4a2a", "#4a3220", "#efe6d2", "#e0b030"
FEATHER_ROWS = (BROWN_DARK, CREAM, az.GOLD)

u = aot.Unit("cuauhtli", "aztecs")
P = az.warrior_points()
WDIR = V((-0.05, 0.12, 1.0)).normalized()
WBASE = P["HA"]["R"] - WDIR * 0.02
az.rig(u, P, {"weapon": (WBASE, WBASE + WDIR * 0.7, "hand.R"),
              "shield": (P["HA"]["L"], P["HA"]["L"] + V((0.3, -1, 0)).normalized() * 0.12, "forearm.L")})

az.body(u, P, torso=BROWN, pelvis=BROWN, belt=az.GOLD, upper_arm=BROWN, lower_arm=BROWN, thigh=BROWN, shin=BROWN,
        loincloth=az.RED, hair=False)
# перья-чешуйки на груди и спине
az.spots(u, "feather_torso", (0, 0, 1.17), (0.232, 0.167, 0.262), 40, FEATHER_ROWS, "spine",
         size=(0.04, 0.018, 0.055), seed=21)
for s in az.LR:
    az.limb_spots(u, f"feather_thigh.{s}_", P["HIP"][s], P["KN"][s], 0.08, 7, FEATHER_ROWS, f"thigh.{s}",
                  size=(0.03, 0.03, 0.04), seed=23)
    # «крыло» на предплечье: перья свисают назад и вниз
    for k, t in enumerate((0.2, 0.45, 0.7)):
        base = P["EL"][s].lerp(P["HA"][s], t)
        u.limb(f"wing{k}.{s}", base, base + V((0.04 if s == "L" else -0.04, 0.12, -0.16)), 0.035,
               (BROWN_DARK, CREAM, az.GOLD)[k], f"forearm.{s}", overlap=0.2, u=8, v=6)

# шлем — голова орла: лицо в раскрытом клюве
u.ellipsoid("eagle_skull", (0.175, 0.175, 0.13), (0, 0.0, 1.68), BROWN, "head")
u.ellipsoid("eagle_crown", (0.15, 0.15, 0.07), (0, 0.02, 1.76), CREAM, "head")
u.cone("beak_upper", (0, -0.12, 1.75), (0, -0.30, 1.71), 0.065, BEAK, "head", segs=8)
u.cone("beak_hook", (0, -0.28, 1.72), (0, -0.30, 1.65), 0.03, BEAK, "head", segs=6)
u.cone("beak_lower", (0, -0.10, 1.40), (0, -0.24, 1.42), 0.045, BEAK, "head", segs=8)
for s, x in (("L", 0.075), ("R", -0.075)):
    u.ellipsoid(f"eagle_eye.{s}", (0.022, 0.014, 0.02), (x * 1.25, -0.14, 1.77), az.YELLOW, "head", u=8, v=6, rough=0.3)
    u.ellipsoid(f"eagle_pupil.{s}", (0.01, 0.008, 0.01), (x * 1.25, -0.152, 1.772), az.DARK, "head", u=6, v=4)
for i in range(7):  # гребень из перьев
    x = (i - 3) * 0.035
    u.cone(f"crest{i}", (x, 0.02, 1.78), (x * 1.6, 0.18, 2.02 - 0.02 * abs(i - 3)), 0.03,
           (CREAM, BROWN_DARK, az.GOLD)[i % 3], "head", segs=5)

az.macuahuitl(u, "macuahuitl", aot.tool_frame(WBASE, WDIR, (0, -1, 0)), "weapon")
n = V((0.3, -1, 0)).normalized()
az.chimalli(u, "shield", P["HA"]["L"] + n * 0.08, n, 0.24, CREAM, az.RED, "shield", fringe=(BROWN_DARK, CREAM),
            ring=az.GOLD)

u.stage()
u.renders(closeup_center=(0, -0.05, 1.40))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6, upper=lambda p: {"upperarm.R": (6 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", az.chop_keys(), loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
