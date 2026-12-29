"""ต่อภาพสี่มุมจาก shoot.js เป็นภาพเดียวต่อตัว กางบนปีก กางใต้ปีก หุบ บิน แล้วเก็บเป็น .webp

blender -b --factory-startup -P tools/sheet.py -- โฟลเดอร์ภาพ โฟลเดอร์ผล ชื่อ...
"""
import os
import sys

import bpy
import numpy as np

src, out, *names = sys.argv[sys.argv.index("--") + 1 :]
os.makedirs(out, exist_ok=True)
look = bpy.context.scene.render.image_settings
look.file_format, look.quality = "WEBP", 92
bpy.context.scene.view_settings.view_transform = "Standard"


def load(path):
    im = bpy.data.images.load(os.path.abspath(path))
    w, h = im.size
    p = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(p)
    bpy.data.images.remove(im)
    return p.reshape(h, w, 4)


for name in names:
    four = [load(os.path.join(src, f"{name}-{i}.png")) for i in (1, 2, 3, 4)]
    # ทุกมุมใช้ความสูงเท่ากัน เท่ากับมุมที่ตัวสูงสุดบวกขอบ
    spans = []
    for p in four:
        y = np.where(np.abs(p[..., :3] - p[0, 0, :3]).sum(2).max(1) > 0.08)[0]
        spans.append((int(y[0]), int(y[-1])))
    side = four[0].shape[0]
    high, strip = min(side, max(b - a for a, b in spans) + 60), []
    for p, (a, b) in zip(four, spans):
        t = int(np.clip((a + b) // 2 - high // 2, 0, side - high))
        strip.append(p[t : t + high])
    sheet = np.hstack(strip)
    im = bpy.data.images.new(name, sheet.shape[1], sheet.shape[0])
    im.pixels.foreach_set(sheet.ravel())
    path = os.path.abspath(os.path.join(out, f"{name}.webp"))
    im.save_render(path)
    bpy.data.images.remove(im)
    print("เสร็จ", name, os.path.getsize(path) // 1024, "KB")
