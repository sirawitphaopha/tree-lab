"""ต่อภาพหลายตัวเป็นแผ่นเดียวไว้ส่งดู ตัวละแถว กางบนปีก กางใต้ปีก หุบ บิน แผ่นละสามตัวอ่านสบายสุด

blender -b --factory-startup -P tools/trio.py -- โฟลเดอร์ภาพ ผล.png ชื่อ ชื่อ ชื่อ
"""
import os
import sys

import bpy
import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import painting

SIDE = 620
src, out, *names = sys.argv[sys.argv.index("--") + 1 :]


def load(path):
    im = bpy.data.images.load(os.path.abspath(path))
    w, h = im.size
    p = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(p)
    at = (np.arange(SIDE) * w / SIDE).astype(int)
    p = p.reshape(h, w, 4)[::-1, :, :3][at][:, at]
    return p, np.where(np.abs(p - p[0, 0]).sum(2).max(1) > 0.08)[0]


rows = []
for name in names:
    four = [load(os.path.join(src, f"{name}-{i}.png")) for i in (1, 2, 3, 4)]
    # สูงพอสำหรับท่าที่สูงสุดของตัวนั้น หางยาวไม่โดนตัด
    high, line = min(SIDE, max(y[-1] - y[0] for _, y in four) + 40), []
    for p, y in four:
        top = int(np.clip((y[0] + y[-1]) // 2 - high // 2, 0, SIDE - high))
        line.append(p[top : top + high])
    rows.append(np.hstack(line))
painting.save(np.vstack(rows), os.path.abspath(out))
print("เสร็จ", out)
