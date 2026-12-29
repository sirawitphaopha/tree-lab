"""ตรวจขอบปีกทุกชนิด ขอบที่ซิกแซกเข้าออกถี่ ๆ แปลว่าปีกแตกเป็นซี่
ปีกหลังที่ต้องกดลงลึกแปลว่าทรงปีกหน้าผิด มุมปีกหลังจะห้อยใต้ท้องตอนบิน รันใน Blender

blender -b --factory-startup -P tools/rims.py
"""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import numpy as np

from kinds import KINDS, wings_of
from sculpt import drop

bad = 0
for name in KINDS:
    fore, hind = wings_of(name)
    if (deep := drop(hind, fore)) > 0.5:
        bad += 1
        print("ผิด", name, "ปีกหลังถูกกดลง %.2f ดูจุดแรกของ fore ว่าเลยโคนปีกเข้าไปในตัวไหม" % deep)
    for part, w in zip(("ปีกหน้า", "ปีกหลัง"), (fore, hind)):
        r = w.rim(np.linspace(w.low, w.high, 4000))
        step = np.diff(r)
        jump = np.sign(step[np.abs(step) > 0.02 * r.max()])
        saw = int((jump[1:] != jump[:-1]).sum())
        # หางติ่งหนึ่งหางกระโดดออกแล้วกลับเข้า สลับได้ครั้งเดียว เกินกว่านั้นคือซี่
        if saw > 1:
            bad += 1
            print("ผิด", name, part, "ขอบกระโดดสลับ", saw, "ครั้ง")
print("ตรวจขอบปีก", len(KINDS) * 2, "ข้าง ผิด", bad)
sys.exit(bad > 0)
