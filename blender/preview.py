"""İblisleri altışar yan yana dizip önden çeker: renders/iblisler.png ve
renders/iblisler2.png (yalnız göz kontrolü). NECROM_SET=2 ikinci altılı."""

import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402

SETS = {
    "1": (["imp", "shade", "wraith", "hound", "brute", "archdemon"], "iblisler.png"),
    "2": (["witch", "ghoul", "albasti", "karakoncolos", "nun", "spider"], "iblisler2.png"),
}
NAMES, OUT = SETS[os.environ.get("NECROM_SET", "1")]
lib.reset()
sc = bpy.context.scene
sc.render.engine = "BLENDER_EEVEE"
sc.render.resolution_x, sc.render.resolution_y = 1800, 640
w = bpy.data.worlds.new("w")
sc.world = w
w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.02, 0.015, 0.018, 1)
for i, n in enumerate(NAMES):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{n}.glb"))
    for o in set(bpy.data.objects) - before:
        if o.parent is None:
            o.location.x += (i - 2.5) * 1.6
bpy.ops.object.light_add(type="AREA", location=(0, -4, 3))
L = bpy.context.active_object
L.data.energy = 900
L.data.size = 6
L.rotation_euler = (math.radians(55), 0, 0)
bpy.ops.object.light_add(type="POINT", location=(0, -1.5, 0.3))
bpy.context.active_object.data.energy = 300
bpy.context.active_object.data.color = (1, 0.2, 0.1)
bpy.ops.object.camera_add(location=(0, -11.5, 1.3), rotation=(math.radians(88), 0, 0))
cam = bpy.context.active_object
cam.data.lens = 32
sc.camera = cam
os.makedirs(os.path.join(lib.ROOT, "renders"), exist_ok=True)
sc.render.filepath = os.path.join(lib.ROOT, "renders", OUT)
bpy.ops.render.render(write_still=True)
print("yazıldı", sc.render.filepath)
