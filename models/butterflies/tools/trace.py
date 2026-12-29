"""แปลงจุดที่อ่านจากภาพของ compare.py เป็นพิกัดปีก แล้วเอาไปแปะในไฟล์ลาย

ใน compare.py ช่องหนึ่งกว้าง 100 จุด อ่านเลขจากภาพตรง ๆ เช่น จุดที่กว้าง 315 สูง 500 พิมพ์ว่า 315,500
ปีกหน้าอยู่ครึ่งบนของภาพ ปีกหลังอยู่ครึ่งล่าง นับความสูงต่อจากครึ่งบนไปเลย ไม่ต้องลบ

python -X utf8
>>> from trace import fore, hind, shapes, marks
>>> fore("315,500 320,475 355,465")          ช่องสีหนึ่งช่อง หรือขอบปีก
>>> hind("280,887 390,885", turn=20)         ภาพหุบปีก ปีกหลังต้องหมุนกลับมาอยู่ท่ากาง
>>> shapes(fore, "315,500 320,475\n380,535 420,540")   หลายช่อง บรรทัดละช่อง
>>> marks(fore, "648,148,0.17,1.3,-25")      จุด (กว้าง, สูง, ขนาด, ยืด, มุม)
"""
import math

FORE_ROOT, HIND_ROOT = (0.42, 0.55), (0.36, -0.15)


def _points(text, top, root, turn, size):
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    for pair in text.split():
        a, b = map(float, pair.split(",")[:2])
        x, y = a / 100 - root[0], top - b / 100 - root[1]
        yield root[0] + size * (x * c - y * s), root[1] + size * (x * s + y * c)


def _text(points):
    return "[" + ", ".join(f"({x:.2f}, {y:.2f})" for x, y in points) + "]"


def fore(text, turn=0, size=1.0):
    return _text(_points(text, 6.4, FORE_ROOT, turn, size))


def hind(text, turn=0, size=1.0):
    return _text(_points(text, 8.8, HIND_ROOT, turn, size))


def shapes(wing, text, **how):
    return "[\n" + "\n".join(f"    {wing(line, **how)}," for line in text.strip().splitlines()) + "\n]"


def marks(wing, text, **how):
    out = []
    for item in text.split():
        x, y, size, *rest = item.split(",")
        long, turn = [*rest, "1.1", "0"][:2] if len(rest) != 1 else (rest[0], "0")
        out.append(f"({wing(f'{x},{y}', **how)[2:-2]}, {size}, {long}, {turn})")
    return "[" + ", ".join(out) + "]"
