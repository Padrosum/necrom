"""PS2 dönemi varlık araçları: küçük prosedürel dokular, keskin örnekleme,
az poligonlu parçalar ve tek örgüye birleştirme.

Dokular 32–128 piksel, glTF'e PNG gömülür; örnekleyici NEAREST olur (Blender
"Closest"). Işık oyunda; dokular yalnız renk ve kir taşır. Eksen lib ile aynı:
Blender Z yukarı, -Y kameraya.
"""

import math
import random

import bmesh
import bpy
from mathutils import Matrix, Vector

import lib


# ---------------------------------------------------------------- gürültü

def _hash(ix, iy, seed):
    n = (ix * 374761393 + iy * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def value_noise(x, y, seed, period):
    """Döşenebilir değer gürültüsü: period hücrede kendini tekrar eder."""
    x0, y0 = math.floor(x), math.floor(y)
    fx, fy = x - x0, y - y0
    sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

    def h(i, j):
        return _hash(i % period, j % period, seed)

    a = h(x0, y0) + (h(x0 + 1, y0) - h(x0, y0)) * sx
    b = h(x0, y0 + 1) + (h(x0 + 1, y0 + 1) - h(x0, y0 + 1)) * sx
    return a + (b - a) * sy


def fbm(u, v, seed, base=4, octaves=4):
    """u, v 0..1; döşenebilir çok katlı gürültü, 0..1."""
    total, amp, norm = 0.0, 1.0, 0.0
    for o in range(octaves):
        p = base * (2 ** o)
        total += value_noise(u * p, v * p, seed + o * 17, p) * amp
        norm += amp
        amp *= 0.5
    return total / norm


def mix(a, b, t):
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(len(a)))


def clamp01(x):
    return 0.0 if x < 0 else 1.0 if x > 1 else x


# ---------------------------------------------------------------- doku ve malzeme

def image(name, size, painter):
    """painter(u, v) -> (r, g, b) sRGB 0..1. Görüntü pakete gömülür."""
    w, h = size if isinstance(size, tuple) else (size, size)
    img = bpy.data.images.new(name, w, h, alpha=False)
    px = [0.0] * (w * h * 4)
    for j in range(h):
        for i in range(w):
            r, g, b = painter(i / w, j / h)
            k = (j * w + i) * 4
            px[k] = clamp01(r)
            px[k + 1] = clamp01(g)
            px[k + 2] = clamp01(b)
            px[k + 3] = 1.0
    img.pixels.foreach_set(px)
    img.pack()
    return img


def tmat(name, img, emit=None, strength=1.0, double=False, rough=0.95, metal=0.0):
    """Dokulu, mat, PS2 malzemesi. emit: (r,g,b) ya da "tex" (doku ışır)."""
    found = bpy.data.materials.get(name)
    if found:
        return found
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = img
    tex.interpolation = "Closest"
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    bsdf.inputs["Specular IOR Level"].default_value = 0.15
    if emit == "tex":
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = strength
    elif emit is not None:
        bsdf.inputs["Emission Color"].default_value = (*emit, 1.0)
        bsdf.inputs["Emission Strength"].default_value = strength
    m.use_backface_culling = not double
    return m


def flat(name, color, emit=None, strength=1.0, double=False, rough=0.95, metal=0.0):
    """Dokusuz düz renk; gözler, alevler, ağız içi için."""
    return lib.mat(name, color, metal=metal, rough=rough, emit=emit, strength=strength, double=double)


# ---------------------------------------------------------------- hazır dokular

def tex_stone(seed=1, tint=(0.30, 0.27, 0.25), size=64):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 4)
        d = fbm(u, v, seed + 9, 8, 2)
        c = tuple(t * (0.55 + n * 0.75) for t in tint)
        if d > 0.72:  # yosun / nem lekesi
            c = mix(c, (0.10, 0.13, 0.07), 0.5)
        return c
    return image(f"stone{seed}", size, paint)


def tex_bricks(seed=2, tint=(0.27, 0.23, 0.21), size=64, rows=4, cols=2):
    def paint(u, v):
        row = math.floor(v * rows)
        off = 0.5 if row % 2 else 0.0
        bu = (u * cols + off) % 1.0
        bv = (v * rows) % 1.0
        mortar = bu < 0.05 or bv < 0.08
        n = fbm(u, v, seed, 4, 3)
        b = _hash(int(u * cols + off), row, seed)
        if mortar:
            return (0.06, 0.05, 0.05)
        k = 0.55 + n * 0.5 + (b - 0.5) * 0.25
        c = tuple(t * k for t in tint)
        if fbm(u, v, seed + 3, 4, 2) > 0.7:  # kurum
            c = mix(c, (0.03, 0.025, 0.02), 0.6)
        return c
    return image(f"bricks{seed}", size, paint)


def tex_flagstone(seed=3, size=128):
    def paint(u, v):
        cu, cv = (u * 3) % 1.0, (v * 3) % 1.0
        cell = _hash(int(u * 3 + (0.5 if int(v * 3) % 2 else 0)), int(v * 3), seed)
        joint = cu < 0.04 or cv < 0.04
        n = fbm(u, v, seed, 4, 4)
        if joint:
            return (0.03, 0.025, 0.025)
        k = 0.35 + n * 0.45 + cell * 0.15
        c = (0.30 * k, 0.27 * k, 0.25 * k)
        blood = fbm(u, v, seed + 11, 3, 3)
        if blood > 0.68:  # eski kan izi
            c = mix(c, (0.20, 0.02, 0.02), clamp01((blood - 0.68) * 5))
        return c
    return image(f"flag{seed}", size, paint)


def tex_skin(seed, base, vein=(0.35, 0.05, 0.08), size=64, spots=0.0):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 4)
        c = tuple(b * (0.7 + n * 0.55) for b in base)
        # damar: gürültünün eş-yükselti çizgisi
        w = fbm(u, v, seed + 5, 3, 3)
        line = abs(((w * 9) % 1.0) - 0.5)
        if line < 0.06:
            c = mix(c, vein, 0.55)
        if spots and fbm(u, v, seed + 13, 8, 2) > 1 - spots:
            c = mix(c, (0.05, 0.03, 0.03), 0.6)
        return c
    return image(f"skin{seed}", size, paint)


def tex_cloth(seed, base, stain=(0.18, 0.02, 0.02), size=64, stains=0.25):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 3)
        weave = 0.97 + 0.03 * ((int(u * size) // 2 + int(v * size) // 2) % 2)
        c = tuple(b * (0.6 + n * 0.6) * weave for b in base)
        s = fbm(u, v, seed + 7, 3, 3)
        if s > 1 - stains:
            c = mix(c, stain, clamp01((s - (1 - stains)) * 4))
        return c
    return image(f"cloth{seed}", size, paint)


def tex_bone(seed=4, size=64, dirty=0.5):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 4)
        c = (0.78 * (0.75 + n * 0.3), 0.70 * (0.75 + n * 0.3), 0.55 * (0.72 + n * 0.3))
        crack = abs(((fbm(u, v, seed + 3, 3, 3) * 7) % 1.0) - 0.5)
        if crack < 0.03:
            c = mix(c, (0.12, 0.08, 0.05), 0.8)
        d = fbm(u, v, seed + 8, 4, 2)
        if d > 1 - dirty * 0.5:
            c = mix(c, (0.25, 0.16, 0.08), 0.5)
        return c
    return image(f"bone{seed}", size, paint)


def tex_muscle(seed=6, size=64):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 3)
        stripe = 0.5 + 0.5 * math.sin((v * 40 + fbm(u, v, seed + 2, 3, 2) * 6) * math.pi)
        k = 0.5 + n * 0.35 + stripe * 0.2
        return (0.45 * k, 0.06 * k, 0.05 * k)
    return image(f"muscle{seed}", size, paint)


def tex_metal(seed=7, base=(0.16, 0.15, 0.15), size=32, rust=0.4):
    def paint(u, v):
        n = fbm(u, v, seed, 4, 3)
        c = tuple(b * (0.7 + n * 0.5) for b in base)
        r = fbm(u, v, seed + 4, 4, 3)
        if r > 1 - rust:
            c = mix(c, (0.30, 0.12, 0.05), clamp01((r - (1 - rust)) * 3))
        return c
    return image(f"metal{seed}", size, paint)


def tex_wood(seed=8, size=64):
    def paint(u, v):
        g = fbm(u * 0.25, v, seed, 4, 3)
        ring = 0.5 + 0.5 * math.sin((u * 30 + g * 10) * math.pi)
        k = 0.45 + ring * 0.25 + g * 0.2
        return (0.20 * k, 0.12 * k, 0.07 * k)
    return image(f"wood{seed}", size, paint)


def tex_hair(seed=9, size=64, tint=(1.0, 0.95, 0.95)):
    """Tel tel saç/kürk; tint=(1,0.95,0.95) siyah saç, başka renkte kızıl, kahve."""
    def paint(u, v):
        strand = _hash(int(u * size * 0.5), 0, seed)
        n = fbm(u, v, seed, 4, 2)
        k = 0.03 + strand * 0.05 + n * 0.03
        return tuple(min(1.0, k * t) for t in tint)
    return image(f"hair{seed}", size, paint)


# ---------------------------------------------------------------- az poligonlu parçalar

def _add(ob, name, material, parent):
    ob.name = name
    if material is not None:
        ob.data.materials.append(material)
    if parent is not None:
        ob.parent = parent
    return ob


def ball(name, loc, scale, material, parent=None, seg=8, rings=6, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=seg, ring_count=rings, radius=1.0, location=loc, rotation=rot)
    ob = bpy.context.active_object
    ob.scale = scale
    return _add(ob, name, material, parent)


def box(name, loc, size, material, parent=None, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    ob = bpy.context.active_object
    ob.scale = size
    return _add(ob, name, material, parent)


def tube(name, a, b, r0, r1=None, material=None, parent=None, seg=6):
    """a'dan b'ye uzanan konik silindir."""
    a, b = Vector(a), Vector(b)
    r1 = r0 if r1 is None else r1
    d = b - a
    L = d.length
    bpy.ops.mesh.primitive_cone_add(vertices=seg, radius1=r0, radius2=r1, depth=L, location=(a + b) / 2)
    ob = bpy.context.active_object
    ob.rotation_mode = "QUATERNION"
    ob.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(d.normalized())
    return _add(ob, name, material, parent)


def spike(name, a, b, r, material, parent=None, seg=5):
    return tube(name, a, b, r, 0.0, material, parent, seg)


def limb(name, pts, radii, material, parent=None, seg=6):
    """Eklemli kol/bacak: ardışık tüpler, eklemde küçük top."""
    out = []
    for k in range(len(pts) - 1):
        out.append(tube(f"{name}{k}", pts[k], pts[k + 1], radii[k], radii[k + 1], material, parent, seg))
    for k in range(1, len(pts) - 1):
        out.append(ball(f"{name}j{k}", pts[k], (radii[k],) * 3, material, parent, seg=6, rings=4))
    return out


def join(name, objects, parent=None):
    """Nesneleri tek örgüde birleştirir (dünya dönüşümleri uygulanır)."""
    objects = [o for o in objects if o is not None]
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.parent = None
    bpy.context.view_layer.update()
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    for o in objects:  # paylaşılan örgü varsa uygula ayrılsın
        if o.data.users > 1:
            o.data = o.data.copy()
        if not o.data.uv_layers:  # birleşince tek UV katmanı kalsın
            o.data.uv_layers.new(name="UVMap")
        else:
            o.data.uv_layers[0].name = "UVMap"
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    ob = objects[0]
    if len(objects) > 1:
        with bpy.context.temp_override(active_object=ob, selected_editable_objects=objects):
            bpy.ops.object.join()
    ob.name = name
    ob.data.name = name
    for p in ob.data.polygons:
        p.use_smooth = False  # PS2: düz gölgelenmiş yüzler değil, ama sert kenar sade durur
    if parent is not None:
        ob.parent = parent
    return ob


def smooth_shade(ob):
    for p in ob.data.polygons:
        p.use_smooth = True


def scale_uv(ob, su, sv=None):
    sv = su if sv is None else sv
    uv = ob.data.uv_layers.active
    if uv is None:
        return
    for d in uv.data:
        d.uv = (d.uv[0] * su, d.uv[1] * sv)


def box_uv(ob, scale=1.0):
    """Küp izdüşümü: tüm yüzlere dünya ölçeğinde döşenen UV (duvar, zemin)."""
    me = ob.data
    uv = me.uv_layers.active or (me.uv_layers[0] if me.uv_layers else me.uv_layers.new(name="UVMap"))
    mw = ob.matrix_world
    for poly in me.polygons:
        n = mw.to_3x3() @ poly.normal
        ax = max(range(3), key=lambda i: abs(n[i]))
        for li in poly.loop_indices:
            co = mw @ me.vertices[me.loops[li].vertex_index].co
            if ax == 0:
                u, v = co.y, co.z
            elif ax == 1:
                u, v = co.x, co.z
            else:
                u, v = co.x, co.y
            uv.data[li].uv = (u * scale, v * scale)


def jitter(ob, amount, seed=1):
    """Köşeleri biraz oynat: el yapımı, yamuk PS2 hissi."""
    rng = random.Random(seed)
    for v in ob.data.vertices:
        v.co += Vector((rng.uniform(-1, 1), rng.uniform(-1, 1), rng.uniform(-1, 1))) * amount


def tri_count(root):
    n = 0
    for o in [root] + list(root.children_recursive):
        if o.type == "MESH":
            for p in o.data.polygons:
                n += len(p.vertices) - 2
    return n


def pivot(name, loc, parent):
    """Oyunda döndürülecek eklem (ör. "Head"): boş düğüm."""
    ob = bpy.data.objects.new(name, None)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = loc
    ob.parent = parent
    return ob


def parent_keep(child, parent):
    bpy.context.view_layer.update()
    mw = child.matrix_world.copy()
    child.parent = parent
    child.matrix_parent_inverse = parent.matrix_world.inverted()
    child.matrix_world = mw
