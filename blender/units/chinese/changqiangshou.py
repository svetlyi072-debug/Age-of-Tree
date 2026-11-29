r"""Чанцяшоу (Китайцы, Императорская казарма): копейщик.

Запуск: .\blender\run.ps1 blender\units\chinese\changqiangshou.py
GDD: 120 HP, 14–16 рубящего, скорость 2.
Образ: очень длинное копьё с красной кистью под наконечником, ламеллярный доспех из железных пластин
поверх красного халата, остроконечный железный шлем с красным плюмажем. Стойка: копьё двумя руками
наклонено вперёд и вверх; атака — выпад-укол.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as cn
from aot import V

u = aot.Unit("changqiangshou", "chinese")
u.view_center, u.view_scale = V((0, -0.45, 1.0)), 3.6
BUTT, TIP = V((-0.05, 0.55, 0.95)), V((0.12, -1.95, 1.55))
P = cn.two_hand_points(BUTT, TIP, 0.10, 0.40, (-0.30, 0.18, 1.12), (0.28, -0.22, 1.15))
cn.rig(u, P, {"weapon": (BUTT, TIP, "hand.L")})

cn.body(u, P, torso=cn.RED, robe=cn.RED, trousers="#4a4d48", belt=cn.LACQUER, upper_arm=cn.RED, lower_arm=cn.RED)
cn.lamellar(u, cn.IRON, cn.LACQUER, shoulders={s: P["SH"][s] for s in cn.LR})
cn.helmet(u, "pointed", color=cn.IRON, plume=cn.RED, trim=cn.GOLD)
cn.spear(u, "spear", aot.tool_frame(BUTT, TIP - BUTT, (1, 0, 0)), "weapon", length=(TIP - BUTT).length)

u.stage()
u.renders(closeup_center=(0, -0.10, 1.35))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6), loop=True)
u.clip("attack", cn.thrust_keys(), loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
