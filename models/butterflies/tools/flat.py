"""ภาพกางปีกแบนไว้ดูลายเร็ว ๆ ก่อนปั้นจริง ตัวละแถว ซ้ายบนปีก ขวาใต้ปีก

blender -b --factory-startup -P tools/flat.py -- ผล.png ชื่อ...
"""
import os
import sys

import numpy as np

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import painting

out, *names = sys.argv[sys.argv.index("--") + 1 :]
painting.save(np.vstack([painting.flat(n, 640) for n in names]).astype(np.float32), os.path.abspath(out))
print("ได้", out)
