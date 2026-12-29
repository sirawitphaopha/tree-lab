"""วาด ปั้น และส่งออกแบบไม่เปิดหน้าต่าง  blender -b --factory-startup -P make.py -- โฟลเดอร์พัก โฟลเดอร์ผล ชื่อ..."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import painting
import sculpt

rest, out, *names = sys.argv[sys.argv.index("--") + 1 :]
for name in names:
    painting.paint(name, rest)
    for light in (False, True):
        scene = sculpt.build(name, rest, light)
        faces = sum(sum(len(p.vertices) - 2 for p in o.data.polygons) for o in scene.objects)
        size = sculpt.export(name, os.path.join(out, f"butterfly-{name}{'-light' if light else ''}.glb"), light)
        print("เสร็จ", name, "ตัวเบา" if light else "ตัวเต็ม", faces, "สามเหลี่ยม", size // 1024, "KB")
