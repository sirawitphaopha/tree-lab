"""วางภาพถ่ายตัวจริงเทียบกับลายที่วาด บนเส้นตารางเดียวกัน ช่องละหนึ่งหน่วย

blender -b --factory-startup -P tools/compare.py -- ชื่อ top|under ภาพ ส่วน หน้าx หน้าy หน้าหมุน หลังx หลังy หลังหมุน ด้าน ผล.png [fore|hind]

ส่วน คือหนึ่งจุดภาพเป็นกี่หน่วย · หน้าx หน้าy คือโคนปีกหน้าในภาพ · หมุนเป็นองศา ทวนเข็มเป็นบวก
ด้าน 1 คือปีกอยู่ทางขวาของภาพ -1 คือทางซ้าย · ชื่อที่ยังไม่มีใน KINDS จะได้แต่ภาพกับเส้นตาราง ใช้ตอนเริ่มลอก
"""
import math
import os
import sys

import bpy
import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import painting
from kinds import KINDS
from wings import FORE_ROOT, HIND_ROOT

SIZE, CELL = 800, 100
a = sys.argv[sys.argv.index("--") + 1 :]
name, face, src = a[:3]
scale, fx, fy, fore_turn, hx, hy, hind_turn, side = map(float, a[3:11])
out, only = os.path.abspath(a[11]), a[12] if len(a) > 12 else ""


def load(path):
    im = bpy.data.images.load(os.path.abspath(path))
    w, h = im.size
    p = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(p)
    return p.reshape(h, w, 4)[::-1, :, :3]


def grid(q, top):
    """เส้นตาราง สีม่วงทุกห้าช่อง"""
    for k in range(-8, 9):
        ink = np.array((1, 0, 1) if k % 5 == 0 else (0, 1, 1))
        for at, line in ((k * CELL, "x"), (round((top - k) * CELL), "y")):
            if line == "x" and 0 <= at < q.shape[1]:
                q[:, at] = q[:, at] * 0.55 + ink * 0.45
            if line == "y" and 0 <= at < q.shape[0]:
                q[at] = q[at] * 0.55 + ink * 0.45


p = load(src)
h, w = p.shape[:2]
drawn = name in KINDS
if drawn:
    whole, fields = painting.sheet(name, SIZE)
    whole = painting.srgb(whole[..., :3])
row, rows = (0 if face == "top" else 1), []
# ช่องปีกหน้าเริ่มที่ y 6.4 ช่องปีกหลังเริ่มที่ y 1.4 เลขชุดนี้ใช้คู่กับ trace.py
for col, (ox, oy, turn, root, top, low) in enumerate(((fx, fy, fore_turn, FORE_ROOT, 6.4, -1.0), (hx, hy, hind_turn, HIND_ROOT, 1.4, -7.4))):
    if only and only != ("fore", "hind")[col]:
        continue
    x, y = np.meshgrid(np.arange(0, 8.2, 1 / CELL), np.arange(top, low, -1 / CELL))
    dx, dy = x - root[0], y - root[1]
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    i, j = (oy - (dy * c - dx * s) / scale).astype(int), (ox + side * (dx * c + dy * s) / scale).astype(int)
    inside = (i >= 0) & (i < h) & (j >= 0) & (j < w)
    panels = [np.where(inside[..., None], p[np.clip(i, 0, h - 1), np.clip(j, 0, w - 1)], 0.3)]
    if drawn:
        wing = fields[col].w
        angle, far = np.arctan2(dy, dx), np.hypot(dx, dy)
        between, rim = (angle > wing.low) & (angle < wing.high), wing.rim(np.clip(angle, wing.low, wing.high))
        u, v = wing.uv(x, y)
        dye = whole[row * SIZE + np.clip(((1 - v) * SIZE).astype(int), 0, SIZE - 1), col * SIZE + np.clip((u * SIZE).astype(int), 0, SIZE - 1)]
        # เส้นแดงคือขอบปีกที่วาดไว้ ต้องทับขอบปีกในภาพ
        panels[0][(np.abs(far - rim) < 0.018) & between] = (1, 0, 0.2)
        panels.append(np.where((between & (far < rim))[..., None], dye, 0.12))
    for q in panels:
        grid(q, top)
    rows.append(np.hstack(panels))
painting.save(np.vstack(rows).astype(np.float32), out)
print("ได้", out)
