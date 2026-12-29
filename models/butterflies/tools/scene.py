"""ใส่หรือแทนฉากของบางชนิดในไฟล์ butterflies.blend แล้วบันทึกเป็นไฟล์ใหม่ ฉากของชนิดอื่นไม่แตะ

blender -b butterflies.blend -P tools/scene.py -- โฟลเดอร์พัก ผล.blend ชื่อ...

ฉากที่แทนจะสร้างใหม่จากสูตร ของที่แก้มือไว้ในฉากนั้นหาย ถามเจ้าของงานก่อน
"""
import math
import os
import sys

import bpy
import mathutils

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sculpt

rest, out, *names = sys.argv[sys.argv.index("--") + 1 :]
ours = {sculpt.scene_name(n) for n in names}
before = {s.name: len(s.objects) for s in bpy.data.scenes if s.name not in ours}
for n in names:
    s = sculpt.build(n, rest)
    for o in s.objects:
        part = o.get("part", "body")
        if part[:4] in ("fore", "hind"):
            o.rotation_euler = (0, (-1 if part.endswith("L") else 1) * math.radians(14 if "fore" in part else 10), 0)
        if part == "legs-up":
            o.hide_viewport = o.hide_render = True
    lens = bpy.data.cameras.new(f"กล้อง {n}")
    lens.lens = 60
    cam = bpy.data.objects.new(f"กล้อง {n}", lens)
    cam.location = (8, -16, 14)
    cam.rotation_euler = (mathutils.Vector((0, -0.3, 0.3)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    lamp = bpy.data.lights.new(f"แดด {n}", "SUN")
    lamp.energy = 3.4
    sun = bpy.data.objects.new(f"แดด {n}", lamp)
    sun.rotation_euler = (math.radians(35), math.radians(20), 0)
    for o in (cam, sun):
        s.collection.objects.link(o)
    s.camera = cam
bpy.ops.outliner.orphans_purge(do_recursive=True)
print("ฉากอื่นครบ", all(len(bpy.data.scenes[k].objects) == v for k, v in before.items()), "รวม", len(bpy.data.scenes), "ฉาก")
bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(out), compress=True)
