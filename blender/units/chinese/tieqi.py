r"""Тьеци (Китайцы, Императорская кавалерийня): тяжёлая «железная» конница.

Запуск: .\blender\run.ps1 blender\units\chinese\tieqi.py
GDD: 150 HP, 15–18 рубящего, +10 против дальнобойных, скорость 4.
Образ: всадник в тёмном ламеллярном доспехе, стальной шлем с красным плюмажем, длинное кавалерийское
копьё с красной кистью; сильный вороной конь с кожаным налобником и красной попоной.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as cn
import horse
from aot import V

u = aot.Unit("tieqi", "chinese")
horse.setup_view(u)
UP = horse.UP
BUTT, TIP = V((-0.30, 0.70, 2.02)), V((-0.20, -2.10, 2.00))   # копьё взято под руку, остриём вперёд
line = lambda t: BUTT.lerp(TIP, t)
P = horse.rider_points(SH={"L": V((0.26, 0.0, 1.37)) + UP, "R": V((-0.26, 0.0, 1.37)) + UP},
                       EL={"L": V((0.34, -0.12, 1.14)) + UP, "R": V((-0.38, 0.10, 1.16)) + UP},
                       HA={"L": V((0.12, -0.32, 1.10)) + UP, "R": line(0.30)})
u.rig(horse.bones(P, {"weapon": (BUTT, TIP, "hand.R")}))

horse.build(u, coat="#2e2622", dark="#1f1a17", mane="#141110", muzzle="#3a302a", feather="#5a4e44",
            cloth=cn.RED, cloth_border=cn.GOLD, saddle=cn.LACQUER, leather="#3a2414", face_guard="#5a3a22")
cn.body(u, P, torso=cn.LACQUER, robe=cn.RED, trousers="#3a3c38", belt=cn.GOLD, upper_arm=cn.LACQUER, lower_arm=cn.RED,
        dz=UP.z, dy=UP.y)
cn.lamellar(u, "#3a3d42", cn.GOLD, dz=UP.z, dy=UP.y, shoulders={s: P["SH"][s] for s in cn.LR})
cn.helmet(u, "pointed", color=cn.IRON, plume=cn.RED, trim=cn.GOLD, dz=UP.z, dy=UP.y)
cn.spear(u, "lance", aot.tool_frame(BUTT, TIP - BUTT, (0, 0, 1)), "weapon", length=(TIP - BUTT).length)

u.stage()
u.renders(closeup_center=(0, -0.05, 2.12))
G = aot.merge
u.clip("idle", horse.idle_keys(), loop=True)
u.clip("walk", horse.gallop_keys(rider=lambda p: {"spine": (12, 0, 0)}), loop=True)
u.clip("attack", [  # таранный удар копьём: конь бросается вперёд, всадник наваливается
    (0, {}),
    (6, G(horse.legs(-25, 50, 6, 5), {"rot": {"horse": (-5, 0, 0), "spine": (-8, 0, -6), "upperarm.R": (12, 0, 0)}})),
    (10, G(horse.legs(20, 15, -12, 10), {"rot": {"horse": (6, 0, 0), "spine": (20, 0, 6), "upperarm.R": (-14, 0, 0)},
                                         "loc": {"horse": (0, -0.12, -0.03)}})),
    (15, G(horse.legs(5, 10, 0, 5), {"rot": {"horse": (2, 0, 0), "spine": (6, 0, 0)}, "loc": {"horse": (0, -0.03, 0)}})),
], loop=True)
u.clip("death", horse.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
