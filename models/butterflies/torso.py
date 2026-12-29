"""ตัวผีเสื้อ อก ท้อง หัว หนวด และขา ปรับตามค่าใน bodies.py"""
import math

import numpy as np

from clay import any_dir
from wings import curve, step


def coat(skin, d):
    """สีขนบนอกตรงทิศ d คืน (สีโคน, สีปลาย)"""
    side, front, up = abs(d[0]), -d[1], d[2]
    wave = math.sin(d[0] * 8.5 + 1.2) * math.sin(d[1] * 8.0 + 0.4) + 0.6 * math.sin(d[2] * 9.0)
    where = {
        "stripe": side < 0.24 and up > 0.1,
        "flank": side > 0.42 and up < 0.62,
        "under": up < -0.20,
        "collar": front > 0.74,
        "patch": side > 0.55 and up < 0.40 and math.sin(d[1] * 6.5 + 0.9) > -0.25,
        "blotch": wave > 0.05,
        "dots": wave > 0.72,
        "beads": wave > 0.55 and up < 0.25,
        # แถบเฉียงข้างอก กับเส้นคู่บนหลัง แบบหนอนมะนาว
        "slant": side > 0.30 and up < 0.70 and math.sin(d[1] * 9.5 + d[2] * 3.5 + 0.6) > 0.62,
        "twin": up > 0.35 and 0.30 < side < 0.52,
    }
    low, high = skin["fur"], skin["tip"]
    for place, a, b in skin["coat"]:
        if where[place]:
            low, high = a, b
    return np.array(low), np.array(high)


def belt(skin, t, a, band):
    """สีท้องที่ระยะ t รอบตัวมุม a band คือตำแหน่งในปล้อง"""
    s = np.sin(a)
    under = step(skin["skirt"] + 0.25, skin["skirt"] - 0.25, s)[:, None]
    c = np.array(skin["back"]) * (0.8 + 0.5 * band) * (1 - under) + np.array(skin["belly"]) * (0.80 + 0.30 * band) * under
    for key, on in (
        ("rings", step(0.80, 0.96, band) * np.ones(len(a))),
        ("side", step(0.17, 0.09, np.abs(s - 0.02)) * (0.4 + 0.6 * step(0.75, 0.4, band))),
        ("spine", step(0.93, 0.985, s)),
        ("specks", step(0.20, 0.10, np.abs(s + 0.05)) * step(0.45, 0.15, band)),
    ):
        if key in skin:
            c = c + (np.array(skin[key]) - c) * on[:, None]
    return c


def trunk(clay, skin, rng):
    """ท้องเก้าปล้อง อก หัว ตา และขน ตัวเบาไม่มีขนแต่อกหนาขึ้นเท่าขน"""
    light, long, fuzz = clay.light, skin["long"], skin["fuzz"]
    n, cols = (7, 8) if light else (72, 24)
    a = np.linspace(0, 2 * math.pi, cols, endpoint=False)

    def girth(t):
        cone = math.sin(math.pi * min(1, 0.16 + 0.84 * t) ** 0.82) ** 0.75 if t < 1 else 0.0
        drum = 0.92 * max(0.0, 1 - t**7) ** 0.5
        r = 0.36 * skin["fat"] * (cone + (drum - cone) * skin["blunt"]) * (1 + skin["swell"] * (t - 0.5))
        return max(r, 0.012)

    rings, tints = [], []
    for i in range(n + 1):
        t = i / n
        band = 0.5 + 0.5 * math.cos(t * 9 * 2 * math.pi)
        r = girth(t) * (1 if light else 1 - 0.10 * band**6)
        rings.append(np.stack([r * np.cos(a), np.full(cols, 0.62 + long * t), 0.02 - 0.42 * t * t + r * 0.94 * np.sin(a)], 1))
        tints.append([tuple(c) for c in belt(skin, t, a, 0.4 if light else band)])
    clay.grid(rings, tints)
    chest = np.array((0.50 * skin["chest"], 0.86 * skin["chest"] ** 0.5, 0.50 * skin["chest"]))
    puff = 1 + 0.12 * fuzz if light else 1.0
    clay.ball((0, -0.08, 0.06), chest * puff, (lambda d: coat(skin, d)[0] * 0.65 + coat(skin, d)[1] * 0.35) if light else (lambda d: coat(skin, d)[0]), 14, 22)
    fur, tip = np.array(skin["fur"]), np.array(skin["tip"])
    clay.ball((0, -1.10, 0.05), (0.27, 0.25, 0.25), tuple(fur))
    for s in (1, -1):
        clay.ball((s * 0.215, -1.17, 0.10), (0.155, 0.185, 0.195), skin["eye"], 14, 18)
        if "face" in skin and not light:
            for x, y, z, r in ((0.10, -1.33, 0.16, 0.045), (0.09, -1.00, 0.29, 0.055), (0.20, -1.02, -0.10, 0.055), (0.12, -1.28, -0.10, 0.050)):
                clay.ball((s * x, y, z), (r, r, r), skin["face"], 6, 8)
    if light:
        return
    if "pearls" in skin:
        # จุดกลมแบนติดผิว เรียงห่างเท่ากันทั่วอก แบบผีเสื้อหนอนใบรัก
        many, dot, dye = skin["pearls"]
        for i in range(many):
            up, turn = 1 - 2 * (i + 0.5) / many, i * 2.39996
            flat_ = math.sqrt(1 - up * up)
            d = np.array((math.cos(turn) * flat_, math.sin(turn) * flat_, up))
            size = dot * (0.8 + 0.4 * rng.random())
            clay.ball(np.array((0, -0.08, 0.06)) + d * chest * 0.92, (size, size, size), dye, 6, 8)
    for _ in range(3600):
        d = any_dir(rng)
        # ขนด้านหน้าอกตั้งขึ้น ด้านหลังลู่ไปทางท้อง
        front = max(0.0, -d[1])
        way = d * (0.40 + 0.7 * front) + np.array((0, 1.0 - 0.75 * front, 0.0)) + rng.normal(size=3) * 0.12
        low, high = coat(skin, d)
        clay.hair(np.array((0, -0.08, 0.06)) + d * chest * 0.985, way, rng.uniform(0.10, 0.24) * fuzz, 0.0055, tuple(low), tuple(high * (0.6 + 0.9 * rng.random())), rng)
    for _ in range(600):
        d = any_dir(rng)
        if abs(d[0]) <= 0.72:
            clay.hair(np.array((0, -1.10, 0.05)) + d * np.array((0.26, 0.24, 0.24)), d * 0.6 + np.array((0, 0.5, 0.35)), rng.uniform(0.07, 0.15) * min(1.2, fuzz), 0.0045, tuple(fur), tuple(tip), rng)
    fleece = skin.get("fleece", False)
    for _ in range(2400 if fleece else 900):
        t, q = (rng.random() * 0.94 if fleece else rng.random() ** 1.6 * 0.55), rng.uniform(0, 2 * math.pi)
        r = girth(t) * 0.86
        p = (r * math.cos(q), 0.64 + long * t, 0.02 - 0.42 * t * t + r * 0.94 * math.sin(q))
        shade = tip if fleece else belt(skin, t, np.array([q]), 0.5)[0]
        clay.hair(p, (math.cos(q) * 0.7, 1.1, math.sin(q) * 0.7), rng.uniform(0.10, 0.20) * fuzz, 0.0055, tuple(shade * 0.6), tuple(shade * 1.3), rng)


def feelers(clay, skin):
    """หนวด ปาก และงวงม้วน"""
    light, long = clay.light, skin["feeler"]
    ink, leg, tip = np.array(skin["back"]), np.array(skin["leg"]), np.array(skin["tip"])
    wire = np.array(skin.get("wire", (0.014, 0.011, 0.010)))
    knob = np.array(skin.get("knob", wire))
    n = 6 if light else 52
    for s in (1, -1):
        t = np.linspace(0, 1, n)
        bend = skin["hook"] * step(0.72, 1.0, t)
        path = np.stack([s * (0.09 + long * 1.55 * t**1.12 + bend), -1.28 - long * (2.35 * t - 0.25 * t**3) + bend * 0.5, 0.22 + 0.75 * t - 0.35 * t**2 + bend * 0.6], 1)
        r = (0.030 if light else 0.018) - 0.005 * t + 0.036 * skin["club"] * np.exp(-(((t - 0.945) / 0.060) ** 2))
        r[-1] = 0.012
        ringed = np.array(skin.get("banded", wire * 2))
        paint = [tuple(ringed if k % 4 == 0 and not light and q < 0.86 else wire + (knob - wire) * step(0.86, 0.93, q)) for k, q in enumerate(t)]
        clay.tube(path, r, paint, 3 if light else 8)
        if not light:
            red = tuple(leg * 0.9)
            clay.tube([(s * 0.07, -1.28, -0.06), (s * 0.075, -1.42, 0.0), (s * 0.07, -1.52, 0.12), (s * 0.06, -1.55, 0.22)], [0.05, 0.06, 0.05, 0.012], [red, tuple(tip * 1.4), red, tuple(ink)], 8)
    if light:
        return
    a = np.linspace(0, 4.6 * math.pi, 70)
    r = 0.20 * (1 - a / a[-1] * 0.78)
    clay.tube(np.stack([np.zeros(70), -1.40 - r * np.sin(a), -0.24 + r * np.cos(a)], 1), np.linspace(0.024, 0.010, 70), [(0.05, 0.035, 0.03)] * 70, 7)


def legs(clay, skin, walks, tucked):
    """walks คือจำนวนขาที่ใช้ยืน วงศ์ขาหน้าพู่มีสี่ คู่หน้าหดเป็นพู่เล็กแนบอก"""
    light, leg, k = clay.light, np.array(skin["leg"]), skin["legs"]
    wide, low = 0.24 * skin["chest"], -0.32 * skin["chest"]
    pairs = [(-0.10, 1.10, -0.70), (0.30, 1.15, 0.85)] if walks == 4 else [(-0.52, 1.00, -0.85), (-0.10, 1.25, 0.10), (0.30, 1.15, 1.05)]
    for s in (1, -1):
        for i, (y, out, back) in enumerate(pairs):
            if tucked:
                # พับแนบใต้อก ชี้ไปทางท้อง
                under = low - 0.10 - 0.03 * i
                joints = [(s * wide * 0.8, y, low), (s * (wide + 0.10), y - 0.28 * k, under - 0.06), (s * (wide + 0.06), y + 0.45 * k, under - 0.05), (s * wide * 0.7, y + 0.95 * k, under + 0.02)]
            else:
                joints = [(s * wide, y, low), (s * (wide + out * 0.48 * k), y + back * 0.38 * k, low - 0.14), (s * (wide + out * 0.80 * k), y + back * 0.78 * k, low - 0.80 * k), (s * (wide + out * k), y + back * 1.05 * k, low - 0.92 * k)]
            if light:
                clay.tube(joints, [0.055, 0.045, 0.03, 0.02], [tuple(leg)] * 4, 3)
                continue
            pts = curve(joints, 7)
            q = np.linspace(0, 1, len(pts))
            clay.tube(pts, 0.052 - 0.034 * q + 0.012 * np.exp(-(((q - 0.33) / 0.05) ** 2)), [tuple(leg * (0.55 + 0.6 * v)) for v in q], 7)
        if walks == 4 and not light:
            brush = [(s * 0.17, -0.62, -0.24), (s * 0.23, -0.92, -0.34), (s * 0.21, -1.02, -0.24), (s * 0.18, -0.86, -0.18)]
            clay.tube(brush, [0.045, 0.050, 0.045, 0.02], [tuple(np.array(skin["fur"]) * 1.3)] * 4, 7)
