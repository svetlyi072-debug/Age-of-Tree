r"""Оптимизация GLB для игры: все примитивы меша с обычными материалами склеиваются в 1–2
(матовый и блестящий), цвет материала переносится в цвета вершин (COLOR_0).

Зачем: каждый материал — отдельный вызов отрисовки (и ещё один для теней). У моделей было по 5–25
материалов «по цвету детали», а у карт тысячи экземпляров — это и съедало FPS. Светящиеся материалы
(лава, угли, "!rrggbb") остаются отдельными: свечение вершинами в glTF не передать.

Работает без Blender (чистый Python): `python -P blender\lib\glb_merge.py <файл.glb | папка> ...`;
из Blender вызывается в aot.Unit.save_and_export. Повторный запуск ничего не меняет.
"""
import json
import struct
import sys
from array import array
from pathlib import Path

COMP = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
NCOMP = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
SHINY_BELOW = 0.6  # roughness < 0.6 — «блестящий» материал (металл, лак)


def _read(glb):
    magic, version, _ = struct.unpack_from("<4sII", glb, 0)
    assert magic == b"glTF", "не GLB"
    jlen, _ = struct.unpack_from("<I4s", glb, 12)
    g = json.loads(glb[20:20 + jlen])
    off = 20 + jlen
    blen, btype = struct.unpack_from("<I4s", glb, off)
    assert btype == b"BIN\x00"
    return version, g, bytes(glb[off + 8:off + 8 + blen])


def _accessor(g, binary, k):
    a = g["accessors"][k]
    v = g["bufferViews"][a["bufferView"]]
    code, size = COMP[a["componentType"]]
    n = NCOMP[a["type"]]
    stride = v.get("byteStride", 0)
    start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    if stride and stride != size * n:
        raise ValueError("чередующиеся буферы не поддерживаются")
    arr = array(code)
    arr.frombytes(binary[start:start + a["count"] * n * size])
    return arr, a


def to_srgb(c):
    """Godot читает COLOR_0 как sRGB (без перевода из линейного), поэтому пишем sRGB."""
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def _is_glow(m):
    return any(c > 0 for c in m.get("emissiveFactor", [0, 0, 0]))


def merge(path):
    path = Path(path)
    version, g, binary = _read(path.read_bytes())
    if g.get("extras", {}).get("aot_merged"):
        return False
    if any("COLOR_0" in pr["attributes"] for m in g["meshes"] for pr in m["primitives"]):
        raise ValueError("уже есть цвета вершин (карта?) — не трогаю")
    mats = g.get("materials", [])
    new_mats, remap_glow = [], {}
    for k, m in enumerate(mats):
        if _is_glow(m):
            remap_glow[k] = len(new_mats)
            new_mats.append(m)
    vc = {}
    for kind, rough in (("matte", 0.8), ("shiny", 0.4)):
        vc[kind] = len(new_mats)
        new_mats.append({"name": f"vc_{kind}", "doubleSided": True,
                         "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1], "metallicFactor": 0, "roughnessFactor": rough}})

    out = bytearray()
    views, accs = [], []

    def put(arr, comp, typ, target=None, minmax=False):
        while len(out) % 4:
            out.append(0)
        raw = arr.tobytes()
        view = {"buffer": 0, "byteOffset": len(out), "byteLength": len(raw)}
        if target:
            view["target"] = target
        out.extend(raw)
        views.append(view)
        n = NCOMP[typ]
        acc = {"bufferView": len(views) - 1, "componentType": comp, "count": len(arr) // n, "type": typ}
        if minmax:
            acc["min"] = [min(arr[i::n]) for i in range(n)]
            acc["max"] = [max(arr[i::n]) for i in range(n)]
        accs.append(acc)
        return len(accs) - 1

    def copy_acc(k):
        arr, a = _accessor(g, binary, k)
        idx = put(arr, a["componentType"], a["type"], minmax="min" in a)
        for key in ("normalized",):
            if key in a:
                accs[idx][key] = a[key]
        return idx

    used_mats = set()
    for mesh in g["meshes"]:
        groups = {}
        for pr in mesh["primitives"]:
            m = mats[pr["material"]] if "material" in pr else {}
            if "material" in pr and pr["material"] in remap_glow:
                key = ("glow", pr["material"])
            else:
                rough = m.get("pbrMetallicRoughness", {}).get("roughnessFactor", 1.0)
                key = ("vc", "shiny" if rough < SHINY_BELOW else "matte")
            groups.setdefault((key, tuple(sorted(pr["attributes"]))), []).append(pr)
        prims = []
        for (key, attrs), group in groups.items():
            data = {a: array("f" if a in ("POSITION", "NORMAL", "WEIGHTS_0") else "B") for a in attrs}
            comp = {}
            colors = array("f")
            indices = []
            base = 0
            for pr in group:
                count = None
                for a in attrs:
                    arr, acc = _accessor(g, binary, pr["attributes"][a])
                    if data[a].typecode != arr.typecode:
                        data[a] = array(arr.typecode, data[a])
                    data[a].extend(arr)
                    comp[a] = (acc["componentType"], acc["type"], acc.get("normalized"))
                    count = acc["count"]
                idx, _ = _accessor(g, binary, pr["indices"])
                indices.extend(i + base for i in idx)
                if key[0] == "vc":
                    m = mats[pr["material"]] if "material" in pr else {}
                    c = m.get("pbrMetallicRoughness", {}).get("baseColorFactor", [1, 1, 1, 1])
                    colors.extend([to_srgb(c[0]), to_srgb(c[1]), to_srgb(c[2]), c[3]] * count)
                base += count
            prim = {"attributes": {}}
            for a in attrs:
                ct, typ, norm = comp[a]
                k = put(data[a], ct, typ, target=34962, minmax=(a == "POSITION"))
                if norm:
                    accs[k]["normalized"] = True
                prim["attributes"][a] = k
            if key[0] == "vc":
                prim["attributes"]["COLOR_0"] = put(colors, 5126, "VEC4", target=34962)
                prim["material"] = vc[key[1]]
            else:
                prim["material"] = remap_glow[key[1]]
            used_mats.add(prim["material"])
            ia = array("I" if base > 65535 else "H", indices)
            prim["indices"] = put(ia, 5125 if base > 65535 else 5123, "SCALAR", target=34963)
            prims.append(prim)
        mesh["primitives"] = prims
    # прочие данные (кости, анимации) переносим как есть
    for skin in g.get("skins", []):
        if "inverseBindMatrices" in skin:
            skin["inverseBindMatrices"] = copy_acc(skin["inverseBindMatrices"])
    cache = {}
    for anim in g.get("animations", []):
        for s in anim["samplers"]:
            for key in ("input", "output"):
                old = s[key]
                if old not in cache:
                    cache[old] = copy_acc(old)
                s[key] = cache[old]
    # неиспользуемые материалы убираем
    order = sorted(used_mats)
    mremap = {old: new for new, old in enumerate(order)}
    g["materials"] = [new_mats[k] for k in order]
    for mesh in g["meshes"]:
        for pr in mesh["primitives"]:
            pr["material"] = mremap[pr["material"]]
    g["accessors"], g["bufferViews"] = accs, views
    while len(out) % 4:
        out.append(0)
    g["buffers"] = [{"byteLength": len(out)}]
    g.setdefault("extras", {})["aot_merged"] = True
    js = json.dumps(g, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    js += b" " * (-len(js) % 4)
    total = 12 + 8 + len(js) + 8 + len(out)
    path.write_bytes(struct.pack("<4sII", b"glTF", version, total) + struct.pack("<I4s", len(js), b"JSON") + js
                     + struct.pack("<I4s", len(out), b"BIN\x00") + bytes(out))
    return True


def srgb_vertex_colors(path):
    """Переводит готовые COLOR_0 (линейные, как их пишет Blender) в sRGB прямо в файле — для рельефа карт."""
    path = Path(path)
    raw = bytearray(path.read_bytes())
    version, g, binary = _read(raw)
    if g.get("extras", {}).get("aot_srgb"):
        return False
    jlen, _ = struct.unpack_from("<I4s", raw, 12)
    bin_start = 20 + jlen + 8
    done = set()
    for mesh in g["meshes"]:
        for pr in mesh["primitives"]:
            k = pr["attributes"].get("COLOR_0")
            if k is None or k in done:
                continue
            done.add(k)
            a = g["accessors"][k]
            if a["componentType"] != 5126:
                raise ValueError("цвета вершин не float — не поддерживается")
            arr, _ = _accessor(g, binary, k)
            n = NCOMP[a["type"]]
            for i in range(len(arr)):
                if i % n < 3:
                    arr[i] = to_srgb(max(0.0, arr[i]))
            v = g["bufferViews"][a["bufferView"]]
            start = bin_start + v.get("byteOffset", 0) + a.get("byteOffset", 0)
            raw[start:start + len(arr) * 4] = arr.tobytes()
    # пометка в JSON: длину JSON-блока не меняем — пишем на место пробелов-выравнивания, если влезает, иначе пересобираем
    g.setdefault("extras", {})["aot_srgb"] = True
    js = json.dumps(g, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    js += b" " * (-len(js) % 4)
    body = bytes(raw[bin_start - 8:])
    path.write_bytes(struct.pack("<4sII", b"glTF", version, 12 + 8 + len(js) + len(body)) + struct.pack("<I4s", len(js), b"JSON")
                     + js + body)
    return True


def main(args):
    if args and args[0] == "--srgb":
        for a in args[1:]:
            print(a, "перевод цветов в sRGB:", srgb_vertex_colors(a))
        return
    files = []
    for a in args:
        p = Path(a)
        files += sorted(p.rglob("*.glb")) if p.is_dir() else [p]
    done = 0
    for f in files:
        try:
            done += merge(f)
        except Exception as e:  # noqa: BLE001 — пропускаем чужие GLB (карты и т. п.), но сообщаем
            print(f"пропуск {f}: {e}")
    print(f"склеено: {done} из {len(files)}")


if __name__ == "__main__":
    main(sys.argv[1:])
