"""รายชื่อผีเสื้อทุกชนิด ทรงกับลายดูตามภาพถ่ายตัวจริงทั้งบนและใต้ปีก วาดเองทั้งหมด ไม่ได้ใช้ภาพถ่ายเป็นลาย

ลายกับทรงปีกแยกไฟล์ตามชนิดหรือวงศ์ ความหมายของแต่ละช่องอยู่ HOWTO.md ขั้นที่ 4 ตัวอยู่ bodies
walks คือจำนวนขาที่ใช้ยืน
"""
import blues
import brushfoots
import emperors
import longwings
import machaon
import mormons
import pansies
import malachite
import kite
import morpho
import peacock
import viceroy
import eighty
import owl
import jezebel
import clipper
import glasswing
import birdwing
import swallowtails
import tigers
import whites
from bodies import BODIES
from wings import Wing

KINDS = {**brushfoots.KINDS, **longwings.KINDS, **swallowtails.KINDS, **whites.KINDS, **blues.KINDS, **pansies.KINDS, **tigers.KINDS, **mormons.KINDS, **machaon.KINDS, **emperors.KINDS, **birdwing.KINDS, **glasswing.KINDS, **clipper.KINDS, **jezebel.KINDS, **owl.KINDS, **eighty.KINDS, **viceroy.KINDS, **peacock.KINDS, **morpho.KINDS, **kite.KINDS, **malachite.KINDS}
for name, kind in KINDS.items():
    kind["body"] = BODIES[name]


def wings_of(name):
    k = KINDS[name]
    return [Wing(k[part], part == "hind", k["scallop"][i], k["outer"][i]) for i, part in enumerate(("fore", "hind"))]
