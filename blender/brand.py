"""Logo ve banner için ham sahneler: renders/banner_raw.png, renders/logo_raw.png.
PS2 görünümü ve yazı `tools/brand.py` ile eklenir.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import sys

import bpy
from mathutils import Euler

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402


def load(name, loc, rot_z=0.0, scale=1.0):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{name}.glb"))
    for o in set(bpy.data.objects) - before:
        if o.parent is None:
            o.location = loc
            o.rotation_mode = "XYZ"
            o.rotation_euler = Euler((o.rotation_euler.x, o.rotation_euler.y, rot_z))
            o.scale = (scale,) * 3


def light(kind, loc, energy, color, size=0.5):
    bpy.ops.object.light_add(type=kind, location=loc)
    L = bpy.context.active_object
    L.data.energy = energy
    L.data.color = color
    if kind in ("POINT", "SPOT"):
        L.data.shadow_soft_size = size
    return L


def scene(w, h):
    lib.reset()
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = w, h
    sc.render.film_transparent = False
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.004, 0.002, 0.003, 1)
    sc.view_settings.view_transform = "Standard"
    return sc


def camera(loc, rot_deg, lens):
    bpy.ops.object.camera_add(location=loc, rotation=tuple(math.radians(a) for a in rot_deg))
    cam = bpy.context.active_object
    cam.data.lens = lens
    bpy.context.scene.camera = cam


def render(sc, name):
    os.makedirs(os.path.join(lib.ROOT, "renders"), exist_ok=True)
    sc.render.filepath = os.path.join(lib.ROOT, "renders", name)
    bpy.ops.render.render(write_still=True)


def banner():
    sc = scene(1280, 640)
    # iblisler yarım daire: ortada Başiblis, iki yanda en korkunçlar
    row = [("karakoncolos", -3.3, 0.9), ("nun", -2.0, 0.5), ("albasti", -1.0, 1.4),
           ("archdemon", 0.3, 2.2), ("spider", 1.7, 1.2), ("ghoul", 2.7, 0.4), ("witch", 3.6, 1.0)]
    for name, x, depth in row:
        load(name, (x, depth, 0.0), rot_z=-x * 0.08)
    load("d6", (-0.55, -2.2, 0.55), rot_z=0.5, scale=4.0)
    load("d12", (0.75, -2.0, 0.55), rot_z=-0.3, scale=4.0)
    light("POINT", (0, -3.4, 0.2), 260, (1.0, 0.18, 0.08), 1.0)     # alttan kan kırmızısı
    light("POINT", (-2.5, -1.5, 2.6), 500, (1.0, 0.62, 0.32), 0.3)  # mum
    light("POINT", (2.8, -1.2, 2.4), 450, (1.0, 0.55, 0.28), 0.3)
    light("POINT", (0.3, 3.2, 3.0), 700, (0.7, 0.08, 0.05), 1.0)    # arkadan kenar ışığı
    camera((0.2, -8.4, 1.35), (86, 0, 0), 30)
    render(sc, "banner_raw.png")


def logo():
    sc = scene(512, 512)
    load("archdemon", (0, 1.6, -0.6), scale=1.0)
    load("d6", (0, -0.6, 0.2), rot_z=0.6, scale=6.0)
    light("POINT", (0, -2.6, -0.4), 200, (1.0, 0.15, 0.06), 0.8)
    light("POINT", (-1.4, -1.6, 2.0), 380, (1.0, 0.62, 0.32), 0.3)
    light("POINT", (0, 3.0, 2.5), 900, (0.8, 0.08, 0.04), 1.0)
    camera((0, -5.2, 1.05), (82, 0, 0), 42)
    render(sc, "logo_raw.png")


banner()
logo()
