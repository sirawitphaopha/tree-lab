"""วาดลายปีกของชนิดหนึ่งเป็นแผ่นเดียว บนซ้าย ปีกหน้าด้านบน บนขวา ปีกหลังด้านบน แถวล่างคือใต้ปีก"""
import os

import numpy as np

from kinds import KINDS, wings_of
from wings import Field


def screen(image):
    """แปลงเฉพาะสี ความทึบคงเดิม"""
    return np.dstack([srgb(image[..., :3]), image[..., 3:]])


def srgb(c):
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(np.maximum(c, 1e-6), 1 / 2.4) - 0.055)


def sheet(name, size):
    """สามช่องแรกคือสี ช่องที่สี่คือความทึบ ปีกแก้วเท่านั้นที่ไม่เต็มหนึ่ง"""
    fields = [Field(w, size, np.random.default_rng(7 + i)) for i, w in enumerate(wings_of(name))]
    rows = []
    for top in (True, False):
        side = []
        for f in fields:
            c = KINDS[name]["paint"](f, top)
            c = f.mosaic(c)
            grain = 0.95 + 0.12 * (f.fine - 0.5) + 0.10 * (f.rng.random((size, size)) - 0.5)
            solid = KINDS[name].get("solid")
            solid = solid(f, top) if solid else np.ones((size, size), np.float32)
            side.append(np.dstack([np.clip(c * grain[..., None], 0, 1), solid]).astype(np.float32))
        rows.append(np.hstack(side))
    return np.vstack(rows), fields


def save(image, path):
    import bpy

    h, w, depth = image.shape
    if depth == 3:
        image = np.dstack([image, np.ones((h, w), np.float32)])
    img = bpy.data.images.new(os.path.basename(path), w, h, alpha=bool(image[..., 3].min() < 1))
    img.pixels.foreach_set(image[::-1].astype(np.float32).ravel())
    img.filepath_raw, img.file_format = path, "PNG"
    img.save()
    bpy.data.images.remove(img)


def paint(name, folder, size=1536):
    # แผ่นเล็กกว่านี้เกล็ดเหลือไม่ถึงสามจุดภาพ มองไม่ออกว่าเป็นเกล็ด
    whole, _ = sheet(name, size)
    save(screen(whole), os.path.join(folder, f"{name}.png"))
    # ตัวเบาใช้แผ่นย่อสี่เท่า เฉลี่ยสีจริงก่อนแปลงเป็นสีจอ
    k = size // 256
    small = whole.reshape(whole.shape[0] // k, k, whole.shape[1] // k, k, 4)
    solid = small[..., 3:]
    small = small.mean((1, 3)) if solid.min() == 1 else np.dstack([(small[..., :3] * solid).sum((1, 3)) / solid.sum((1, 3)), solid.mean((1, 3))])
    save(screen(small), os.path.join(folder, f"{name}-light.png"))


def flat(name, size=300):
    """ภาพกางปีกแบนไว้ดูลายเร็ว ๆ ซ้ายบนปีก ขวาใต้ปีก"""
    whole, fields = sheet(name, size)
    n = 460
    px, py = np.meshgrid(np.linspace(-9.0, 9.0, n * 2), np.linspace(6.6, -7.4, int(n * 2 * 14 / 18)))
    pages = []
    for row in (0, 1):
        page = np.full((*px.shape, 3), 0.035, np.float32)
        for col in (1, 0):
            w = fields[col].w
            x = np.abs(px)
            dx, dy = x - w.root[0], py - w.root[1]
            a = np.arctan2(dy, dx)
            on = (a > w.low) & (a < w.high) & (np.hypot(dx, dy) < w.rim(np.clip(a, w.low, w.high)))
            u, v = w.uv(x, py)
            i, j = np.clip(((1 - v) * size).astype(int), 0, size - 1), np.clip((u * size).astype(int), 0, size - 1)
            dye = whole[row * size + i, col * size + j]
            page = np.where(on[..., None], page + (dye[..., :3] - page) * dye[..., 3:], page)
        pages.append(page)
    return srgb(np.hstack(pages))
