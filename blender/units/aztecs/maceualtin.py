r"""Масеуальтин (Ацтеки, Пирамида): простой воин из общинников.

Запуск: .\blender\run.ps1 blender\units\aztecs\maceualtin.py
GDD: 40 HP, 10–11 рубящего, +5 против всадников, скорость 2.
Образ: простой стёганый хлопковый жилет, набедренная повязка, повязка на голове с одним белым пером,
небольшой круглый щит с синей росписью, макуауитль. Без украшений — низкий статус.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as az
from aot import V

u = aot.Unit("maceualtin", "aztecs")
P = az.warrior_points()
WDIR = V((-0.05, 0.12, 1.0)).normalized()
WBASE = P["HA"]["R"] - WDIR * 0.02
az.rig(u, P, {"weapon": (WBASE, WBASE + WDIR * 0.7, "hand.R"),
              "shield": (P["HA"]["L"], P["HA"]["L"] + V((0.3, -1, 0)).normalized() * 0.12, "forearm.L")})

az.body(u, P, torso=az.COTTON_SHADE, quilting=az.QUILT, belt=az.TERRA)
az.headband(u, az.RED, feathers=(az.WHITE,))
az.macuahuitl(u, "macuahuitl", aot.tool_frame(WBASE, WDIR, (0, -1, 0)), "weapon")
n = V((0.3, -1, 0)).normalized()
az.chimalli(u, "shield", P["HA"]["L"] + n * 0.08, n, 0.20, "#d9cfae", az.BLUE, "shield", fringe=(az.WHITE,), ring=az.BLUE)

u.stage()
u.renders(closeup_center=(0, -0.05, 1.32))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6, upper=lambda p: {"upperarm.R": (6 * aot.math.cos(p), 0, 0)}), loop=True)
u.clip("attack", az.chop_keys(), loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
