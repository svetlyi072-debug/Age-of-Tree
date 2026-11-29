r"""Бэйвэй (Китайцы, Императорская кавалерийня): сверхтяжёлая конница.

Запуск: .\blender\run.ps1 blender\units\chinese\beiwei.py
GDD: 200 HP, 15–30 рубящего, +17 против дальнобойных, скорость 3 — самый тяжёлый всадник.
Образ: полный ламеллярный доспех чёрного лака с золотой отделкой, высокий шлем с гребнем, красное
знамя за спиной, глефа гуаньдао с широким изогнутым клинком; конь в полной броне из чёрных и красных пластин.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as cn
import horse
from aot import V

u = aot.Unit("beiwei", "chinese")
horse.setup_view(u)
u.view_center, u.view_scale = V((0, -0.15, 1.40)), 4.2
UP = horse.UP
GDIR = V((0, 0.12, 1)).normalized()
P = horse.rider_points(SH={"L": V((0.27, 0.0, 1.37)) + UP, "R": V((-0.27, 0.0, 1.37)) + UP},
                       EL={"L": V((0.36, -0.10, 1.14)) + UP, "R": V((-0.38, 0.05, 1.14)) + UP},
                       HA={"L": V((0.12, -0.32, 1.10)) + UP, "R": V((-0.36, -0.17, 1.24)) + UP})
GBASE = P["HA"]["R"] - GDIR * 0.70
u.rig(horse.bones(P, {"weapon": (GBASE, GBASE + GDIR * 2.1, "hand.R"),
                      "banner": (V((0, 0.22, 2.05)), V((0, 0.24, 2.95)), "spine")}))

horse.build(u, coat="#3a2a22", dark="#241a15", mane="#141110", muzzle="#3a2a22", feather="#3a2a22",
            cloth=None, saddle=cn.LACQUER, stud=cn.GOLD, barding=cn.LACQUER, barding_trim=cn.RED)
cn.body(u, P, torso=cn.LACQUER, robe=cn.RED_DARK, trousers="#2a2a2a", belt=cn.GOLD, upper_arm=cn.LACQUER,
        lower_arm=cn.LACQUER, mustache=True, dz=UP.z, dy=UP.y)
cn.lamellar(u, cn.LACQUER, cn.GOLD, dz=UP.z, dy=UP.y, shoulders={s: P["SH"][s] for s in cn.LR})
for s in cn.LR:  # пластинчатые наручи
    u.limb(f"vambrace.{s}", P["EL"][s].lerp(P["HA"][s], 0.2), P["EL"][s].lerp(P["HA"][s], 0.85), 0.066, cn.LACQUER,
           f"forearm.{s}", overlap=0.1)
cn.helmet(u, "crest", color=cn.LACQUER, plume=cn.RED, trim=cn.GOLD, dz=UP.z, dy=UP.y)
# знамя за спиной
u.limb("banner_pole", V((0, 0.22, 1.95)), V((0, 0.24, 2.95)), 0.015, cn.LACQUER, "banner", overlap=0.05, u=8, v=6)
u.slab("banner_cloth", [(0.0, 0.0), (0.30, 0.02), (0.28, 0.40), (0.0, 0.42)], 0.012, cn.RED, "banner",
       aot.Matrix.Translation((0.0, 0.245, 2.50)) @ aot.rot_m((0, 0, 0)), rough=0.9)
u.ellipsoid("banner_finial", (0.03, 0.03, 0.04), (0, 0.24, 2.97), cn.GOLD, "banner", u=8, v=6)
# глефа гуаньдао: длинное древко, широкий изогнутый клинок с крюком, кисть, нижний шип
G_F = aot.tool_frame(GBASE, GDIR, (0, -1, 0))
u.prism("glaive_pole", 0.024, 0.0, 2.0, 8, cn.RED_DARK, "weapon", G_F)
u.cone("glaive_spike", G_F @ V((0, 0, 0.02)), G_F @ V((0, 0, -0.14)), 0.025, cn.GOLD, "weapon", segs=6)
u.ellipsoid("glaive_tassel", (0.06, 0.06, 0.09), G_F @ V((0, 0, 1.92)), cn.RED, "weapon")
u.rbox("glaive_collar", (0.07, 0.07, 0.10), (0, 0, 1.98), cn.GOLD, "weapon", matrix=G_F, roundness=0.4, rough=0.35)
u.slab("glaive_blade", [(-0.03, 0.0), (0.06, 0.02), (0.13, 0.20), (0.12, 0.42), (0.02, 0.56), (-0.02, 0.40), (-0.05, 0.12),
                        (-0.10, 0.10), (-0.06, 0.04)], 0.02, "#c9cfd6", "weapon",
       G_F @ aot.Matrix.Translation((0, 0, 2.02)), rough=0.3)

u.stage()
u.renders(closeup_center=(0, -0.05, 2.15))
G = aot.merge
u.clip("idle", horse.idle_keys(), loop=True)
u.clip("walk", horse.gallop_keys(rider=lambda p: {"spine": (6, 0, 0), "banner": (6 * aot.math.sin(p), 0, 0)}), loop=True)
u.clip("attack", [  # конь привстаёт, всадник обрушивает глефу
    (0, {}),
    (6, G(horse.legs(-30, 60, 8, 5), {"rot": {"horse": (-7, 0, 0), "horse_neck": (-8, 0, 0),
                                              "upperarm.R": (150, 0, -10), "spine": (-10, 0, -20)}})),
    (10, G(horse.legs(15, 15, -5, 5), {"rot": {"horse": (5, 0, 0), "horse_neck": (6, 0, 0), "upperarm.R": (-60, 0, 10),
                                               "forearm.R": (35, 0, 0), "spine": (22, 0, 18), "head": (-12, 0, -6)},
                                       "loc": {"horse": (0, 0, -0.03)}})),
    (15, G(horse.legs(5, 10, 0, 5), {"rot": {"horse": (2, 0, 0), "upperarm.R": (-20, 0, 5), "forearm.R": (15, 0, 0),
                                             "spine": (8, 0, 6)}})),
], loop=True)
u.clip("death", horse.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
