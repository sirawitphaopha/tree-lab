"""ประกอบทรงใหม่จากแผ่นลายเดิม ใช้ตอนแก้เฉพาะ sculpt.py bodies.py torso.py ตัวละราว 8 วินาที

blender -b --factory-startup -P tools/remesh.py -- โฟลเดอร์พัก โฟลเดอร์ผล ชื่อ...

แก้ลายหรือขอบปีก ใช้ make.py เพราะแผ่นลายต้องวาดใหม่ · โฟลเดอร์พักต้องมีแผ่นลาย <ชื่อ>.png กับ <ชื่อ>-light.png จาก make.py
"""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sculpt

rest, out, *names = sys.argv[sys.argv.index("--") + 1 :]
for name in names:
    for light in (False, True):
        sculpt.build(name, rest, light)
        sculpt.export(name, os.path.join(out, f"butterfly-{name}{'-light' if light else ''}.glb"), light)
    print("เสร็จ", name, flush=True)
