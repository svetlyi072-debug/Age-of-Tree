r"""Курсоры мыши для игры: золотая стрелка, меч (атака), топор (дерево), кирка (камень/руда),
серп (еда), молоток (стройка), запрет (здесь строить нельзя).

Рисуются в 4 раза крупнее и уменьшаются (гладкие края). Нужен Python с Pillow:
    python -P tools\make_cursors.py
Результат: godot/assets/ui/cursors/<имя>.png (48×48) и hotspots.json — точка «острия» каждого курсора.
"""
import json
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[1] / "godot" / "assets" / "ui" / "cursors"
SIZE = 48
S = 4  # масштаб черновика
W = SIZE * S

OUTLINE = (40, 24, 12, 255)
GOLD_TOP, GOLD_BOTTOM = (255, 226, 130), (184, 124, 40)
STEEL_TOP, STEEL_BOTTOM = (236, 242, 248), (128, 142, 160)
WOOD_TOP, WOOD_BOTTOM = (176, 116, 62), (102, 62, 30)
RED = (196, 40, 32, 255)


def canvas():
    return Image.new("RGBA", (W, W), (0, 0, 0, 0))


def gradient_fill(poly, top, bottom, angle=90):
    """Многоугольник с линейным градиентом (по умолчанию сверху вниз) и тёмной обводкой."""
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).polygon(poly, fill=255)
    grad = Image.new("RGBA", (W, W))
    gd = ImageDraw.Draw(grad)
    a = math.radians(angle)
    for i in range(W * 2):
        t = i / (W * 2)
        c = tuple(int(top[k] + (bottom[k] - top[k]) * t) for k in range(3)) + (255,)
        # линия поперёк направления градиента
        cx, cy = W / 2 + (t - 0.5) * W * math.cos(a) * 1.5, W / 2 + (t - 0.5) * W * math.sin(a) * 1.5
        dx, dy = -math.sin(a) * W, math.cos(a) * W
        gd.line([(cx - dx, cy - dy), (cx + dx, cy + dy)], fill=c, width=3)
    layer = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    layer.paste(grad, (0, 0), mask)
    return layer


def stroke(img, poly, width=2.6, color=OUTLINE):
    d = ImageDraw.Draw(img)
    d.line(poly + [poly[0]], fill=color, width=int(width * S), joint="curve")


def thick_line(img, a, b, width, top, bottom, outline=True):
    """Толстый отрезок (рукоять, клинок) с градиентом поперёк и обводкой."""
    ax, ay = a
    bx, by = b
    L = math.hypot(bx - ax, by - ay)
    nx, ny = -(by - ay) / L * width / 2, (bx - ax) / L * width / 2
    poly = [(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)]
    ang = math.degrees(math.atan2(ny, nx))
    img.alpha_composite(gradient_fill(poly, top, bottom, ang))
    if outline:
        stroke(img, poly)
    return poly


def finish(img, name, hotspot, hotspots):
    # мягкая тень снизу-справа
    shadow = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    alpha = img.split()[3].filter(ImageFilter.GaussianBlur(S * 1.2))
    shadow.putalpha(alpha.point(lambda v: int(v * 0.45)))
    base = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    base.alpha_composite(shadow, (int(S * 1.5), int(S * 2)))
    base.alpha_composite(img)
    small = base.resize((SIZE, SIZE), Image.LANCZOS)
    small.save(OUT / f"{name}.png")
    hotspots[name] = hotspot


def p(x, y):
    """Координаты в клетках 48×48 → черновик."""
    return (x * S, y * S)


def arrow(hs):
    img = canvas()
    poly = [p(3, 2), p(3, 34), p(11, 27), p(17, 40), p(23, 37), p(17, 25), p(28, 25)]
    img.alpha_composite(gradient_fill(poly, GOLD_TOP, GOLD_BOTTOM))
    d = ImageDraw.Draw(img)
    d.line([p(6, 9), p(6, 26)], fill=(255, 246, 200, 200), width=int(1.4 * S))  # блик
    stroke(img, poly)
    finish(img, "arrow", [3, 2], hs)


def sword(hs):
    img = canvas()
    tip, base = p(3, 3), p(30, 30)
    thick_line(img, base, p(39, 39), 4.2 * S, WOOD_TOP, WOOD_BOTTOM)  # рукоять
    thick_line(img, p(24, 36), p(36, 24), 3.6 * S, GOLD_TOP, GOLD_BOTTOM)  # гарда
    blade = [tip, p(9, 4), p(31, 26), p(26, 31), p(4, 9)]
    img.alpha_composite(gradient_fill(blade, STEEL_TOP, STEEL_BOTTOM, 45))
    ImageDraw.Draw(img).line([p(5, 5), p(28, 28)], fill=(255, 255, 255, 180), width=int(1.0 * S))
    stroke(img, blade)
    d = ImageDraw.Draw(img)
    d.ellipse([p(37, 37), p(43, 43)], fill=GOLD_BOTTOM + (255,), outline=OUTLINE, width=int(2 * S))  # навершие
    finish(img, "attack", [3, 3], hs)


def axe(hs):
    img = canvas()
    thick_line(img, p(8, 8), p(40, 40), 4.0 * S, WOOD_TOP, WOOD_BOTTOM)
    # лезвие сбоку от топорища: широкий изогнутый край вниз-влево, обух вверх-вправо
    head = [p(9, 9), p(1.5, 12.5), p(1.5, 17.5), p(5, 21.5), p(11.5, 24.5), p(17, 17), p(19, 12.5), p(13.5, 7)]
    img.alpha_composite(gradient_fill(head, STEEL_TOP, STEEL_BOTTOM, 45))
    ImageDraw.Draw(img).line([p(2.5, 13.5), p(3, 18), p(6, 21), p(11, 23.5)], fill=(255, 255, 255, 200), width=int(1.0 * S))
    stroke(img, head)
    finish(img, "wood", [3, 17], hs)


def pickaxe(hs):
    img = canvas()
    thick_line(img, p(18, 16), p(40, 40), 4.0 * S, WOOD_TOP, WOOD_BOTTOM)
    head = [p(2, 12), p(7, 6), p(14, 4), p(22, 6), p(30, 10), p(32, 16), p(24, 13), p(17, 12), p(10, 13), p(5, 17)]
    img.alpha_composite(gradient_fill(head, STEEL_TOP, STEEL_BOTTOM, 30))
    stroke(img, head)
    finish(img, "mine", [2, 13], hs)


def sickle(hs):
    img = canvas()
    thick_line(img, p(22, 26), p(38, 42), 4.2 * S, WOOD_TOP, WOOD_BOTTOM)
    outer = [(W * 0.5 + math.cos(a) * W * 0.40, W * 0.42 + math.sin(a) * W * 0.36) for a in
             [math.radians(t) for t in range(200, 380, 12)]]
    inner = [(W * 0.52 + math.cos(a) * W * 0.30, W * 0.46 + math.sin(a) * W * 0.25) for a in
             [math.radians(t) for t in range(372, 196, -12)]]
    blade = outer + inner
    img.alpha_composite(gradient_fill(blade, STEEL_TOP, STEEL_BOTTOM, 60))
    stroke(img, blade)
    finish(img, "food", [3, 20], hs)


def hammer(hs):
    img = canvas()
    thick_line(img, p(16, 16), p(40, 40), 4.0 * S, WOOD_TOP, WOOD_BOTTOM)
    head = [p(3, 14), p(14, 3), p(22, 11), p(11, 22)]
    img.alpha_composite(gradient_fill(head, STEEL_TOP, STEEL_BOTTOM, 45))
    stroke(img, head)
    finish(img, "build", [8, 8], hs)


def forbidden(hs):
    img = canvas()
    d = ImageDraw.Draw(img)
    d.ellipse([p(6, 6), p(42, 42)], outline=OUTLINE, width=int(8 * S))
    d.ellipse([p(7, 7), p(41, 41)], outline=RED, width=int(5 * S))
    d.line([p(14, 34), p(34, 14)], fill=OUTLINE, width=int(8 * S))
    d.line([p(14, 34), p(34, 14)], fill=RED, width=int(5 * S))
    finish(img, "forbidden", [24, 24], hs)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    hs = {}
    for fn in (arrow, sword, axe, pickaxe, sickle, hammer, forbidden):
        fn(hs)
    (OUT / "hotspots.json").write_text(json.dumps(hs, indent=1), encoding="utf-8")
    # лист для просмотра
    sheet = Image.new("RGBA", (len(hs) * 96, 96), (58, 64, 58, 255))
    for k, name in enumerate(hs):
        sheet.alpha_composite(Image.open(OUT / f"{name}.png").resize((96, 96), Image.NEAREST), (k * 96, 0))
    sheet.save(OUT.parents[3] / "tools" / "cursors_preview.png")
    print("курсоры:", ", ".join(hs))


if __name__ == "__main__":
    main()
