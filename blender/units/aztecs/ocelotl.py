r"""Оселотль (Ацтеки, Юный дом): воин-ягуар.

Запуск: .\blender\run.ps1 blender\units\aztecs\ocelotl.py
GDD: 140 HP, 15–17 рубящего, +10 против всадников, скорость 2.5.
Образ: облегающий костюм из шкуры ягуара (золотисто-оранжевый с чёрными розетками),
голова ягуара как шлем — лицо воина видно в раскрытой пасти, нефритовые серьги,
макуауитль, щит с бахромой из перьев. Силуэт: кошачьи уши на шлеме.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as az
from aot import V

JAG, JAG_LIGHT, SPOT = "#d99a3a", "#ecc98a", "#2a1a10"

u = aot.Unit("ocelotl", "aztecs")
P = az.warrior_points()
WDIR = V((-0.05, 0.12, 1.0)).normalized()
WBASE = P["HA"]["R"] - WDIR * 0.02
az.rig(u, P, {"weapon": (WBASE, WBASE + WDIR * 0.7, "hand.R"),
              "shield": (P["HA"]["L"], P["HA"]["L"] + V((0.3, -1, 0)).normalized() * 0.12, "forearm.L")})

az.body(u, P, torso=JAG, pelvis=JAG, belt=az.RED, upper_arm=JAG, lower_arm=JAG, thigh=JAG, shin=JAG,
        loincloth=az.RED, hair=False)
# розетки на костюме
az.spots(u, "spot_torso", (0, 0, 1.17), (0.232, 0.167, 0.262), 34, (SPOT,), "spine", size=(0.026, 0.026, 0.022), seed=3)
for s in az.LR:
    az.limb_spots(u, f"spot_upper.{s}_", P["SH"][s], P["EL"][s], 0.066, 6, (SPOT,), f"upperarm.{s}", seed=5)
    az.limb_spots(u, f"spot_fore.{s}_", P["EL"][s], P["HA"][s], 0.056, 5, (SPOT,), f"forearm.{s}", seed=7)
    az.limb_spots(u, f"spot_thigh.{s}_", P["HIP"][s], P["KN"][s], 0.081, 7, (SPOT,), f"thigh.{s}", seed=9)
    az.limb_spots(u, f"spot_shin.{s}_", P["KN"][s], P["AN"][s], 0.066, 5, (SPOT,), f"shin.{s}", seed=11)

# шлем — голова ягуара: лицо воина в раскрытой пасти
u.ellipsoid("jag_skull", (0.175, 0.175, 0.13), (0, 0.0, 1.68), JAG, "head")
az.spots(u, "spot_head", (0, 0.0, 1.68), (0.176, 0.176, 0.131), 10, (SPOT,), "head", seed=13, zmin=0.1)
u.ellipsoid("jag_muzzle", (0.11, 0.12, 0.06), (0, -0.15, 1.73), JAG_LIGHT, "head")
u.ellipsoid("jag_nose", (0.035, 0.025, 0.022), (0, -0.265, 1.75), SPOT, "head", u=8, v=6)
u.ellipsoid("jag_jaw", (0.12, 0.08, 0.04), (0, -0.10, 1.39), JAG_LIGHT, "head")
for s, x in (("L", 0.06), ("R", -0.06)):
    u.ellipsoid(f"jag_eye.{s}", (0.022, 0.012, 0.018), (x * 1.3, -0.16, 1.79), az.YELLOW, "head", u=8, v=6, rough=0.3)
    u.ellipsoid(f"jag_ear.{s}", (0.045, 0.03, 0.05), (x * 1.9, 0.02, 1.82), JAG, "head")
    u.ellipsoid(f"jag_ear_in.{s}", (0.028, 0.012, 0.032), (x * 1.9, -0.005, 1.82), SPOT, "head", u=8, v=6)
    u.cone(f"jag_fang_up.{s}", (x * 0.9, -0.21, 1.70), (x * 0.9, -0.21, 1.64), 0.016, az.FANG, "head", segs=5)
    u.cone(f"jag_fang_dn.{s}", (x * 0.9, -0.15, 1.41), (x * 0.9, -0.15, 1.47), 0.014, az.FANG, "head", segs=5)
    u.disc(f"earplug.{s}", (x * 2.75, -0.01, 1.55), (1 if x > 0 else -1, 0, 0), 0.028, 0.02, az.JADE, "head", sides=10)
for i, c in enumerate((az.RED, az.JADE, az.GOLD)):  # плюмаж сзади шлема
    u.cone(f"plume{i}", (0.05 * (i - 1), 0.14, 1.74), (0.10 * (i - 1), 0.30, 1.92), 0.03, c, "head", segs=5)

az.macuahuitl(u, "macuahuitl", aot.tool_frame(WBASE, WDIR, (0, -1, 0)), "weapon")
n = V((0.3, -1, 0)).normalized()
az.chimalli(u, "shield", P["HA"]["L"] + n * 0.08, n, 0.24, az.TURQ, az.GOLD, "shield", fringe=(az.RED, az.JADE, az.GOLD),
            ring=az.RED)

u.stage()
u.renders(closeup_center=(0, -0.05, 1.38))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=26, knee=45, lean=8, upper=lambda p: {"upperarm.R": (8 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", az.chop_keys(), loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
