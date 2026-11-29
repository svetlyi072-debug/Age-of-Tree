r"""Цише (Китайцы, Императорская кавалерийня): конный лучник.

Запуск: .\blender\run.ps1 blender\units\chinese\qishe.py
GDD: 90 HP, 13–17 колющего, +7 против ближней пехоты, дальность 5 клеток, точность 70%, скорость 4.
Образ: лёгкий всадник в меховой шапке и стёганом синем халате, составной лук натянут влево-вперёд,
колчан у бедра; быстрый рыжий конь с простым седлом, без брони.
Выстрел: стрела прячется, летит отдельная модель chinese/arrow/arrow.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as cn
import horse
from aot import V, HIDDEN


def arrow_model(u, prefix, start, end, bone, r=0.01):
    start, end = V(start), V(end)
    d = (end - start).normalized()
    u.limb(f"{prefix}_shaft", start, end - d * 0.05, r, cn.WOOD, bone, overlap=0.1, u=6, v=4)
    u.cone(f"{prefix}_tip", end - d * 0.06, end, r * 2.2, cn.IRON, bone, segs=5)
    frame = aot.tool_frame(start, d, (0, 0, 1))
    for i, ang in enumerate((0, 120, 240)):
        u.slab(f"{prefix}_fletch{i}", [(0.0, 0.0), (0.03, 0.015), (0.03, 0.08), (0.0, 0.065)], 0.004, cn.WHITE, bone,
               frame @ aot.rot_m((0, 0, ang)), rough=0.8)


u = aot.Unit("qishe", "chinese")
horse.setup_view(u)
UP = horse.UP
GRIP, DRAW = V((0.48, -0.40, 2.12)), V((0.04, -0.06, 2.18))
P = horse.rider_points(SH={"L": V((0.25, 0.0, 1.37)) + UP, "R": V((-0.25, 0.0, 1.37)) + UP},
                       EL={"L": V((0.38, -0.20, 1.31)) + UP, "R": V((-0.18, 0.12, 1.30)) + UP},
                       HA={"L": GRIP, "R": DRAW})
u.rig(horse.bones(P, {"bow": (GRIP, GRIP + V((0, 0, 0.3)), "hand.L"),
                      "arrow": (DRAW, DRAW + (GRIP - DRAW).normalized() * 0.7, "hand.R")}))

horse.build(u, coat="#a35a2a", dark="#7a4020", mane="#5a2e14", muzzle="#7a4a2a", feather="#e0cfae",
            cloth=None, saddle=cn.LEATHER, leather="#3a2414", stud=cn.BRASS)
u.ellipsoid("saddle_pad", (0.22, 0.30, 0.03), (0, 0.04, 1.52), cn.BLUE, "horse")
cn.body(u, P, torso=cn.BLUE, robe=cn.BLUE, trousers="#4a4d48", belt=cn.LEATHER, quilting="#2c4466", dz=UP.z, dy=UP.y)
cn.helmet(u, "fur", color=cn.RED_DARK, dz=UP.z, dy=UP.y)
u.limb("quiver", V((-0.24, 0.10, 1.72)), V((-0.27, 0.22, 1.98)), 0.05, cn.LEATHER, "hips", overlap=0.1)
for k in range(3):
    u.cone(f"quiver_fletch{k}", V((-0.27 + 0.015 * (k - 1), 0.22, 1.97)), V((-0.28 + 0.015 * (k - 1), 0.25, 2.06)), 0.016,
           cn.WHITE, "hips", segs=4)
cn.bow(u, "bow", GRIP + V((-0.02, 0.05, 0.55)), GRIP, GRIP + V((-0.02, 0.05, -0.55)), "bow", string_to=DRAW, width=0.03)
arrow_model(u, "arrow", DRAW, DRAW + (GRIP - DRAW).normalized() * 0.72, "arrow")

u.stage()
u.renders(closeup_center=(0.1, -0.05, 2.12))
G = aot.merge
GONE = {"scale": {"arrow": HIDDEN}}
u.clip("idle", horse.idle_keys(), loop=True)
u.clip("walk", horse.gallop_keys(rider=lambda p: {"spine": (6, 0, 0)}), loop=True)
u.clip("attack", [  # выстрел на скаку: поворот корпуса к цели, спуск, рука к колчану
    (0, {}),
    (5, {"rot": {"spine": (-3, 0, 10), "upperarm.R": (0, 0, 6)}}),
    (8, {"rot": {"spine": (-3, 0, 12), "upperarm.R": (0, 0, 20)}}),
    (9, G(GONE, {"rot": {"spine": (-3, 0, 12), "upperarm.R": (0, 0, 20)}})),
    (14, G(GONE, {"rot": {"spine": (2, 0, 0), "upperarm.R": (30, 0, -10)}})),
], loop=True, end=19)
u.clip("death", horse.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()

p = aot.Unit("arrow", "chinese")
p.single_bone_rig()
arrow_model(p, "arrow", (0, 0.36, 0), (0, -0.36, 0), "root", r=0.012)
p.save_and_export()
