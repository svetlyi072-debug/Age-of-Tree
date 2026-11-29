r"""Олень (белохвостый) — животное пустыни и джунглей (Теночтитлан, Бейдзин, Тикаль), источник еды.

Скелет и анимации общие для животных (lib/beast.py). Клипы: idle (пасётся), walk (бег), death.
Запуск: .\blender\run.ps1 blender\animals\deer.py
Результат: godot/assets/models/animals/deer/deer.glb
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import aot
import beast
import horse
from aot import V

S = 0.72
COAT, COAT_DARK, WHITE, LEG, HOOF = "#a8764a", "#7e5634", "#efe7d8", "#8a6040", "#2a201a"
ANTLER, EYE, NOSE = "#d8c8a4", "#16110e", "#221a16"


def p(v):
    return V(v) * S


BODY = horse.BODY_C * S
NECK = (p((0, -0.58, 1.36)), p((0, -0.86, 1.78)))
HEAD = (p((0, -0.86, 1.78)), p((0, -1.14, 1.62)))
TAIL = (p((0, 0.74, 1.40)), p((0, 0.82, 1.48)))
LEGS = beast.legs_from_horse(S, spread=0.9)

u = aot.Unit("deer", "animals")
BONES = beast.bones(BODY, NECK, HEAD, TAIL, LEGS)
u.rig(BONES)
u.ellipsoid("body", (0.22, 0.58, 0.24), BODY, COAT, "horse", u=20, v=12)
u.ellipsoid("belly", (0.18, 0.46, 0.12), BODY + V((0, 0, -0.14)), WHITE, "horse", u=16, v=8)
u.ellipsoid("chest", (0.21, 0.20, 0.23), p((0, -0.52, 1.22)), COAT, "horse")
u.ellipsoid("rump", (0.22, 0.22, 0.22), p((0, 0.50, 1.26)), COAT, "horse")
u.limb("neck", NECK[0], NECK[1], 0.10, COAT, "horse_neck")
u.ellipsoid("throat", (0.07, 0.10, 0.10), NECK[0].lerp(NECK[1], 0.6) + V((0, -0.04, -0.05)), WHITE, "horse_neck")
u.limb("head", HEAD[0], HEAD[1], 0.085, COAT, "horse_head")
u.ellipsoid("muzzle", (0.065, 0.08, 0.065), p((0, -1.17, 1.58)), COAT_DARK, "horse_head")
u.ellipsoid("nose", (0.04, 0.025, 0.03), p((0, -1.24, 1.60)), NOSE, "horse_head", u=8, v=6)
for s, x in (("L", 1), ("R", -1)):
    u.ellipsoid(f"eye.{s}", (0.012, 0.02, 0.02), p((x * 0.085, -0.97, 1.79)), EYE, "horse_head", u=8, v=6)
    u.ellipsoid(f"ear.{s}", (0.035, 0.02, 0.085), p((x * 0.14, -0.86, 1.92)), COAT, "horse_head", rot=(0, x * 55, 0), u=8, v=6)
    a0, a1, a2 = p((x * 0.05, -0.88, 1.92)), p((x * 0.16, -0.84, 2.12)), p((x * 0.14, -0.98, 2.28))
    u.limb(f"antler0.{s}", a0, a1, 0.022, ANTLER, "horse_head", overlap=0.4, u=6, v=4)
    u.limb(f"antler1.{s}", a1, a2, 0.018, ANTLER, "horse_head", overlap=0.4, u=6, v=4)
    u.limb(f"tine.{s}", a1, p((x * 0.24, -0.78, 2.24)), 0.015, ANTLER, "horse_head", overlap=0.3, u=6, v=4)
u.limb("tail", TAIL[0], TAIL[1], 0.05, COAT, "horse_tail")
u.ellipsoid("tail_white", (0.05, 0.03, 0.07), TAIL[1] + V((0, 0.03, 0)), WHITE, "horse_tail")
for s in ("L", "R"):
    for part in ("front", "back"):
        top, joint, hf = LEGS[f"{part}.{s}"]
        u.limb(f"{part}_upper.{s}", top, joint, 0.07 if part == "front" else 0.085, COAT, f"leg_{part}_upper.{s}", overlap=0.4)
        u.limb(f"{part}_lower.{s}", joint, hf, 0.032, LEG, f"leg_{part}_lower.{s}")
        u.ellipsoid(f"{part}_hoof.{s}", (0.04, 0.055, 0.035), hf - V((0, 0.01, 0.025)), HOOF, f"leg_{part}_lower.{s}")

beast.clips(u, BONES)
beast.finish(u, (0, -0.1, 0.95), 3.0, dict(center=(0.55, -0.25, 0.4), scale=3.8), p((0, -0.9, 1.8)), 1.4,
             ground="#c9b083")
