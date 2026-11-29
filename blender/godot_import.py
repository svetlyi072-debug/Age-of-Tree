"""Настройки импорта моделей в Godot (файлы <модель>.glb.import).

1. Зацикливание клипов. В glTF нет признака «цикл», поэтому Godot импортирует все клипы как одноразовые.
   Клипам из LOOPED прописывается повтор (loop_mode = линейный).
2. Без автоматических LOD. Godot упрощает меш для дальних планов и выбрасывает мелкие отдельные детали:
   клубы дыма, пятна гари, обломки, инструменты. Модели и так низкополигональные.

Godot должен уже один раз импортировать модели (файлы .import создаёт он). После скрипта модели переимпортируются:

    godot --headless --path godot --import
    python -P blender\\godot_import.py
    godot --headless --path godot --import

Повторный запуск ничего не ломает: настройки каждый раз собираются заново по списку клипов в GLB.
"""
import json
import re
import struct
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
MODELS = REPO / "godot" / "assets" / "models"
LOOPED = {"idle", "walk", "gather_food", "gather_wood", "gather_mine", "burning"}  # attack, death, destroyed — один раз
LOOP_LINEAR = 1
PARAMS = {"meshes/generate_lods": "false"}


def glb_animations(path):
    data = path.read_bytes()
    magic, _version, _length = struct.unpack_from("<4sII", data, 0)
    if magic != b"glTF":
        raise ValueError(f"{path}: не GLB")
    chunk_len, chunk_type = struct.unpack_from("<I4s", data, 12)
    if chunk_type != b"JSON":
        raise ValueError(f"{path}: первый блок не JSON")
    gltf = json.loads(data[20:20 + chunk_len])
    return [a["name"] for a in gltf.get("animations", [])]


def subresources(anims):
    looped = sorted(a for a in anims if a in LOOPED)
    if not looped:
        return "{}"
    inner = ",\n".join(f'"{a}": {{\n"save_to_file/enabled": false,\n"settings/loop_mode": {LOOP_LINEAR}\n}}' for a in looped)
    return '{\n"animations": {\n' + inner + "\n}\n}"


def set_param(text, key, value, path):
    # значение может занимать несколько строк: до следующего ключа вида "что-то=" в начале строки
    new, n = re.subn(rf"(?ms)^{re.escape(key)}=.*?(?=^[\w/]+=|\Z)", lambda m: f"{key}={value}\n", text)
    if n != 1:
        raise RuntimeError(f"{path}: не найдена настройка {key}")
    return new


def main():
    changed, missing = 0, []
    for glb in sorted(MODELS.rglob("*.glb")):
        imp = glb.with_name(glb.name + ".import")
        if not imp.exists():
            missing.append(glb.relative_to(REPO))
            continue
        text = imp.read_text(encoding="utf-8")
        new = set_param(text, "_subresources", subresources(glb_animations(glb)), imp)
        for key, value in PARAMS.items():
            new = set_param(new, key, value, imp)
        if new != text:
            imp.write_text(new, encoding="utf-8", newline="\n")
            changed += 1
    print(f"обновлено файлов .import: {changed}")
    if missing:
        print("Godot ещё не импортировал (сначала godot --import):", *missing, sep="\n  ")
        sys.exit(1)


if __name__ == "__main__":
    main()
