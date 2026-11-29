r"""Общее для животных-источников еды: скелет в духе коня (lib/horse.py) без всадника и его анимации.

Кости: root, horse (тело), horse_neck, horse_head, horse_tail, leg_front|back_upper|lower.L/.R —
имена как у коня, чтобы брать готовые позы бега и падения. Клипы: idle (пасётся), walk (бег), death.
"""
import bpy

import aot
import horse
from aot import V


def bones(body, neck, head, tail, legs):
    """legs: {"front.L": (верх, сустав, копыто), ...}."""
    b = {
        "root": ((0, 0, 0), (0, 0, 0.12), None),
        "horse": (body, body + V((0, -0.3, 0)), "root"),
        "horse_neck": (neck[0], neck[1], "horse"),
        "horse_head": (head[0], head[1], "horse_neck"),
        "horse_tail": (tail[0], tail[1], "horse"),
    }
    for s in ("L", "R"):
        for part in ("front", "back"):
            top, joint, hoof = legs[f"{part}.{s}"]
            b[f"leg_{part}_upper.{s}"] = (top, joint, "horse")
            b[f"leg_{part}_lower.{s}"] = (joint, hoof, f"leg_{part}_upper.{s}")
    return b


def legs_from_horse(scale, spread=1.0, height=1.0):
    """Ноги коня, уменьшенные в scale раз; height — дополнительное укорачивание (кабан коротконогий)."""
    out = {}
    for k, (top, joint, hoof) in horse.LEG.items():
        f = lambda p: V((p.x * scale * spread, p.y * scale, p.z * scale * height))
        out[k] = (f(top), f(joint), f(hoof))
    return out


def clips(u, bone_names, graze=(48, 28)):
    names = set(bone_names)

    def only(pose):
        return {k: {b: v for b, v in d.items() if b in names} for k, d in pose.items()}

    n, h = graze
    g = lambda dn, dh, tail: {"rot": {"horse_neck": (n + dn, 0, 0), "horse_head": (h + dh, 0, 0), "horse_tail": (0, 0, tail)}}
    u.clip("idle", [(0, g(0, 0, 0)), (12, g(4, 6, 12)), (24, g(0, -2, -8)), (36, g(2, 4, 4))], loop=True)
    u.clip("walk", [(f, only(p)) for f, p in horse.gallop_keys(step=3)], loop=True)
    u.clip("death", [(f, only(p)) for f, p in horse.death_keys()], loop=False)


def finish(u, view_center, view_scale, death_view, closeup_center, closeup_scale, ground="#7a8a6a", radius=1.4):
    u.view_center, u.view_scale = V(view_center), view_scale
    u.death_view = death_view
    u.stage(radius=radius)
    bpy.data.objects["ground"].data.materials[0] = u.mat(ground, 0.9)
    u.renders(closeup_center=closeup_center, closeup_scale=closeup_scale)
    u.thumbnails()
    u.save_and_export()
