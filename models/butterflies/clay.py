"""ดินปั้น กองจุดกับหน้าที่ยังไม่ขึ้นกับ Blender"""
import math

import numpy as np


class Clay:
    """กองจุดกับหน้า พร้อมสีและพิกัดลาย"""

    def __init__(self, light=False):
        self.v, self.f, self.c, self.uv, self.light = [], [], [], [], light

    def grid(self, points, colors, loop=True, flip=False):
        """ผืนตาราง แถวละวง"""
        base, rows, cols = len(self.v), len(points), len(points[0])
        for row, tint in zip(points, colors):
            for k, p in enumerate(row):
                self.v.append(tuple(p))
                self.c.append(tuple(tint[k]) if np.ndim(tint) > 1 else tuple(tint))
        for i in range(rows - 1):
            for j in range(cols if loop else cols - 1):
                a, b = base + i * cols + j, base + i * cols + (j + 1) % cols
                q = (a, b, b + cols, a + cols)
                self.f.append(q[::-1] if flip else q)

    def tube(self, path, radii, colors, sides=8):
        path = np.array(path, float)
        tangent = np.gradient(path, axis=0)
        tangent /= np.linalg.norm(tangent, axis=1)[:, None] + 1e-9
        side = np.cross(tangent[0], (0, 0, 1) if abs(tangent[0][2]) < 0.9 else (1, 0, 0))
        rings, a = [], np.linspace(0, 2 * math.pi, sides, endpoint=False)
        for p, t, r in zip(path, tangent, radii):
            side = side - t * np.dot(side, t)
            side /= np.linalg.norm(side) + 1e-9
            rings.append(p + r * (np.cos(a)[:, None] * side + np.sin(a)[:, None] * np.cross(side, t)))
        self.grid(rings, colors)

    def ball(self, at, size, color, rows=12, cols=18):
        """ทรงไข่ color เป็นสีเดียว หรือฟังก์ชันรับทิศแล้วคืนสี"""
        if self.light:
            rows, cols = max(3, rows * 3 // 7), max(5, cols // 3)
        rings, tints, a = [], [], np.linspace(0, 2 * math.pi, cols, endpoint=False)
        for i in range(rows + 1):
            b = math.pi * i / rows
            d = np.stack([np.sin(b) * np.cos(a), np.full(cols, -np.cos(b)), np.sin(b) * np.sin(a)], 1)
            rings.append(np.array(at) + d * np.array(size))
            tints.append([tuple(color(k)) for k in d] if callable(color) else color)
        self.grid(rings, tints)

    def hair(self, root, direction, long, wide, low, high, rng):
        """ขนเส้นหนึ่ง สามเหลี่ยมเรียวสองหน้า"""
        d = np.array(direction, float)
        d /= np.linalg.norm(d)
        s = np.cross(d, rng.normal(size=3))
        s /= np.linalg.norm(s) + 1e-9
        root, base = np.array(root), len(self.v)
        self.v += [tuple(root - s * wide), tuple(root + s * wide), tuple(root + d * long + np.array([0, 0.25, -0.1]) * long)]
        self.c += [low, low, high]
        self.f += [(base, base + 1, base + 2), (base + 2, base + 1, base)]


def any_dir(rng):
    d = rng.normal(size=3)
    return d / np.linalg.norm(d)
