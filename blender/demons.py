"""Altı iblis, PS2 korku bütçesi (her biri ~1–4 bin üçgen, 64 piksel dokular).

Blender'da -Y kameraya bakar; glTF'te bu +Z'dir. Her iblisin "Body" örgüsü ve
oyunda seğirtilen "Head" eklemi vardır; ağzı olanlarda "Jaw" eklemi başın
çocuğudur. Eklemler boş düğümdür, örgüler onların altında durur.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import random
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

V = Vector


# ---------------------------------------------------------------- yardımcılar

def teeth(name, center, width, n, length, mat, down=True, depth=0.0, curve=0.0):
    """Ağız çizgisi boyunca sivri diş sırası."""
    out = []
    c = V(center)
    for i in range(n):
        t = i / max(1, n - 1) - 0.5
        p = c + V((t * width, -curve * (0.25 - t * t) + depth, 0))
        L = length * (0.6 + 0.4 * (1 - abs(t) * 1.6)) if n > 2 else length
        tip = p + V((0, -0.004, -L if down else L))
        out.append(ps2.spike(f"{name}{i}", p, tip, width / n * 0.55, mat, seg=3))
    return out


def eye(name, loc, r, mat):
    return ps2.ball(name, loc, (r, r * 0.7, r * 0.8), mat, seg=6, rings=4)


def horn(name, base, dirs, r0, mat, seg=5):
    """Kıvrık boynuz: dirs adım vektörleri, yarıçap uca doğru incelir."""
    pts = [V(base)]
    for d in dirs:
        pts.append(pts[-1] + V(d))
    n = len(pts) - 1
    radii = [r0 * (1 - k / n) + 0.003 for k in range(n + 1)]
    radii[-1] = 0.0
    return ps2.limb(name, pts, radii, mat, seg=seg)


def finger_claws(name, wrist, forward, spread, length, n, skin, claw):
    out = []
    w = V(wrist)
    f = V(forward).normalized()
    side = f.cross(V((0, 0, 1))).normalized()
    for i in range(n):
        t = (i / max(1, n - 1) - 0.5) * spread
        d = (f + side * t).normalized()
        knuckle = w + d * length * 0.6
        out.append(ps2.tube(f"{name}{i}", w, knuckle, 0.012, 0.009, skin, seg=4))
        out.append(ps2.spike(f"{name}c{i}", knuckle, knuckle + (d + V((0, 0, -0.6))).normalized() * length * 0.55,
                             0.009, claw, seg=3))
    return out


def rig(root, body_parts, head_parts, neck, jaw_parts=None, jaw_at=None):
    """Body örgüsü, Head eklemi ve isteğe bağlı Jaw eklemi."""
    body = ps2.join("Body", body_parts, root)
    head = ps2.pivot("Head", neck, root)
    hm = ps2.join("HeadMesh", head_parts)
    ps2.parent_keep(hm, head)
    if jaw_parts:
        jaw = ps2.pivot("Jaw", jaw_at, None)
        ps2.parent_keep(jaw, head)
        jm = ps2.join("JawMesh", jaw_parts)
        ps2.parent_keep(jm, jaw)
    return body


# ---------------------------------------------------------------- 1. Küçük İmp

def build_imp(root):
    skin = ps2.tmat("imp-skin", ps2.tex_skin(31, (0.42, 0.45, 0.34), (0.25, 0.08, 0.12), 64, spots=0.15))
    bone = ps2.tmat("imp-bone", ps2.tex_bone(32, 32, 0.9))
    tooth = ps2.flat("imp-tooth", (0.85, 0.82, 0.68), rough=0.5)
    gum = ps2.flat("imp-mouth", (0.10, 0.0, 0.01))
    eyem = ps2.flat("imp-eye", (0.9, 0.9, 0.7), emit=(1.0, 0.95, 0.6), strength=3.0)
    stone = ps2.tmat("imp-stone", ps2.tex_stone(33, (0.25, 0.23, 0.22), 32))

    body = []
    # kafatası yığını üstüne tünemiş
    body.append(ps2.box("perch", (0, 0.05, 0.22), (0.62, 0.5, 0.44), stone))
    rng = random.Random(4)
    for i in range(6):
        x, y = -0.22 + (i % 3) * 0.22, -0.2 + (i // 3) * 0.08
        body.append(ps2.ball(f"ps{i}", (x, y, 0.48 + rng.uniform(0, 0.03)), (0.09, 0.1, 0.08), bone, seg=6, rings=4))
        body.append(ps2.ball(f"pse{i}a", (x - 0.03, y - 0.08, 0.48), (0.022,) * 3, gum, seg=4, rings=3))
        body.append(ps2.ball(f"pse{i}b", (x + 0.03, y - 0.08, 0.48), (0.022,) * 3, gum, seg=4, rings=3))
    # kambur, sıska gövde, omurga çıkıntıları
    body.append(ps2.ball("pelvis", (0, 0.08, 0.66), (0.12, 0.1, 0.09), skin))
    body.append(ps2.tube("torso", (0, 0.08, 0.68), (0, -0.02, 0.98), 0.11, 0.14, skin, seg=7))
    body.append(ps2.ball("chest", (0, -0.03, 0.98), (0.16, 0.12, 0.11), skin))
    for k in range(6):
        z = 0.7 + k * 0.055
        body.append(ps2.spike(f"vert{k}", (0, 0.13 - k * 0.012, z), (0, 0.19 - k * 0.012, z + 0.02), 0.022, bone, seg=4))
    for k in range(4):  # kaburgalar derinin altından
        z = 0.84 + k * 0.035
        for sx in (-1, 1):
            body.append(ps2.tube(f"rib{k}{sx}", (sx * 0.06, -0.1, z), (sx * 0.13, -0.02, z - 0.02), 0.008, 0.006, skin, seg=3))
    # bacaklar: çömelmiş, uzun ayak parmakları
    for sx in (-1, 1):
        body += ps2.limb(f"leg{sx}", [(sx * 0.1, 0.06, 0.64), (sx * 0.2, -0.2, 0.62), (sx * 0.16, -0.08, 0.47)],
                         [0.05, 0.035, 0.03], skin)
        body += finger_claws(f"toe{sx}", (sx * 0.16, -0.08, 0.47), (sx * 0.15, -1, -0.15), 0.8, 0.12, 3, skin, bone)
    # kollar: dizlere kadar uzun, pençeler kafataslarında
    for sx in (-1, 1):
        body += ps2.limb(f"arm{sx}", [(sx * 0.17, -0.02, 1.0), (sx * 0.3, -0.12, 0.8), (sx * 0.26, -0.26, 0.6)],
                         [0.035, 0.025, 0.02], skin)
        body += finger_claws(f"fng{sx}", (sx * 0.26, -0.26, 0.6), (0, -1, -0.5), 1.0, 0.16, 4, skin, bone)
    # kuyruk
    body += ps2.limb("tail", [(0, 0.15, 0.66), (0.1, 0.35, 0.58), (0.25, 0.42, 0.5), (0.32, 0.38, 0.4)],
                     [0.03, 0.022, 0.015, 0.0], skin)

    neck = V((0, -0.06, 1.06))
    head = [
        ps2.tube("neck", (0, -0.02, 1.0), (0, -0.07, 1.1), 0.05, 0.045, skin),
        ps2.ball("skull", (0, -0.06, 1.2), (0.15, 0.16, 0.14), skin, seg=8, rings=6),
        ps2.ball("brow", (0, -0.17, 1.23), (0.12, 0.05, 0.04), skin, seg=6, rings=4),
        ps2.ball("cheek", (0, -0.16, 1.12), (0.13, 0.08, 0.06), skin, seg=6, rings=4),
        # kulak kulağa sırıtış: koyu ağız şeridi
        ps2.box("grin", (0, -0.215, 1.11), (0.22, 0.03, 0.035), gum, rot=(0.15, 0, 0)),
        eye("eyeL", (-0.05, -0.2, 1.2), 0.026, eyem), eye("eyeR", (0.05, -0.2, 1.2), 0.026, eyem),
        ps2.ball("sockL", (-0.05, -0.19, 1.205), (0.04, 0.02, 0.035), gum, seg=6, rings=3),
        ps2.ball("sockR", (0.05, -0.19, 1.205), (0.04, 0.02, 0.035), gum, seg=6, rings=3),
    ]
    head += teeth("tu", (0, -0.235, 1.128), 0.2, 11, 0.03, tooth, down=True, curve=0.06)
    head += teeth("tl", (0, -0.235, 1.094), 0.19, 10, 0.026, tooth, down=False, curve=0.06)
    for sx in (-1, 1):  # yarasa kulakları
        head.append(ps2.spike(f"ear{sx}", (sx * 0.13, -0.04, 1.24), (sx * 0.34, 0.04, 1.4), 0.06, skin, seg=3))
    rig(root, body, head, neck)


# ---------------------------------------------------------------- 2. Gölge İblis

def build_shade(root):
    cloth = ps2.tmat("shade-cloth", ps2.tex_cloth(41, (0.06, 0.055, 0.07), (0.01, 0.0, 0.0), 64, 0.2), double=True)
    void = ps2.flat("shade-void", (0.0, 0.0, 0.0), rough=1.0)
    tooth = ps2.flat("shade-tooth", (0.9, 0.88, 0.8), emit=(0.25, 0.24, 0.2), strength=1.0)
    eyem = ps2.flat("shade-eye", (1.0, 0.1, 0.05), emit=(1.0, 0.08, 0.04), strength=6.0)
    skin = ps2.tmat("shade-skin", ps2.tex_skin(42, (0.18, 0.17, 0.2), (0.05, 0.05, 0.08), 32))

    body = []
    cloak = ps2.tube("cloak", (0, 0.05, 0.0), (0, 0.02, 1.62), 0.5, 0.2, cloth, seg=9)
    ps2.jitter(cloak, 0.03, 5)
    body.append(cloak)
    body.append(ps2.ball("shoulders", (0, 0.02, 1.58), (0.32, 0.2, 0.12), cloth, seg=8, rings=4))
    rng = random.Random(9)
    for i in range(9):  # yırtık etek uçları
        a = math.tau * i / 9
        x, y = math.cos(a) * 0.48, math.sin(a) * 0.48 + 0.05
        body.append(ps2.spike(f"rag{i}", (x, y, 0.25), (x * 1.15, y * 1.15, -0.02 + rng.uniform(0, 0.05)), 0.09, cloth, seg=3))
    # yere değen uzun kollar, ince uzun parmaklar
    for sx in (-1, 1):
        body += ps2.limb(f"arm{sx}", [(sx * 0.3, 0.0, 1.55), (sx * 0.42, -0.12, 1.05), (sx * 0.4, -0.2, 0.55)],
                         [0.08, 0.06, 0.035], cloth)
        body += finger_claws(f"fng{sx}", (sx * 0.4, -0.2, 0.55), (sx * 0.1, -0.2, -1), 0.9, 0.3, 4, skin, skin)

    neck = V((0, 0.0, 1.62))
    hood = ps2.ball("hood", (0, 0.02, 1.86), (0.22, 0.22, 0.27), cloth, seg=8, rings=6)
    ps2.jitter(hood, 0.012, 6)
    head = [
        hood,
        ps2.spike("hoodtip", (0, 0.1, 2.05), (0, 0.22, 2.24), 0.1, cloth, seg=4),
        ps2.ball("face", (0, -0.1, 1.84), (0.16, 0.1, 0.2), void, seg=8, rings=5),
        eye("eyeL", (-0.05, -0.19, 1.9), 0.012, eyem), eye("eyeR", (0.05, -0.19, 1.9), 0.012, eyem),
    ]
    # yüzün olması gereken karanlıkta, fazla geniş bir sırıtış
    head += teeth("tu", (0, -0.2, 1.78), 0.22, 14, 0.035, tooth, down=True, curve=0.05)
    head += teeth("tl", (0, -0.2, 1.735), 0.2, 13, 0.03, tooth, down=False, curve=0.05)
    rig(root, body, head, neck)


# ---------------------------------------------------------------- 3. Hortlak

def build_wraith(root):
    gown = ps2.tmat("wraith-gown", ps2.tex_cloth(51, (0.62, 0.62, 0.58), (0.25, 0.22, 0.16), 64, 0.35), double=True)
    pale = ps2.tmat("wraith-skin", ps2.tex_skin(52, (0.72, 0.74, 0.76), (0.35, 0.42, 0.52), 64))
    hair = ps2.tmat("wraith-hair", ps2.tex_hair(53, 64), double=True)
    void = ps2.flat("wraith-void", (0.0, 0.0, 0.0))
    pupil = ps2.flat("wraith-pupil", (0.9, 0.95, 1.0), emit=(0.8, 0.9, 1.0), strength=4.0)

    body = []
    dress = ps2.tube("gown", (0, 0.04, 0.12), (0, 0.0, 1.42), 0.36, 0.16, gown, seg=10)
    ps2.jitter(dress, 0.025, 7)
    body.append(dress)
    rng = random.Random(3)
    for i in range(10):  # yerden kesik, yırtık kefen uçları: ayak yok, süzülüyor
        a = math.tau * i / 10
        x, y = math.cos(a) * 0.35, math.sin(a) * 0.35 + 0.04
        body.append(ps2.spike(f"rag{i}", (x, y, 0.2), (x * 1.1, y * 1.1, 0.0 + rng.uniform(-0.04, 0.08)), 0.08, gown, seg=3))
    body.append(ps2.ball("chest", (0, 0.0, 1.36), (0.17, 0.11, 0.12), gown))
    # bir kol yanda sarkık, öteki kameraya uzanmış
    body += ps2.limb("armL", [(-0.17, 0.0, 1.4), (-0.24, -0.04, 1.08), (-0.25, -0.06, 0.82)], [0.035, 0.028, 0.022], pale)
    body += finger_claws("fngL", (-0.25, -0.06, 0.82), (0, -0.2, -1), 0.7, 0.12, 4, pale, pale)
    body += ps2.limb("armR", [(0.17, 0.0, 1.4), (0.24, -0.3, 1.32), (0.2, -0.62, 1.3)], [0.035, 0.028, 0.022], pale)
    body += finger_claws("fngR", (0.2, -0.62, 1.3), (0, -1, 0.1), 0.9, 0.14, 4, pale, pale)

    neck = V((0, 0.0, 1.5))
    head = [
        ps2.tube("neck", (0, 0.0, 1.44), (0, -0.01, 1.56), 0.04, 0.035, pale),
        ps2.ball("face", (0, -0.02, 1.66), (0.1, 0.11, 0.13), pale, seg=8, rings=6),
        ps2.ball("sockL", (-0.04, -0.11, 1.68), (0.03, 0.015, 0.035), void, seg=6, rings=4),
        ps2.ball("sockR", (0.04, -0.11, 1.68), (0.03, 0.015, 0.035), void, seg=6, rings=4),
        eye("eyeL", (-0.04, -0.125, 1.675), 0.006, pupil), eye("eyeR", (0.04, -0.125, 1.675), 0.006, pupil),
        ps2.ball("mouth", (0, -0.11, 1.58), (0.03, 0.015, 0.05), void, seg=6, rings=4),  # açık, çığlık
        ps2.ball("scalp", (0, 0.01, 1.71), (0.115, 0.12, 0.11), hair, seg=8, rings=5),
    ]
    # uzun siyah saç: yüzün önünden ve arkadan sarkan şeritler
    for i in range(11):
        t = i / 10 - 0.5
        x = t * 0.24
        front = abs(t) < 0.32 and i % 2 == 0  # yüzün önüne düşen tutamlar, aralarından göz görünür
        y = -0.12 if front else 0.05 + abs(t) * 0.05
        top = (x, y + (0.04 if front else 0), 1.76)
        bot = (x * 1.3, y - (0.04 if front else -0.05), 0.95 + abs(t) * 0.25 + (0.25 if front else 0))
        if front and abs(t) < 0.12:
            continue  # tam ortada boşluk: göz ve ağız seçilsin
        strip = ps2.tube(f"hair{i}", top, bot, 0.03, 0.018, hair, seg=3)
        head.append(strip)
    rig(root, body, head, neck)


# ---------------------------------------------------------------- 4. Cehennem Tazısı

def build_hound(root):
    meat = ps2.tmat("hound-meat", ps2.tex_muscle(61, 64))
    bone = ps2.tmat("hound-bone", ps2.tex_bone(62, 32, 0.7))
    tooth = ps2.flat("hound-tooth", (0.85, 0.8, 0.62), rough=0.5)
    gum = ps2.flat("hound-mouth", (0.12, 0.0, 0.0))
    eyem = ps2.flat("hound-eye", (1.0, 0.45, 0.05), emit=(1.0, 0.4, 0.04), strength=6.0)

    body = []
    body.append(ps2.tube("trunk", (0, 0.42, 0.62), (0, -0.2, 0.72), 0.13, 0.17, meat, seg=8))
    body.append(ps2.ball("haunch", (0, 0.42, 0.62), (0.14, 0.14, 0.13), meat))
    body.append(ps2.ball("chest", (0, -0.22, 0.7), (0.17, 0.16, 0.17), meat))
    for k in range(7):  # açıkta kaburgalar
        y = -0.2 + k * 0.08
        for sx in (-1, 1):
            body += ps2.limb(f"rib{k}{sx}", [(sx * 0.03, y, 0.86), (sx * 0.2, y + 0.02, 0.72), (sx * 0.12, y + 0.03, 0.52)],
                             [0.012, 0.012, 0.008], bone, seg=3)
    for k in range(9):  # omurga dikenleri
        y = -0.3 + k * 0.09
        body.append(ps2.spike(f"sp{k}", (0, y, 0.86 - k * 0.012), (0, y + 0.06, 1.0 - k * 0.015), 0.025, bone, seg=4))
    legs = [(-0.12, -0.24, 1), (0.12, -0.24, 1), (-0.12, 0.42, -1), (0.12, 0.42, -1)]
    for i, (x, y, f) in enumerate(legs):
        body += ps2.limb(f"leg{i}", [(x, y, 0.62), (x * 1.2, y + 0.08 * f, 0.36), (x * 1.1, y - 0.04 * f, 0.1)],
                         [0.055, 0.035, 0.03], meat)
        body += finger_claws(f"paw{i}", (x * 1.1, y - 0.04 * f, 0.1), (0, -1, -0.4), 0.8, 0.1, 3, bone, bone)
    body += ps2.limb("tail", [(0, 0.5, 0.66), (0, 0.72, 0.6), (0.05, 0.9, 0.48)], [0.03, 0.018, 0.0], bone, seg=4)

    neck = V((0, -0.32, 0.8))
    head = [
        ps2.tube("neck", (0, -0.28, 0.76), (0, -0.44, 0.86), 0.09, 0.08, meat),
        ps2.ball("skull", (0, -0.5, 0.9), (0.11, 0.13, 0.1), bone, seg=7, rings=5),
        ps2.tube("snout", (0, -0.55, 0.88), (0, -0.84, 0.84), 0.075, 0.045, bone, seg=6),
        ps2.box("palate", (0, -0.7, 0.83), (0.1, 0.28, 0.02), gum),
    ]
    for k, (x, z) in enumerate([(-0.045, 0.94), (0.045, 0.94), (-0.07, 0.905), (0.07, 0.905)]):
        head.append(eye(f"eye{k}", (x, -0.6 + abs(x) * 0.6, z), 0.016, eyem))
    for sx in (-1, 1):
        head.append(ps2.spike(f"horn{sx}", (sx * 0.06, -0.48, 0.98), (sx * 0.14, -0.36, 1.12), 0.025, bone, seg=4))
    head += teeth("tu", (0, -0.86, 0.835), 0.07, 4, 0.04, tooth, down=True)
    for sx in (-1, 1):
        for k in range(5):
            y = -0.58 - k * 0.055
            head.append(ps2.spike(f"tf{sx}{k}", (sx * 0.05, y, 0.84), (sx * 0.052, y - 0.005, 0.8), 0.009, tooth, seg=3))
    jaw_at = V((0, -0.54, 0.82))
    jaw = [ps2.tube("jaw", (0, -0.54, 0.82), (0, -0.82, 0.78), 0.05, 0.03, bone, seg=5),
           ps2.box("tongue", (0, -0.68, 0.81), (0.06, 0.2, 0.015), gum)]
    for sx in (-1, 1):
        for k in range(5):
            y = -0.6 - k * 0.05
            jaw.append(ps2.spike(f"tl{sx}{k}", (sx * 0.035, y, 0.81), (sx * 0.036, y - 0.004, 0.85), 0.008, tooth, seg=3))
    rig(root, body, head, neck, jaw, jaw_at)


# ---------------------------------------------------------------- 5. İblis (kasap)

def build_brute(root):
    skin = ps2.tmat("brute-skin", ps2.tex_skin(71, (0.48, 0.36, 0.34), (0.15, 0.03, 0.03), 64, spots=0.2))
    apron = ps2.tmat("brute-apron", ps2.tex_cloth(72, (0.22, 0.16, 0.10), (0.25, 0.01, 0.01), 64, 0.55))
    bone = ps2.tmat("brute-bone", ps2.tex_bone(73, 64, 0.9))
    iron = ps2.tmat("brute-iron", ps2.tex_metal(74, (0.2, 0.19, 0.19), 32, 0.55), rough=0.6, metal=0.4)
    stitch = ps2.flat("brute-stitch", (0.05, 0.02, 0.02))
    void = ps2.flat("brute-void", (0.0, 0.0, 0.0))
    eyem = ps2.flat("brute-eye", (1.0, 0.1, 0.02), emit=(1.0, 0.08, 0.02), strength=7.0)
    blood = ps2.flat("brute-blood", (0.25, 0.01, 0.01), rough=0.3)

    body = []
    for sx in (-1, 1):
        body += ps2.limb(f"leg{sx}", [(sx * 0.16, 0.0, 0.98), (sx * 0.2, -0.04, 0.5), (sx * 0.2, 0.02, 0.08)],
                         [0.11, 0.09, 0.08], skin, seg=7)
        body.append(ps2.box(f"boot{sx}", (sx * 0.2, -0.06, 0.06), (0.18, 0.3, 0.12), iron))
    body.append(ps2.ball("gut", (0, -0.06, 1.16), (0.36, 0.3, 0.3), skin, seg=10, rings=7))
    body.append(ps2.ball("chest", (0, -0.02, 1.5), (0.4, 0.26, 0.24), skin, seg=10, rings=7))
    for k in range(7):  # göğüs dikişi
        z = 1.08 + k * 0.08
        body.append(ps2.box(f"st{k}", (0.02 * ((k % 2) * 2 - 1), -0.36 + max(0, 1.3 - z) * 0.3 + (0.04 if z > 1.35 else 0), z),
                            (0.08, 0.02, 0.012), stitch, rot=(0, 0, 0.3 * ((k % 2) * 2 - 1))))
    body.append(ps2.box("apron", (0, -0.33, 0.95), (0.5, 0.04, 0.85), apron, rot=(0.12, 0, 0)))
    for sx in (-1, 1):  # omuz zincirleri ve kollar
        body.append(ps2.ball(f"delt{sx}", (sx * 0.42, 0.0, 1.62), (0.14, 0.14, 0.13), skin))
        body += ps2.limb(f"arm{sx}", [(sx * 0.46, 0.0, 1.6), (sx * 0.56, -0.08, 1.22), (sx * 0.5, -0.24, 0.98)],
                         [0.11, 0.09, 0.07], skin, seg=7)
        body.append(ps2.ball(f"fist{sx}", (sx * 0.5, -0.27, 0.95), (0.08, 0.08, 0.08), skin))
    for k in range(10):  # çapraz zincir
        t = k / 9
        p = V((-0.38 + 0.76 * t, -0.27 + 0.05 * math.sin(t * math.pi), 1.72 - 0.6 * t))
        bpy.ops.mesh.primitive_torus_add(major_radius=0.04, minor_radius=0.012, major_segments=6, minor_segments=3,
                                         location=p, rotation=(0, math.pi / 2 * (k % 2), -0.7))
        o = bpy.context.active_object
        o.data.materials.append(iron)
        body.append(o)
    # satır: sağ elde, ağzında kan
    body.append(ps2.tube("handle", (0.5, -0.27, 0.95), (0.5, -0.3, 0.78), 0.025, 0.025, apron, seg=5))
    body.append(ps2.box("cleaver", (0.52, -0.33, 0.6), (0.04, 0.32, 0.34), iron, rot=(0.15, 0, 0)))
    body.append(ps2.box("cleaverblood", (0.52, -0.47, 0.5), (0.042, 0.05, 0.14), blood, rot=(0.15, 0, 0)))

    neck = V((0, -0.04, 1.72))
    head = [
        ps2.tube("neck", (0, -0.02, 1.66), (0, -0.06, 1.8), 0.14, 0.12, skin),
        ps2.ball("cranium", (0, -0.06, 1.95), (0.16, 0.17, 0.17), bone, seg=8, rings=6),  # keçi kafatası maske
        ps2.tube("muzzle", (0, -0.14, 1.9), (0, -0.36, 1.78), 0.1, 0.06, bone, seg=6),
        ps2.ball("sockL", (-0.08, -0.2, 1.96), (0.045, 0.03, 0.045), void, seg=6, rings=4),
        ps2.ball("sockR", (0.08, -0.2, 1.96), (0.045, 0.03, 0.045), void, seg=6, rings=4),
        eye("eyeL", (-0.08, -0.225, 1.955), 0.016, eyem), eye("eyeR", (0.08, -0.225, 1.955), 0.016, eyem),
        ps2.box("nose", (0, -0.36, 1.8), (0.06, 0.02, 0.05), void),
    ]
    for sx in (-1, 1):  # koç boynuzları: dışa ve aşağı kıvrılır
        head += horn(f"horn{sx}", (sx * 0.12, -0.02, 2.06),
                     [(sx * 0.12, 0.06, 0.12), (sx * 0.14, 0.12, -0.02), (sx * 0.06, 0.02, -0.16), (sx * -0.02, -0.12, -0.1),
                      (sx * -0.04, -0.12, 0.04)], 0.06, bone, seg=6)
    head += teeth("tu", (0, -0.34, 1.75), 0.1, 6, 0.04, bone, down=True)
    rig(root, body, head, neck)


# ---------------------------------------------------------------- 6. Başiblis

def build_archdemon(root):
    hide = ps2.tmat("arch-hide", ps2.tex_skin(81, (0.14, 0.07, 0.07), (0.6, 0.12, 0.02), 64, spots=0.3))
    robe = ps2.tmat("arch-robe", ps2.tex_cloth(82, (0.12, 0.02, 0.03), (0.02, 0.0, 0.0), 64, 0.3), double=True)
    bone = ps2.tmat("arch-bone", ps2.tex_bone(83, 64, 1.0))
    horn_m = ps2.flat("arch-horn", (0.03, 0.025, 0.025), rough=0.4)
    ember = ps2.flat("arch-ember", (1.0, 0.35, 0.05), emit=(1.0, 0.3, 0.04), strength=10.0)
    eyem = ps2.flat("arch-eye", (1.0, 0.05, 0.02), emit=(1.0, 0.04, 0.02), strength=9.0)
    void = ps2.flat("arch-void", (0.0, 0.0, 0.0))
    tooth = ps2.flat("arch-tooth", (0.8, 0.74, 0.6), rough=0.5)

    body = []
    r = ps2.tube("robe", (0, 0.05, 0.0), (0, 0.0, 1.55), 0.62, 0.3, robe, seg=10)
    ps2.jitter(r, 0.03, 11)
    body.append(r)
    body.append(ps2.ball("waist", (0, 0.0, 1.55), (0.3, 0.22, 0.14), hide))
    # açık göğüs kafesi, içinde yanan kor
    body.append(ps2.ball("core", (0, -0.02, 1.84), (0.14, 0.12, 0.16), ember, seg=7, rings=5))
    body.append(ps2.ball("back", (0, 0.12, 1.88), (0.34, 0.16, 0.3), hide, seg=9, rings=6))
    for k in range(6):
        z = 1.66 + k * 0.07
        for sx in (-1, 1):
            body += ps2.limb(f"rib{k}{sx}", [(sx * 0.03, -0.2, z + 0.02), (sx * 0.3, -0.12, z), (sx * 0.32, 0.08, z - 0.02)],
                             [0.016, 0.018, 0.016], bone, seg=4)
    body.append(ps2.tube("sternum", (0, -0.2, 1.64), (0, -0.21, 2.06), 0.02, 0.02, bone, seg=4))
    for sx in (-1, 1):  # omuz dikenleri
        body.append(ps2.ball(f"sh{sx}", (sx * 0.42, 0.05, 2.06), (0.17, 0.15, 0.13), hide))
        for k in range(3):
            body.append(ps2.spike(f"shs{sx}{k}", (sx * (0.4 + k * 0.05), 0.05, 2.12), (sx * (0.5 + k * 0.1), 0.1, 2.4 - k * 0.06),
                                  0.035, horn_m, seg=4))
    # dört kol: üstteki ikisi yanlara açık, alttakiler masaya uzanır
    arms = [
        [(0.45, 0.05, 2.02), (0.8, -0.05, 1.8), (0.95, -0.25, 1.95)],
        [(0.4, 0.0, 1.8), (0.55, -0.25, 1.45), (0.35, -0.6, 1.25)],
    ]
    for sx in (-1, 1):
        for i, pts in enumerate(arms):
            pp = [(sx * x, y, z) for x, y, z in pts]
            body += ps2.limb(f"arm{sx}{i}", pp, [0.08, 0.06, 0.045], hide, seg=6)
            fwd = (V(pp[2]) - V(pp[1])).normalized()
            body += finger_claws(f"cl{sx}{i}", pp[2], fwd, 0.9, 0.2, 4, hide, horn_m)

    neck = V((0, 0.0, 2.12))
    head = [
        ps2.tube("neck", (0, 0.02, 2.06), (0, -0.02, 2.22), 0.1, 0.09, hide),
        ps2.ball("skull", (0, -0.03, 2.38), (0.15, 0.16, 0.2), hide, seg=8, rings=6),
        ps2.ball("jawline", (0, -0.1, 2.26), (0.13, 0.1, 0.07), hide, seg=7, rings=4),
        ps2.box("mouth", (0, -0.19, 2.25), (0.16, 0.02, 0.045), void),
    ]
    for k, (x, z) in enumerate([(-0.05, 2.42), (0.05, 2.42), (-0.09, 2.37), (0.09, 2.37), (-0.04, 2.48), (0.04, 2.48)]):
        head.append(eye(f"eye{k}", (x, -0.17 + abs(x) * 0.3, z), 0.016 if k < 4 else 0.011, eyem))
    head += teeth("tu", (0, -0.2, 2.272), 0.15, 9, 0.03, tooth, down=True)
    head += teeth("tl", (0, -0.2, 2.228), 0.14, 8, 0.028, tooth, down=False)
    for k in range(7):  # boynuz tacı
        a = math.pi * (0.1 + 0.8 * k / 6)
        base = (math.cos(a) * 0.14, 0.02 - math.sin(a) * 0.02, 2.48 + math.sin(a) * 0.05)
        L = 0.22 + 0.18 * math.sin(a)
        head += horn(f"crown{k}", base, [(math.cos(a) * 0.08, 0.03, L * 0.5), (math.cos(a) * 0.06, 0.06, L * 0.5)],
                     0.035, horn_m, seg=4)
    for sx in (-1, 1):  # büyük yan boynuzlar
        head += horn(f"big{sx}", (sx * 0.13, 0.0, 2.42),
                     [(sx * 0.18, 0.04, 0.06), (sx * 0.16, 0.08, 0.18), (sx * 0.04, 0.06, 0.22), (sx * -0.04, 0.0, 0.12)],
                     0.06, horn_m, seg=5)
    rig(root, body, head, neck)


def export(name, builder):
    lib.reset()
    root = lib.empty(name)
    builder(root)
    print(name, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, f"{name}.glb"), root)


def main():
    export("imp", build_imp)
    export("shade", build_shade)
    export("wraith", build_wraith)
    export("hound", build_hound)
    export("brute", build_brute)
    export("archdemon", build_archdemon)


if __name__ == "__main__":
    main()
