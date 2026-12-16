"""NECROM Blender yardımcıları. Eksen: Blender Z yukarı, -Y ileri.
glTF (Bevy) dönüşümü: (x, y, z) -> (x, z, -y)."""

import os

import bpy
from mathutils import Matrix, Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.join(ROOT, "assets")
MODELS = os.path.join(ASSETS, "models")
FONT = "/usr/share/fonts/noto/NotoSans-Bold.ttf"


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def to_gltf(x, y, z):
    return [round(float(x), 4), round(float(z), 4), round(float(-y), 4)]


def mat(name, color, metal=0.0, rough=0.55, emit=None, strength=1.0, coat=0.0, double=False):
    found = bpy.data.materials.get(name)
    if found:
        return found
    m = bpy.data.materials.new(name)
    try:
        m.use_nodes = True
    except Exception:
        pass
    b = m.node_tree.nodes.get("Principled BSDF")
    b.inputs["Base Color"].default_value = (*color, 1.0)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rough
    if emit is not None:
        b.inputs["Emission Color"].default_value = (*emit, 1.0)
        b.inputs["Emission Strength"].default_value = strength
    if coat:
        b.inputs["Coat Weight"].default_value = coat
        b.inputs["Coat Roughness"].default_value = 0.18
    m.use_backface_culling = not double
    m.diffuse_color = (*color, 1.0)
    return m


def smooth(ob):
    me = ob.data
    if not hasattr(me, "polygons"):
        return
    try:
        for poly in me.polygons:
            poly.use_smooth = True
    except Exception:
        pass
    shade = getattr(me, "shade_smooth", None)
    if shade:
        try:
            shade()
        except Exception:
            pass


def link(ob, parent):
    ob.parent = parent
    smooth(ob)
    return ob


def ball(name, loc, scale, material, parent):
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=28, ring_count=14, radius=1.0, location=loc
    )
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = scale
    ob.data.materials.append(material)
    return link(ob, parent)


def cyl(name, loc, scale, rot, material, parent, verts=16):
    depth = scale[2] if isinstance(scale, tuple) else scale
    radius = scale[0] if isinstance(scale, tuple) else scale
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=1.0, depth=1.0, location=loc
    )
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = (radius, radius if not isinstance(scale, tuple) else scale[1], depth)
    ob.rotation_euler = rot
    ob.data.materials.append(material)
    return link(ob, parent)


def cone(name, loc, radius, depth, rot, material, parent):
    bpy.ops.mesh.primitive_cone_add(
        vertices=12, radius1=radius, radius2=0.004, depth=depth, location=loc
    )
    ob = bpy.context.active_object
    ob.name = name
    ob.rotation_euler = rot
    ob.data.materials.append(material)
    return link(ob, parent)


def empty(name):
    bpy.ops.object.empty_add(type="PLAIN_AXES", location=(0, 0, 0))
    ob = bpy.context.active_object
    ob.name = name
    return ob


def export_glb(path, root):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")

    def select(ob):
        ob.select_set(True)
        for child in ob.children:
            select(child)

    select(root)
    bpy.context.view_layer.objects.active = root
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_yup=True,
    )
    print("exported", path, os.path.getsize(path))


def basis_change():
    """Blender vektörünü glTF vektörüne taşıyan matris."""
    return Matrix(((1, 0, 0), (0, 0, 1), (0, -1, 0)))


def quat_to_gltf(q):
    m = basis_change()
    turned = m @ q.to_matrix() @ m.inverted()
    out = turned.to_quaternion()
    return [round(out.x, 6), round(out.y, 6), round(out.z, 6), round(out.w, 6)]


def face_up_quaternion(normal, tangent):
    """Yerel +Z'yi normale, yerel +Y'yi teğete yatıran Blender dönmesi.

    Rakamlar bu dönmeyle yüze yapışır. Zarın kendisini o yüze oturtmak için
    kuaterniyonun tersi gerekir; dice.orient onu üretir.
    """
    z = Vector(normal).normalized()
    y = Vector(tangent).normalized()
    y = (y - z * y.dot(z)).normalized()
    x = y.cross(z).normalized()
    y = z.cross(x).normalized()
    rot = Matrix.Identity(3)
    rot.col[0] = x
    rot.col[1] = y
    rot.col[2] = z
    return rot.to_quaternion()


def frame_on_face(normal):
    n = Vector(normal).normalized()
    ref = Vector((0, 1, 0))
    if abs(n.dot(ref)) > 0.85:
        ref = Vector((1, 0, 0))
    x = ref.cross(n).normalized()
    y = n.cross(x).normalized()
    return x, y
