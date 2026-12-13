"""Lanetli zarlar, PS2 bütçesi. d6 çatlak kemik, gözleri kurumuş kanla dolu
oyuklar; d8/d10/d12 paslı kara demir, kan kırmızısı ışıyan rakamlar.

Yüz dönmeleri glTF (Y yukarı) kuaterniyonu olarak assets/dice.json'a yazılır.
Oyun, kuralların seçtiği yüze bu dönmeyle oturtur; fizik zarın önyargısı
sonucu değiştirmez.
"""

import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

SEAT = 0.09
PIPS = {
    1: [(0, 0)],
    2: [(-1, -1), (1, 1)],
    3: [(-1, -1), (0, 0), (1, 1)],
    4: [(-1, -1), (-1, 1), (1, -1), (1, 1)],
    5: [(-1, -1), (-1, 1), (1, -1), (1, 1), (0, 0)],
    6: [(-1, -1), (-1, 0), (-1, 1), (1, -1), (1, 0), (1, 1)],
}


def new_mesh(name, material):
    me = bpy.data.meshes.new(name)
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    return ob


def scale_to_seat(ob, seat):
    me = ob.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bm.faces.ensure_lookup_table()
    distances = []
    for face in bm.faces:
        center = face.calc_center_median()
        distances.append(abs(center.dot(face.normal.normalized())))
    current = sum(distances) / len(distances)
    factor = seat / current
    bmesh.ops.scale(bm, vec=(factor, factor, factor), verts=bm.verts)
    bm.to_mesh(me)
    bm.free()
    me.update()
    return factor


def read_faces(ob):
    me = ob.data
    faces = []
    for poly in me.polygons:
        normal = poly.normal.normalized()
        center = Vector((0, 0, 0))
        for vi in poly.vertices:
            center += me.vertices[vi].co
        center /= len(poly.vertices)
        faces.append({"normal": normal, "center": center, "seat": abs(center.dot(normal))})
    return faces


def pair_values(faces):
    """Karşıt yüzler n+1 eder."""
    n = len(faces)
    unused = set(range(n))
    pairs = []
    while unused:
        i = unused.pop()
        best = None
        best_dot = 2
        for j in unused:
            d = faces[i]["normal"].dot(faces[j]["normal"])
            if d < best_dot:
                best_dot = d
                best = j
        if best is None or best_dot > -0.5:
            raise RuntimeError(f"karşıt yüz yok: {best_dot}")
        unused.remove(best)
        pairs.append((i, best))
    values = [0] * n
    for k, (a, b) in enumerate(pairs, start=1):
        values[a] = k
        values[b] = n + 1 - k
    return values


def orient(normal, tangent):
    # Metin, yerel +Z'sini yüz normaline yatırır. Oyun kuaterniyonu bunun tersidir:
    # zar döndüğünde o normal dünyada yukarı bakar.
    q = lib.face_up_quaternion(normal, tangent).inverted()
    lifted = q @ Vector(normal)
    if (lifted - Vector((0, 0, 1))).length > 1e-4:
        raise RuntimeError(f"yüz yukarı kalkmadı: {lifted}")
    gltf_q = lib.quat_to_gltf(q)
    n_g = Vector(lib.to_gltf(*normal))
    m = lib.basis_change()
    turned = m @ q.to_matrix() @ m.inverted()
    if (turned @ n_g - Vector((0, 1, 0))).length > 1e-3:
        raise RuntimeError("glTF dönüşü +Y etmiyor")
    return gltf_q


def add_pips(root, body, bone_dark):
    faces = read_faces(body)
    values = pair_values(faces)
    by_value = {}
    for face, value in zip(faces, values):
        tangent_x, tangent_y = lib.frame_on_face(face["normal"])
        by_value[value] = orient(face["normal"], tangent_y)
        spread = SEAT * 0.42
        radius = 0.014
        for u, v in PIPS[value]:
            pos = (
                face["center"]
                + tangent_x * (u * spread)
                + tangent_y * (v * spread)
                + face["normal"] * 0.0012
            )
            # Oyuk göz: yüze gömülü altıgen pul, içi kurumuş kan.
            bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=radius * 1.25, depth=0.004, location=pos)
            pip = bpy.context.active_object
            pip.rotation_mode = "QUATERNION"
            pip.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(face["normal"])
            pip.name = f"pip-{value}-{u}-{v}"
            pip.data.materials.append(bone_dark)
            lib.link(pip, root)
    return [by_value[i] for i in range(1, 7)]


def add_numerals(root, body, gold):
    font = bpy.data.fonts.load(lib.FONT)
    faces = read_faces(body)
    values = pair_values(faces)
    by_value = {}
    for face, value in zip(faces, values):
        _x, tangent_y = lib.frame_on_face(face["normal"])
        by_value[value] = orient(face["normal"], tangent_y)
        bpy.ops.object.text_add(location=face["center"] + face["normal"] * 0.002)
        text = bpy.context.active_object
        text.name = f"n{value}"
        text.data.body = str(value)
        text.data.align_x = "CENTER"
        text.data.align_y = "CENTER"
        text.data.size = SEAT * 0.62
        text.data.extrude = 0.0016
        text.data.font = font
        text.data.resolution_u = 2  # az poligon rakam
        q = lib.face_up_quaternion(face["normal"], tangent_y)
        # Metin yerel +Z'si yüzeye dik, yerel +Y'si rakamın tepesi.
        text.rotation_mode = "QUATERNION"
        text.rotation_quaternion = q
        bpy.ops.object.convert(target="MESH")
        text = bpy.context.active_object
        text.data.materials.append(gold)
        lib.link(text, root)
    return [by_value[i] for i in range(1, len(faces) + 1)]


def cube(material):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, 0, 0))
    ob = bpy.context.active_object
    ob.name = "d6-body"
    ob.data.materials.append(material)
    return ob


def poly(name, verts, face_indices, material):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], face_indices)
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    lib.smooth(ob)
    return ob


def octahedron():
    verts = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
    faces = []
    signs = [(-1, -1, -1), (-1, -1, 1), (-1, 1, -1), (-1, 1, 1), (1, -1, -1), (1, -1, 1), (1, 1, -1), (1, 1, 1)]
    index = {(1, 0, 0): 0, (-1, 0, 0): 1, (0, 1, 0): 2, (0, -1, 0): 3, (0, 0, 1): 4, (0, 0, -1): 5}
    for sx, sy, sz in signs:
        tri = [index[(sx, 0, 0)], index[(0, sy, 0)], index[(0, 0, sz)]]
        faces.append(tri)
    return verts, faces


def d10_mesh():
    s = 0.15
    h = 1.4208203932499353
    r = 1.0
    verts = [(0, 0, h), (0, 0, -h)]
    up, lo = [], []
    for k in range(5):
        a = 2 * math.pi * k / 5
        up.append((r * math.cos(a), r * math.sin(a), s))
        b = a + math.pi / 5
        lo.append((r * math.cos(b), r * math.sin(b), -s))
    verts.extend(up)
    verts.extend(lo)
    faces = []
    for k in range(5):
        u0 = 2 + k
        u1 = 2 + (k + 1) % 5
        l0 = 7 + k
        l1 = 7 + (k + 1) % 5
        faces.append([0, u0, l0, u1])
        faces.append([1, l1, u1, l0])
    return verts, faces


def dodecahedron():
    phi = (1 + math.sqrt(5)) / 2
    inv = 1 / phi
    verts = []
    for x in (-1.0, 1.0):
        for y in (-1.0, 1.0):
            for z in (-1.0, 1.0):
                verts.append(Vector((x, y, z)))
    for i in range(3):
        for a in (-inv, inv):
            for b in (-phi, phi):
                p = [0.0, 0.0, 0.0]
                p[(i + 1) % 3] = a
                p[(i + 2) % 3] = b
                verts.append(Vector(p))
    normals = []
    for i in range(3):
        for a in (-phi, phi):
            for b in (-1.0, 1.0):
                p = [0.0, 0.0, 0.0]
                p[(i + 1) % 3] = a
                p[(i + 2) % 3] = b
                normals.append(Vector(p).normalized())
    faces = []
    for normal in normals:
        ranked = sorted(range(len(verts)), key=lambda i: verts[i].dot(normal), reverse=True)
        chosen = ranked[:5]
        center = sum((verts[i] for i in chosen), Vector()) / 5
        axis_x, axis_y = lib.frame_on_face(normal)

        def angle(i, center=center, axis_x=axis_x, axis_y=axis_y):
            d = verts[i] - center
            return math.atan2(d.dot(axis_y), d.dot(axis_x))

        chosen.sort(key=angle)
        faces.append(chosen)
    return [tuple(v) for v in verts], faces


def outward(ob):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    ob.data.update()


def build_die(key, ob, numeral, mark=None):
    root = lib.empty(key)
    ob.parent = root
    scale_to_seat(ob, SEAT)
    outward(ob)
    if numeral == "pips":
        dark = mark or ps2.flat("pip", (0.06, 0.0, 0.0), rough=0.6)
        faces = add_pips(root, ob, dark)
    else:
        blood = mark or ps2.flat("numeral", (0.45, 0.02, 0.01), emit=(1.0, 0.06, 0.02), strength=2.5)
        faces = add_numerals(root, ob, blood)
    seat = read_faces(ob)[0]["seat"]
    ps2.box_uv(ob, 9.0)
    path = os.path.join(lib.MODELS, f"{key}.glb")
    lib.export_glb(path, root)
    return {"file": f"models/{key}.glb", "seat": round(seat, 5), "faces": faces}


def dice_sides(key):
    """Anahtar yüz sayısı: "d6" ve "d6-kral" ikisi de 6."""
    return int(key[1:].split("-")[0])


def main():
    lib.reset()
    book = {}

    # Kemik Zar: çatlak kemik, kurumuş kan gözcükler. Varsayılan.
    bone = ps2.tmat("bone", ps2.tex_bone(21, 32, 0.25), rough=0.8)
    book["d6"] = build_die("d6", cube(bone), "pips")

    # Kan Zar: taze kemik, gözler hâlâ ışır.
    lib.reset()
    bone = ps2.tmat("bone-wet", ps2.tex_bone(23, 32, 0.4), rough=0.75)
    wet = ps2.flat("pips-wet", (0.45, 0.02, 0.01), emit=(1.0, 0.06, 0.02), strength=3.0)
    book["d6-kan"] = build_die("d6-kan", cube(bone), "pips", mark=wet)

    # Obsidyen Zar: siyah cam gövde, altın rakamlar.
    lib.reset()
    obsidian = ps2.tmat("obsidian", ps2.tex_metal(24, (0.05, 0.045, 0.06), 32, 0.15), rough=0.3, metal=0.5)
    gold = ps2.flat("numeral-gold", (0.55, 0.42, 0.12), emit=(1.0, 0.75, 0.28), strength=2.5)
    book["d6-obsidyen"] = build_die("d6-obsidyen", cube(obsidian), "numeral", mark=gold)

    # Yeşim Zar: soğuk yeşil taş, köşeleri el yapımı yamuk.
    lib.reset()
    jade = ps2.tmat("jade", ps2.tex_stone(25, tint=(0.09, 0.28, 0.19), size=32), rough=0.45)
    body = cube(jade)
    ps2.jitter(body, 0.02, seed=7)
    dark_jade = ps2.flat("pips-jade", (0.02, 0.10, 0.07), rough=0.5)
    book["d6-jade"] = build_die("d6-jade", body, "pips", mark=dark_jade)

    # Kral Zarı: altın gövde, kan rakamları. İblislerin altın korkusu.
    lib.reset()
    royal = ps2.tmat("gold", ps2.tex_metal(26, (0.55, 0.42, 0.16), 32, 0.08), rough=0.35, metal=0.8)
    blood = ps2.flat("numeral-blood", (0.45, 0.02, 0.01), emit=(1.0, 0.06, 0.02), strength=2.5)
    book["d6-kral"] = build_die("d6-kral", cube(royal), "numeral", mark=blood)

    # İblis zarları: paslı kara demir, kan kırmızısı rakamlar.
    lib.reset()
    obsidian = ps2.tmat("iron", ps2.tex_metal(22, (0.07, 0.065, 0.07), 32, 0.45), rough=0.6, metal=0.4)
    verts, faces = octahedron()
    book["d8"] = build_die("d8", poly("d8-body", verts, faces, obsidian), "numeral")

    for key, maker in (("d10", d10_mesh), ("d12", dodecahedron)):
        lib.reset()
        obsidian = ps2.tmat("iron", ps2.tex_metal(22, (0.07, 0.065, 0.07), 32, 0.45), rough=0.6, metal=0.4)
        verts, faces = maker()
        ob = poly(f"{key}-body", verts, faces, obsidian)
        book[key] = build_die(key, ob, "numeral")

    path = os.path.join(lib.ASSETS, "dice.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump({"dice": book}, f, indent=2)
        f.write("\n")
    for key, die in book.items():
        print(key, "faces", len(die["faces"]), "seat", die["seat"])
        if len(die["faces"]) != dice_sides(key):
            raise SystemExit(f"{key} yüz sayısı yanlış")


if __name__ == "__main__":
    main()
