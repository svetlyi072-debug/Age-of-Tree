r"""Иконки игры для всех платформ из одного исходника godot/assets/sprites/icon.png.

Запуск (из любой папки):  python -P tools\make_icons.py

Что получается:
  godot/icon.png                       512×512 — иконка проекта и окна (Linux, Windows, редактор);
  godot/assets/icon/age_of_tree.ico    Windows: 16–256 px, мелкие размеры слегка подчёркнуты резкостью;
  godot/assets/icon/age_of_tree.icns   macOS: 16–1024 px, по сетке macOS (поля, скруглённый квадрат, тень).
Пути прописаны в godot/project.godot (application/config/icon, windows_native_icon, macos_native_icon).
"""
import io
import struct
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "godot" / "assets" / "sprites" / "icon.png"
OUT_PNG = ROOT / "godot" / "icon.png"
OUT_DIR = ROOT / "godot" / "assets" / "icon"


def square(im: Image.Image) -> Image.Image:
    """Обрезка до квадрата по центру (на случай неквадратного исходника)."""
    w, h = im.size
    s = min(w, h)
    return im.crop(((w - s) // 2, (h - s) // 2, (w - s) // 2 + s, (h - s) // 2 + s))


def scaled(im: Image.Image, n: int) -> Image.Image:
    """Уменьшение до n×n; у мелких размеров — лёгкая резкость, чтобы череп и силуэты не расплывались."""
    out = im.resize((n, n), Image.LANCZOS)
    if n <= 48:
        out = out.filter(ImageFilter.UnsharpMask(radius=0.7, percent=80, threshold=2))
    elif n <= 128:
        out = out.filter(ImageFilter.UnsharpMask(radius=0.8, percent=35, threshold=2))
    return out


def png_bytes(im: Image.Image) -> bytes:
    buf = io.BytesIO()
    im.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def make_ico(src: Image.Image, path: Path) -> list[int]:
    """Windows .ico: набор размеров; файл собирается вручную (PNG внутри), чтобы у каждого размера была своя резкость."""
    sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
    frames = [(n, png_bytes(scaled(src, n))) for n in sizes]
    head = struct.pack("<HHH", 0, 1, len(frames))
    offset = 6 + 16 * len(frames)
    entries, data = b"", b""
    for n, blob in frames:
        entries += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(blob), offset + len(data))
        data += blob
    path.write_bytes(head + entries + data)
    return sizes


def mac_artwork(src: Image.Image) -> Image.Image:
    """Иконка по сетке macOS: рисунок 824×824 внутри 1024×1024, скруглённый квадрат, мягкая тень."""
    full, art, radius = 1024, 824, 185
    face = src.resize((art, art), Image.LANCZOS).convert("RGBA")
    mask = Image.new("L", (art * 2, art * 2), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, art * 2 - 1, art * 2 - 1], radius=radius * 2, fill=255)
    mask = mask.resize((art, art), Image.LANCZOS)
    face.putalpha(ImageChops.multiply(face.getchannel("A"), mask))
    canvas = Image.new("RGBA", (full, full), (0, 0, 0, 0))
    shadow = Image.new("RGBA", (full, full), (0, 0, 0, 0))
    shadow.paste((0, 0, 0, 105), ((full - art) // 2, (full - art) // 2 + 12), mask)
    canvas.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(14)))
    canvas.alpha_composite(face, ((full - art) // 2, (full - art) // 2))
    return canvas


def make_icns(src: Image.Image, path: Path) -> list[int]:
    """macOS .icns: PNG-блоки всех размеров (в том числе @2x)."""
    art = mac_artwork(src)
    chunks = [
        (b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024),
        (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512),
    ]
    body = b""
    for kind, n in chunks:
        blob = png_bytes(art if n == 1024 else art.resize((n, n), Image.LANCZOS))
        body += kind + struct.pack(">I", len(blob) + 8) + blob
    path.write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)
    return [n for _, n in chunks]


def main() -> None:
    src = square(Image.open(SRC).convert("RGBA"))
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    src.resize((512, 512), Image.LANCZOS).convert("RGB").save(OUT_PNG, optimize=True)
    print("png :", OUT_PNG.relative_to(ROOT), OUT_PNG.stat().st_size, "байт")
    ico = OUT_DIR / "age_of_tree.ico"
    print("ico :", ico.relative_to(ROOT), make_ico(src, ico), ico.stat().st_size, "байт")
    icns = OUT_DIR / "age_of_tree.icns"
    print("icns:", icns.relative_to(ROOT), make_icns(src, icns), icns.stat().st_size, "байт")


if __name__ == "__main__":
    main()
