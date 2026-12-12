"""Kemik şapeli: yeraltında sekizgen mahzen. Ortada kanlı taş masa, arkada
ritüel çemberinde iblis, duvar raflarında kafatasları, ayakta tabutlar,
tavandan sarkan zincirler. PS2 bütçesi: az poligon, 32–128 piksel dokular.

Birimler metre. Masa üstü Z = 0.82. Blender -Y kameraya bakar.
"""

import json
import math
import os
import random
import sys

import bmesh
import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

TABLE_Z = 0.82
DEMON = (0.0, 1.9)
ROOM_R = 5.2
ROOM_H = 4.6


def skull(name, loc, size, yaw, bone, dark, parent=None):
    """Altı parçalı kafatası: kafa, yüz, çene, iki oyuk göz, burun."""
    x, y, z = loc
    s = size
    c, sn = math.cos(yaw), math.sin(yaw)

    def at(dx, dy, dz):
        return (x + dx * c - dy * sn, y + dx * sn + dy * c, z + dz)

    return [
        ps2.ball(f"{name}c", at(0, 0, 0.05 * s), (0.10 * s, 0.12 * s, 0.10 * s), bone, parent, seg=6, rings=4,
                 rot=(0, 0, yaw)),
        ps2.box(f"{name}f", at(0, -0.08 * s, -0.02 * s), (0.13 * s, 0.07 * s, 0.09 * s), bone, parent, rot=(0, 0, yaw)),
        ps2.box(f"{name}j", at(0, -0.06 * s, -0.09 * s), (0.10 * s, 0.07 * s, 0.04 * s), bone, parent, rot=(0, 0, yaw)),
        ps2.ball(f"{name}l", at(-0.035 * s, -0.115 * s, 0.0), (0.028 * s,) * 3, dark, parent, seg=5, rings=3),
        ps2.ball(f"{name}r", at(0.035 * s, -0.115 * s, 0.0), (0.028 * s,) * 3, dark, parent, seg=5, rings=3),
        ps2.box(f"{name}n", at(0, -0.118 * s, -0.035 * s), (0.02 * s, 0.01 * s, 0.025 * s), dark, parent,
                rot=(0, 0, yaw)),
    ]


def coffin_mesh(name, material):
    """Altıgen tabut gövdesi, tabanı orijinde."""
    d = 0.42
    prof = [(-0.20, 0), (0.20, 0), (0.31, 0.66), (0.24, 2.0), (-0.24, 2.0), (-0.31, 0.66)]
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    front = [bm.verts.new((px, -d / 2, pz)) for px, pz in prof]
    back = [bm.verts.new((px, d / 2, pz)) for px, pz in prof]
    bm.faces.new(front[::-1])
    bm.faces.new(back)
    for i in range(6):
        j = (i + 1) % 6
        bm.faces.new([front[i], front[j], back[j], back[i]])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    return ob


def coffin(name, loc, yaw, tilt, wood, dark, iron, open_=False):
    parts = []
    body = coffin_mesh(name, wood)
    body.location = loc
    body.rotation_euler = (tilt, 0, yaw)
    parts.append(body)
    if open_:
        # gövdenin önünde karanlık iç; kapak yana açılmış
        inner = coffin_mesh(name + "-in", dark)
        inner.scale = (0.82, 0.3, 0.95)
        inner.location = loc
        inner.rotation_euler = (tilt, 0, yaw)
        bpy.context.view_layer.update()
        inner.location = body.matrix_world @ ps2.Vector((0, -0.16, 0.05))
        lid = coffin_mesh(name + "-lid", wood)
        lid.scale = (1.0, 0.15, 1.0)
        lid.location = body.matrix_world @ ps2.Vector((0.5, -0.32, 0.0))
        lid.rotation_euler = (tilt, 0, yaw - 1.0)
        parts += [inner, lid]
    bpy.context.view_layer.update()
    for zz in (0.35, 1.55):
        band = ps2.box(f"{name}-b{zz}", (0, 0, 0), (0.64, 0.45, 0.04), iron)
        band.location = body.matrix_world @ ps2.Vector((0, 0, zz))
        band.rotation_euler = (tilt, 0, yaw)
        parts.append(band)
    return parts


def chain(name, top, length, link_mat, seed):
    rng = random.Random(seed)
    out = []
    x, y, z = top
    for k in range(int(length / 0.09)):
        bpy.ops.mesh.primitive_torus_add(major_radius=0.045, minor_radius=0.011, major_segments=6, minor_segments=3,
                                         location=(x, y, z - k * 0.09),
                                         rotation=(math.pi / 2, 0, (k % 2) * math.pi / 2 + rng.uniform(-0.1, 0.1)))
        ob = bpy.context.active_object
        ob.name = f"{name}{k}"
        ob.data.materials.append(link_mat)
        out.append(ob)
    return out


def candle(name, loc, h, r, wax, flame, lean=0.0):
    x, y, z = loc
    body = ps2.tube(name, (x, y, z), (x + lean, y, z + h), r, r * 0.92, wax, seg=6)
    drip = ps2.ball(name + "d", (x, y, z + 0.01), (r * 1.6, r * 1.6, r * 0.6), wax, seg=6, rings=3)
    fl = ps2.spike(name + "f", (x + lean, y, z + h + 0.005), (x + lean, y, z + h + r * 2.6), r * 0.55, flame, seg=4)
    return [body, drip], [fl]


def main():
    lib.reset()
    rng = random.Random(1987)
    root = lib.empty("Altar")

    # ---- malzemeler
    floor_m = ps2.tmat("floor", ps2.tex_flagstone(3, 128))
    brick_m = ps2.tmat("brick", ps2.tex_bricks(2, (0.26, 0.22, 0.20), 64))
    stone_m = ps2.tmat("stone", ps2.tex_stone(1, (0.30, 0.28, 0.27), 64))
    slab_m = ps2.tmat("slab", ps2.tex_stone(5, (0.24, 0.21, 0.20), 64))
    bone_m = ps2.tmat("bone", ps2.tex_bone(4, 64, 0.8))
    wood_m = ps2.tmat("wood", ps2.tex_wood(8, 64))
    iron_m = ps2.tmat("iron", ps2.tex_metal(7, (0.12, 0.11, 0.11), 32, 0.5), rough=0.7, metal=0.3)
    cloth_m = ps2.tmat("cloth", ps2.tex_cloth(10, (0.30, 0.04, 0.04), (0.08, 0.0, 0.0), 64, 0.45))
    wax_m = ps2.tmat("wax", ps2.image("waxtex", 16, lambda u, v: (0.62 + 0.1 * ps2.fbm(u, v, 3, 2, 2), 0.55, 0.42)))
    dark_m = ps2.flat("void", (0.008, 0.006, 0.006))
    flame_m = ps2.flat("flame", (1.0, 0.55, 0.15), emit=(1.0, 0.55, 0.15), strength=12.0)
    rune_m = ps2.flat("rune", (0.5, 0.02, 0.01), emit=(1.0, 0.05, 0.02), strength=5.0)
    blood_m = ps2.flat("blood", (0.16, 0.01, 0.01), rough=0.25)

    # ---- zemin, tavan, sekizgen duvar
    bpy.ops.mesh.primitive_plane_add(size=ROOM_R * 2.4, location=(0, 0, 0))
    floor = ps2._add(bpy.context.active_object, "Floor", floor_m, root)
    ps2.box_uv(floor, 1 / 3)
    bpy.ops.mesh.primitive_plane_add(size=ROOM_R * 2.4, location=(0, 0, ROOM_H), rotation=(math.pi, 0, 0))
    ceil = ps2._add(bpy.context.active_object, "Ceiling", brick_m, root)
    ps2.box_uv(ceil, 0.5)

    walls = []
    for k in range(8):
        a = math.tau * k / 8 + math.pi / 8
        cx, cy = math.cos(a) * ROOM_R, math.sin(a) * ROOM_R
        side = 2 * ROOM_R * math.tan(math.pi / 8) + 0.1
        walls.append(ps2.box(f"wall{k}", (cx, cy, ROOM_H / 2), (side, 0.4, ROOM_H), brick_m, rot=(0, 0, a + math.pi / 2)))
        ca = math.tau * k / 8
        px, py = math.cos(ca) * (ROOM_R - 0.25), math.sin(ca) * (ROOM_R - 0.25)
        walls.append(ps2.tube(f"col{k}", (px, py, 0), (px, py, ROOM_H), 0.28, 0.24, stone_m, seg=8))
        walls.append(ps2.box(f"cap{k}", (px, py, ROOM_H - 0.4), (0.75, 0.75, 0.25), stone_m, rot=(0, 0, ca)))
        walls.append(ps2.box(f"base{k}", (px, py, 0.15), (0.7, 0.7, 0.3), stone_m, rot=(0, 0, ca)))
    wall = ps2.join("Walls", walls, root)
    ps2.box_uv(wall, 0.5)

    # ---- kemik rafları: arka duvarlarda üç sıra raf, üstünde kafatasları
    shelves, skulls = [], []
    for k in range(8):
        a = math.tau * k / 8 + math.pi / 8
        if math.sin(a) < -0.3:  # kameranın arkası
            continue
        n_x, n_y = math.cos(a), math.sin(a)
        t_x, t_y = -n_y, n_x
        r_in = ROOM_R - 0.38
        for row, z in enumerate((0.9, 1.65, 2.4)):
            cx, cy = n_x * r_in, n_y * r_in
            shelves.append(ps2.box(f"sh{k}{row}", (cx, cy, z - 0.04), (3.0, 0.42, 0.07), slab_m, rot=(0, 0, a + math.pi / 2)))
            for s in range(11):
                off = -1.35 + s * 0.27 + rng.uniform(-0.03, 0.03)
                sx, sy = cx + t_x * off - n_x * 0.02, cy + t_y * off - n_y * 0.02
                # yüz odanın ortasına baksın (yerel -Y merkez yönü)
                yaw = a - math.pi / 2 + rng.uniform(-0.35, 0.35)
                skulls += skull(f"sk{k}{row}{s}", (sx, sy, z + 0.1), 1.0 + rng.uniform(-0.1, 0.1), yaw, bone_m, dark_m)
    sh = ps2.join("Shelves", shelves, root)
    ps2.box_uv(sh, 1.0)
    ps2.join("Ossuary", skulls, root)

    # ---- taş masa: kalın tabla, iki ayak; üstünde kanlı örtü
    t = ps2.join("Table", [
        ps2.box("top", (0, -0.12, TABLE_Z - 0.08), (1.9, 1.25, 0.16), slab_m),
        ps2.box("legL", (-0.62, -0.12, 0.37), (0.36, 0.95, 0.74), stone_m),
        ps2.box("legR", (0.62, -0.12, 0.37), (0.36, 0.95, 0.74), stone_m),
        ps2.box("plinth", (0, -0.12, 0.04), (2.1, 1.4, 0.08), stone_m),
    ], root)
    ps2.box_uv(t, 1.2)
    ps2.join("Runner", [
        ps2.box("runner", (0, -0.12, TABLE_Z + 0.002), (0.62, 1.32, 0.004), cloth_m),
        ps2.box("drape", (0, -0.79, TABLE_Z - 0.2), (0.62, 0.006, 0.42), cloth_m),
    ], root)

    # ---- kan gölcükleri
    pools = []
    for i, (x, y, r) in enumerate([(0.25, -0.95, 0.32), (-0.4, -0.85, 0.18), (0.0, 1.2, 0.45), (1.3, 0.4, 0.22)]):
        pools.append(ps2.ball(f"pool{i}", (x, y, 0.004), (r, r * rng.uniform(0.6, 1.0), 0.004), blood_m, seg=10, rings=3))
    ps2.join("Blood", pools, root)

    # ---- ritüel çemberi: iki halka, yedi köşeli yıldız, rün çentikleri
    runes = []
    for r in (1.25, 1.05):
        bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=0.018, major_segments=28, minor_segments=3,
                                         location=(DEMON[0], DEMON[1], 0.012))
        runes.append(bpy.context.active_object)
    pts = [(DEMON[0] + math.cos(math.tau * i / 7 + math.pi / 2) * 1.05,
            DEMON[1] + math.sin(math.tau * i / 7 + math.pi / 2) * 1.05) for i in range(7)]
    for i in range(7):
        a, b = pts[i], pts[(i + 3) % 7]
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 0.012)
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        runes.append(ps2.box(f"st{i}", mid, (L, 0.025, 0.006), None, rot=(0, 0, math.atan2(b[1] - a[1], b[0] - a[0]))))
    for i in range(14):
        a = math.tau * i / 14
        runes.append(ps2.box(f"rn{i}", (DEMON[0] + math.cos(a) * 1.15, DEMON[1] + math.sin(a) * 1.15, 0.012),
                             (0.05, 0.12, 0.006), None, rot=(0, 0, a + 0.4 * (i % 3))))
    circle = ps2.join("Circle", runes, root)
    circle.data.materials.clear()
    circle.data.materials.append(rune_m)

    # ---- mumlar ve şamdanlar
    wax, flames, iron = [], [], []
    spots = [(-0.78, 0.30, TABLE_Z, 0.16), (-0.66, 0.36, TABLE_Z, 0.10), (-0.84, 0.18, TABLE_Z, 0.07),
             (0.80, 0.32, TABLE_Z, 0.13), (0.70, 0.40, TABLE_Z, 0.20), (0.86, 0.22, TABLE_Z, 0.08)]
    for i in range(7):
        a = math.tau * i / 7 + math.pi / 2
        spots.append((DEMON[0] + math.cos(a) * 1.42, DEMON[1] + math.sin(a) * 1.42, 0.0, 0.12 + 0.08 * (i % 3)))
    for i, (x, y, z, h) in enumerate(spots):
        w, f = candle(f"c{i}", (x, y, z), h, 0.022 + 0.006 * (i % 2), wax_m, flame_m, lean=rng.uniform(-0.01, 0.01))
        wax += w
        flames += f
    for i, (x, y) in enumerate([(-1.75, 0.9), (1.75, 0.9)]):
        iron += [ps2.tube(f"pole{i}", (x, y, 0), (x, y, 1.6), 0.025, 0.02, iron_m, seg=5),
                 ps2.spike(f"feet{i}", (x, y, 0.25), (x, y, 0.0), 0.22, iron_m, seg=3),
                 ps2.tube(f"bowl{i}", (x, y, 1.6), (x, y, 1.68), 0.12, 0.2, iron_m, seg=6)]
        for j in range(3):
            w, f = candle(f"s{i}{j}", (x + (j - 1) * 0.08, y + (j % 2) * 0.05, 1.68), 0.18 + 0.05 * j, 0.025, wax_m, flame_m)
            wax += w
            flames += f
    ps2.join("Wax", wax, root)
    ps2.join("Flames", flames, root)
    ps2.join("Stands", iron, root)

    # ---- tabutlar: iblisin iki yanında, biri açık, içinde kafatası
    cof = coffin("coffinL", (-2.5, 3.9, 0.0), 0.5, -0.12, wood_m, dark_m, iron_m)
    cof += coffin("coffinR", (2.6, 3.8, 0.0), -0.45, -0.1, wood_m, dark_m, iron_m, open_=True)
    cof += skull("cofsk", (2.55, 3.65, 1.55), 1.1, -0.45, bone_m, dark_m)
    c = ps2.join("Coffins", cof, root)
    ps2.box_uv(c, 1.4)

    # ---- zincirler ve kafes
    links = []
    for i, (x, y, L) in enumerate([(-1.3, 2.6, 2.4), (1.1, 2.9, 1.9), (-0.4, 3.4, 2.9), (2.0, 1.6, 2.2), (-2.2, 1.7, 1.6)]):
        links += chain(f"ch{i}", (x, y, ROOM_H), L, iron_m, i)
        links.append(ps2.spike(f"hook{i}", (x, y, ROOM_H - L + 0.02), (x + 0.06, y, ROOM_H - L - 0.12), 0.015, iron_m, seg=3))
    cx, cy, cz = 1.9, 0.2, 2.1
    for k in range(8):
        a = math.tau * k / 8
        links.append(ps2.tube(f"bar{k}", (cx + math.cos(a) * 0.35, cy + math.sin(a) * 0.35, cz - 0.6),
                              (cx + math.cos(a) * 0.35, cy + math.sin(a) * 0.35, cz + 0.3), 0.012, None, iron_m, seg=3))
    links.append(ps2.tube("cagebot", (cx, cy, cz - 0.62), (cx, cy, cz - 0.58), 0.38, 0.38, iron_m, seg=8))
    links.append(ps2.spike("cagetop", (cx, cy, cz + 0.3), (cx, cy, cz + 0.55), 0.38, iron_m, seg=8))
    links += chain("cagech", (cx, cy, ROOM_H), ROOM_H - cz - 0.5, iron_m, 9)
    ps2.join("Chains", links, root)

    bones = skull("cgsk", (cx + 0.05, cy, cz - 0.48), 1.0, 0.3, bone_m, dark_m)
    bones.append(ps2.tube("cgb", (cx - 0.2, cy - 0.1, cz - 0.55), (cx + 0.2, cy + 0.15, cz - 0.52), 0.02, 0.02, bone_m, seg=4))
    for i in range(12):
        x, y = rng.uniform(-3.5, 3.5), rng.uniform(-0.5, 4.0)
        if math.hypot(x, y - DEMON[1]) < 1.6 or (abs(x) < 1.3 and y < 0.7):
            continue
        a = rng.uniform(0, math.tau)
        bones.append(ps2.tube(f"fb{i}", (x, y, 0.03), (x + math.cos(a) * 0.4, y + math.sin(a) * 0.4, 0.03), 0.025, 0.02,
                              bone_m, seg=4))
        if i % 3 == 0:
            bones += skull(f"fs{i}", (x + 0.2, y, 0.08), 1.0, a, bone_m, dark_m)
    ps2.join("Bones", bones, root)

    # ---- tüccarın sandığı
    ch = ps2.join("Chest", [
        ps2.box("chest", (-0.78, -0.55, 0.16), (0.56, 0.36, 0.32), wood_m, rot=(0, 0, 0.3)),
        ps2.box("lid", (-0.78, -0.55, 0.34), (0.58, 0.38, 0.06), wood_m, rot=(0.12, 0, 0.3)),
        ps2.box("band", (-0.78, -0.55, 0.2), (0.6, 0.39, 0.04), iron_m, rot=(0, 0, 0.3)),
    ], root)
    ps2.box_uv(ch, 3)

    print("altar üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, "altar.glb"), root)

    # Işıklar: iki şamdan, masa mumları, çemberin kırmızı alt ışığı. Gölge yok.
    lights = [
        {"position": lib.to_gltf(-1.75, 0.9, 2.0), "color": [1.0, 0.52, 0.2], "intensity": 140000, "range": 7.0},
        {"position": lib.to_gltf(1.75, 0.9, 2.0), "color": [1.0, 0.5, 0.18], "intensity": 120000, "range": 7.0},
        {"position": lib.to_gltf(0.0, 0.32, 1.25), "color": [1.0, 0.6, 0.28], "intensity": 50000, "range": 3.5},
        {"position": lib.to_gltf(DEMON[0], DEMON[1] - 0.35, 0.25), "color": [1.0, 0.06, 0.03], "intensity": 90000,
         "range": 3.4},
    ]
    scene = {
        "table_y": TABLE_Z,
        "braziers": lights,
        "demon": [DEMON[0], 0.0, -DEMON[1]],
        "player_die": [-0.18, 0.40],
        "enemy_die": [0.20, 0.06],
        "camera": [0.22, 1.46, 2.28],
        "target": [0.0, 0.98, -0.25],
    }
    with open(os.path.join(lib.ASSETS, "scene.json"), "w", encoding="utf-8") as f:
        json.dump(scene, f, indent=2)
        f.write("\n")
    print("scene", scene)


if __name__ == "__main__":
    main()
