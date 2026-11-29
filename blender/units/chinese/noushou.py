r"""Нушоу (Китайцы, Императорская казарма): арбалетчик.

Запуск: .\blender\run.ps1 blender\units\chinese\noushou.py
GDD: 150 HP, 13–14 колющего (дальний бой) и 10–12 рубящего (ближний), скорость 2.
Образ: большой деревянный арбалет с бронзовым спуском у плеча, стёганая тёмно-зелёная куртка с красной
каймой, войлочная шапка с коротким красным плюмажем, колчан болтов и короткая сабля на поясе.
Выстрел: болт прячется, летит отдельная модель chinese/crossbow_bolt/crossbow_bolt.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as cn
from aot import V, HIDDEN

JACKET, EDGE = "#3a5a42", cn.RED


def bolt_model(u, prefix, start, end, bone, r=0.012):
    start, end = V(start), V(end)
    d = (end - start).normalized()
    u.limb(f"{prefix}_shaft", start, end - d * 0.05, r, cn.WOOD, bone, overlap=0.1, u=6, v=4)
    u.cone(f"{prefix}_tip", end - d * 0.06, end, r * 2.3, cn.IRON, bone, segs=5)
    frame = aot.tool_frame(start, d, (0, 0, 1))
    for i, ang in enumerate((0, 120, 240)):
        u.slab(f"{prefix}_fletch{i}", [(0.0, 0.0), (0.025, 0.012), (0.025, 0.06), (0.0, 0.05)], 0.004, cn.WHITE, bone,
               frame @ aot.rot_m((0, 0, ang)), rough=0.8)


u = aot.Unit("noushou", "chinese")
P = dict(SH={"L": V((0.25, 0.0, 1.37)), "R": V((-0.25, 0.0, 1.37))},
         EL={"L": V((0.12, -0.35, 1.18)), "R": V((-0.32, -0.10, 1.20))},
         HA={"L": V((-0.04, -0.55, 1.36)), "R": V((-0.12, -0.30, 1.36))})
P.update(cn.legs_stance())
STOCK = V((-0.13, -0.05, 1.40))
FWD = V((0.03, -1.0, 0.03)).normalized()
XB = aot.tool_frame(STOCK, FWD, (1, 0, 0))   # локальная Z вперёд по ложу, X — вбок (плечи лука)
cn.rig(u, P, {"crossbow": (P["HA"]["R"], P["HA"]["R"] + FWD * 0.3, "hand.R"),
              "bolt": (XB @ V((0, 0.02, 0.30)), XB @ V((0, 0.02, 0.72)), "crossbow")})

cn.body(u, P, torso=JACKET, robe=JACKET, trousers="#4a4d48", quilting=EDGE, belt=cn.LACQUER, lower_arm=JACKET)
u.ellipsoid("robe_hem", (0.24, 0.185, 0.015), (0, 0, 0.70), EDGE, "hips", u=24, v=4)
cn.helmet(u, "felt", color="#2f3d33", plume=cn.RED)
# колчан болтов и сабля на поясе
u.limb("quiver", V((0.22, 0.05, 0.78)), V((0.24, 0.10, 1.05)), 0.05, cn.LEATHER, "hips", overlap=0.1)
for k in range(3):
    u.cone(f"quiver_fletch{k}", V((0.23 + 0.015 * (k - 1), 0.10, 1.04)), V((0.23 + 0.015 * (k - 1), 0.11, 1.12)), 0.015,
           cn.WHITE, "hips", segs=4)
cn.dao(u, "sword", aot.tool_frame(V((-0.22, 0.02, 0.96)), V((-0.1, 0.25, -1)), (0, -1, 0)), "hips", length=0.45)
# арбалет: ложе, плечи, тетива взведена на орех, бронзовый спуск
u.rbox("xb_stock", (0.05, 0.05, 0.66), (0, 0, 0.30), cn.WOOD, "crossbow", matrix=XB, roundness=0.4)
u.rbox("xb_trigger", (0.03, 0.06, 0.08), (0, -0.05, 0.16), cn.BRASS, "crossbow", matrix=XB, roundness=0.4, rough=0.35)
u.rbox("xb_nut", (0.04, 0.04, 0.04), (0, 0.03, 0.30), cn.BRASS, "crossbow", matrix=XB, roundness=0.4, rough=0.35)
for s, x in (("L", 1), ("R", -1)):
    u.limb(f"xb_prod.{s}", XB @ V((0, 0, 0.60)), XB @ V((x * 0.33, 0, 0.53)), 0.018, cn.LACQUER, "crossbow", overlap=0.2)
    u.limb(f"xb_string.{s}", XB @ V((x * 0.33, 0, 0.53)), XB @ V((0, 0.03, 0.30)), 0.005, "#d8c8a0", "crossbow",
           overlap=0.0, u=6, v=4)
bolt_model(u, "bolt", XB @ V((0, 0.02, 0.30)), XB @ V((0, 0.02, 0.72)), "bolt")

u.stage()
u.renders(closeup_center=(0, -0.15, 1.35))
G = aot.merge
GONE = {"scale": {"bolt": HIDDEN}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6), loop=True)
u.clip("attack", [
    (0, {}),
    (4, {"rot": {"spine": (-2, 0, 0)}}),                                           # прицел
    (6, G(aot.arms_x(-6), {"rot": {"spine": (-5, 0, 0)}})),                        # выстрел, отдача
    (7, G(GONE, aot.arms_x(-6), {"rot": {"spine": (-5, 0, 0)}})),                  # болт летит
    (12, G(GONE, aot.arms_x(35), {"rot": {"spine": (15, 0, 0)}, "loc": {"hips": (0, 0, -0.05)}})),  # перезарядка
    (18, G(GONE, aot.arms_x(5), {"rot": {"spine": (2, 0, 0)}})),
], loop=True, end=22)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()

p = aot.Unit("crossbow_bolt", "chinese")
p.single_bone_rig()
bolt_model(p, "bolt", (0, 0.22, 0), (0, -0.22, 0), "root", r=0.014)
p.save_and_export()
