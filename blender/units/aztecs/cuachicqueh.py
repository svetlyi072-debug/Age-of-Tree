r"""Кучикве (Ацтеки, Юный дом): элитный воин, «остриженный».

Запуск: .\blender\run.ps1 blender\units\aztecs\cuachicqueh.py
GDD: 180 HP, 20–22 рубящего, +15 против всадников, скорость 2 — самая тяжёлая ацтекская пехота.
Образ: голова выбрита, по центру гребень чёрных волос; лицо и руки раскрашены красным и синим;
толстый стёганый доспех цвета красной охры, широкие плечи; тяжёлый двуручный макуауитль.
Поза и удар как у Берсерка: двуручный хват наискосок, удар корпусом и одинаковым поворотом плеч.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import aot
import common as az
from aot import V

ARMOR, ARMOR_QUILT = "#a8302a", "#7e221d"

u = aot.Unit("cuachicqueh", "aztecs")
W_BOTTOM, W_TOP = V((-0.20, -0.36, 0.90)), V((0.44, -0.08, 1.86))
on_w = lambda t: W_BOTTOM.lerp(W_TOP, t)
P = dict(
    SH={"L": V((0.32, 0.0, 1.37)), "R": V((-0.32, 0.0, 1.37))},
    EL={"L": V((0.36, -0.16, 1.10)), "R": V((-0.38, -0.14, 1.10))},
    HA={"L": on_w(0.45), "R": on_w(0.12)},
    HIP={"L": V((0.13, 0.0, 0.84)), "R": V((-0.13, 0.0, 0.84))},
    KN={"L": V((0.20, -0.04, 0.47)), "R": V((-0.20, -0.04, 0.47))},
    AN={"L": V((0.22, 0.0, 0.12)), "R": V((-0.22, 0.0, 0.12))},
)
az.rig(u, P, {"weapon": (W_BOTTOM, W_TOP, "hand.L")})

az.body(u, P, torso=ARMOR, torso_r=(0.29, 0.20, 0.29), pelvis=ARMOR, belt=az.GOLD, quilting=ARMOR_QUILT,
        loincloth=az.WHITE, hair=False, arm_colors={"L": (az.BLUE, az.BLUE), "R": (az.RED, az.RED)})
# выбритая голова с гребнем, раскраска лица: левая половина синяя, правая красная
u.rbox("hair_ridge", (0.05, 0.32, 0.07), (0, 0.0, 1.735), az.HAIR, "head", roundness=0.7)
u.rbox("hair_lock", (0.05, 0.06, 0.12), (0, 0.15, 1.70), az.HAIR, "head", rot=(-30, 0, 0), roundness=0.7)
u.rbox("face_paint.L", (0.075, 0.012, 0.13), (0.075, -0.135, 1.58), az.BLUE, "head", rot=(0, -12, -20), roundness=0.6)
u.rbox("face_paint.R", (0.075, 0.012, 0.13), (-0.075, -0.135, 1.58), az.RED, "head", rot=(0, 12, 20), roundness=0.6)
for s, x in (("L", 0.16), ("R", -0.16)):
    u.ellipsoid(f"shoulder_pad.{s}", (0.11, 0.11, 0.07), V((x * 2.05, 0.0, 1.42)), ARMOR, "spine")
    u.disc(f"earplug.{s}", (x * 0.93, -0.01, 1.55), (1 if x > 0 else -1, 0, 0), 0.028, 0.02, az.GOLD, "head", sides=10)

# тяжёлый двуручный макуауитль, клинок наружу и к камере
az.macuahuitl(u, "macuahuitl", aot.tool_frame(on_w(0.30), W_TOP - W_BOTTOM, (1, 0, 0.6)), "weapon",
              length=0.95, width=0.15, handle=0.5, teeth=8)

u.stage()
u.renders(closeup_center=(0, -0.05, 1.32))
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6), loop=True)
u.clip("attack", [
    (0, {}),
    (6, aot.merge({"rot": {"spine": (-10, 0, 32), "hips": (0, 0, 10), "head": (4, 0, -14),
                           "thigh.L": (8, 0, 0), "thigh.R": (-10, 0, 0)}}, aot.arms_x(-35))),
    (10, aot.merge({"rot": {"spine": (28, 0, -30), "hips": (0, 0, -12), "head": (-18, 0, 12),
                            "thigh.R": (-20, 0, 0), "shin.R": (15, 0, 0), "thigh.L": (12, 0, 0)},
                    "loc": {"hips": (0, 0, -0.06)}}, aot.arms_x(40))),
    (15, aot.merge({"rot": {"spine": (10, 0, -10), "hips": (0, 0, -4), "head": (-6, 0, 4), "thigh.R": (-8, 0, 0)},
                    "loc": {"hips": (0, 0, -0.02)}}, aot.arms_x(12))),
], loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
