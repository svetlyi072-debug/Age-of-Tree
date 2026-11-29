r"""Бубин (Китайцы, Дворец): лёгкая пехота.

Запуск: .\blender\run.ps1 blender\units\chinese\bubing.py
GDD: 50 HP, 9–11 рубящего, скорость 2, защита от колющего 50% (большой щит).
Образ: стёганая серо-красная куртка, мягкая шапка с красной кистью, большой круглый плетёный щит
из ротанга в левой руке, сабля дао в правой.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V

u = aot.Unit("bubing", "chinese")
P = cn.warrior_points()
WDIR = V((-0.05, 0.12, 1.0)).normalized()
n = V((0.3, -1, 0)).normalized()
cn.rig(u, P, {"weapon": (P["HA"]["R"], P["HA"]["R"] + WDIR * 0.7, "hand.R"),
              "shield": (P["HA"]["L"], P["HA"]["L"] + n * 0.12, "forearm.L")})

cn.body(u, P, torso=cn.GREY, robe=cn.RED, trousers="#5a5d58", quilting=cn.RED_DARK, belt=cn.RED_DARK, lower_arm=cn.GREY)
cn.helmet(u, "soft", color=cn.RED_DARK, plume=cn.RED, trim=cn.LACQUER)
cn.dao(u, "dao", aot.tool_frame(P["HA"]["R"], WDIR, (0, -1, 0)), "weapon")
cn.round_shield(u, "shield", P["HA"]["L"] + n * 0.085, n, 0.30, "shield")

u.stage()
u.renders(closeup_center=(0, -0.05, 1.32))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6, upper=lambda p: {"upperarm.R": (6 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", cn.chop_keys(), loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
