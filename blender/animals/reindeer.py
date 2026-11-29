r"""Северный олень — животное Мидгарда, источник еды (GDD §3: «Еда — ... животные»).

Скелет и анимации как у коня из lib/horse.py (без всадника), фигура в 0.82 размера коня.
Клипы: idle (пасётся: шея опущена, жуёт), walk (бег), death (падает на бок).

Запуск: .\blender\run.ps1 blender\animals\reindeer.py
Результат: godot/assets/models/animals/reindeer/reindeer.glb, рендеры в blender/renders/reindeer/.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import aot
import horse
from aot import V

S = 0.82
COAT, COAT_DARK, MANE, BELLY = "#7d6a58", "#5a4a3c", "#ece5d6", "#d8cfbe"
LEG, HOOF, MUZZLE, ANTLER, EYE = "#4e4136", "#2a221c", "#3a302a", "#d8c8a4", "#16110e"


def p(v):
    return V(v) * S


BODY_C = horse.BODY_C * S
NECK_A, NECK_B = p((0, -0.58, 1.34)), p((0, -0.84, 1.66))
HEAD_A, HEAD_B = p((0, -0.84, 1.66)), p((0, -1.14, 1.50))
TAIL_A, TAIL_B = p((0, 0.72, 1.36)), p((0, 0.80, 1.26))
LEGS = {k: tuple(q * S for q in v) for k, v in horse.LEG.items()}

u = aot.Unit("reindeer", "animals")
u.glb = aot.REPO / "godot" / "assets" / "models" / "animals" / "reindeer" / "reindeer.glb"
bones = {
    "root": ((0, 0, 0), (0, 0, 0.12), None),
    "horse": (BODY_C, BODY_C + V((0, -0.4, 0)), "root"),
    "horse_neck": (NECK_A, NECK_B, "horse"),
    "horse_head": (HEAD_A, HEAD_B, "horse_neck"),
    "horse_tail": (TAIL_A, TAIL_B, "horse"),
}
for s in ("L", "R"):
    for part in ("front", "back"):
        top, joint, hoof = LEGS[f"{part}.{s}"]
        bones[f"leg_{part}_upper.{s}"] = (top, joint, "horse")
        bones[f"leg_{part}_lower.{s}"] = (joint, hoof, f"leg_{part}_upper.{s}")
u.rig(bones)

# ---------------------------------------------------------------- тело
u.ellipsoid("body", (0.25, 0.62, 0.27), BODY_C, COAT, "horse", u=20, v=12)
u.ellipsoid("belly", (0.21, 0.50, 0.14), BODY_C + V((0, 0.02, -0.15)), BELLY, "horse", u=16, v=8)
u.ellipsoid("chest", (0.24, 0.22, 0.26), p((0, -0.52, 1.20)), COAT, "horse")
u.ellipsoid("rump", (0.25, 0.25, 0.25), p((0, 0.50, 1.24)), COAT, "horse")
u.ellipsoid("rump_patch", (0.16, 0.06, 0.15), p((0, 0.72, 1.22)), MANE, "horse")
u.limb("neck", NECK_A, NECK_B, 0.13, COAT, "horse_neck")
u.ellipsoid("neck_mane", (0.15, 0.24, 0.20), NECK_A.lerp(NECK_B, 0.45) + V((0, -0.04, -0.10)), MANE, "horse_neck",
            rot=(-30, 0, 0))
u.limb("head", HEAD_A, HEAD_B, 0.10, COAT_DARK, "horse_head")
u.ellipsoid("muzzle", (0.085, 0.10, 0.085), p((0, -1.17, 1.47)), MUZZLE, "horse_head")
u.ellipsoid("nose", (0.05, 0.03, 0.03), p((0, -1.25, 1.49)), "#24201c", "horse_head", u=8, v=6)
for s, x in (("L", 1), ("R", -1)):
    u.ellipsoid(f"eye.{s}", (0.012, 0.022, 0.022), p((x * 0.095, -0.95, 1.67)), EYE, "horse_head", u=8, v=6)
    u.ellipsoid(f"ear.{s}", (0.03, 0.025, 0.07), p((x * 0.13, -0.86, 1.78)), COAT_DARK, "horse_head",
                rot=(0, x * 50, 0), u=8, v=6)
    # рога: главный ствол назад-вверх, отростки вперёд
    b0 = p((x * 0.06, -0.86, 1.80))
    b1 = p((x * 0.22, -0.78, 2.10))
    b2 = p((x * 0.33, -0.62, 2.38))
    b3 = p((x * 0.30, -0.46, 2.62))
    b4 = p((x * 0.20, -0.40, 2.78))
    for k, (a, b) in enumerate(((b0, b1), (b1, b2), (b2, b3), (b3, b4))):
        u.limb(f"antler{k}.{s}", a, b, 0.035 - 0.004 * k, ANTLER, "horse_head", overlap=0.4, u=8, v=6)
    u.limb(f"tine_brow.{s}", b0.lerp(b1, 0.4), p((x * 0.10, -1.05, 2.02)), 0.025, ANTLER, "horse_head", overlap=0.3, u=8, v=6)
    u.limb(f"tine_mid.{s}", b2, p((x * 0.42, -0.80, 2.55)), 0.022, ANTLER, "horse_head", overlap=0.3, u=8, v=6)
    u.limb(f"tine_top.{s}", b3, p((x * 0.42, -0.56, 2.80)), 0.02, ANTLER, "horse_head", overlap=0.3, u=8, v=6)
u.limb("tail", TAIL_A, TAIL_B, 0.06, MANE, "horse_tail")
for s in ("L", "R"):
    for part in ("front", "back"):
        top, joint, hf = LEGS[f"{part}.{s}"]
        u.limb(f"{part}_upper.{s}", top, joint, 0.085 if part == "front" else 0.10, COAT, f"leg_{part}_upper.{s}",
               overlap=0.4)
        u.ellipsoid(f"{part}_joint.{s}", (0.05, 0.055, 0.055), joint, LEG, f"leg_{part}_lower.{s}")
        u.limb(f"{part}_lower.{s}", joint, hf, 0.042, LEG, f"leg_{part}_lower.{s}")
        u.ellipsoid(f"{part}_fetlock.{s}", (0.06, 0.06, 0.05), hf + V((0, 0, 0.06)), MANE, f"leg_{part}_lower.{s}")
        u.ellipsoid(f"{part}_hoof.{s}", (0.07, 0.085, 0.045), hf - V((0, 0.01, 0.035)), HOOF, f"leg_{part}_lower.{s}")

# ---------------------------------------------------------------- анимации
BONES = set(bones)


def only(pose):
    """Позы коня без костей всадника."""
    return {k: {b: v for b, v in d.items() if b in BONES} for k, d in pose.items()}


graze = lambda neck, head, tail: {"rot": {"horse_neck": (neck, 0, 0), "horse_head": (head, 0, 0),
                                          "horse_tail": (0, 0, tail)}}
u.clip("idle", [(0, graze(48, 28, 0)), (12, graze(52, 34, 12)), (24, graze(48, 26, -8)), (36, graze(50, 32, 4))],
       loop=True)
u.clip("walk", [(f, only(pose)) for f, pose in horse.gallop_keys(step=3)], loop=True)
u.clip("death", [(f, only(pose)) for f, pose in horse.death_keys()], loop=False)

u.view_center, u.view_scale = V((0, -0.15, 1.15)), 3.6
u.death_view = dict(center=(0.65, -0.3, 0.45), scale=4.6)
u.stage(radius=1.6)
import bpy
bpy.data.objects["ground"].data.materials[0] = u.mat("#e4ebf2", 0.9)
u.renders(closeup_center=p((0, -0.8, 1.9)), closeup_scale=1.6)
u.thumbnails()
u.save_and_export()
