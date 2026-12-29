"""พู่กันที่หลายชนิดใช้ร่วมกัน ขอบทุกแบบแตกเป็นเกล็ด ไม่เรียบเหมือนระบายสี"""
import numpy as np

from wings import mix, step


def rough(f):
    """ความขรุขระของขอบ ค่า -0.5 ถึง 0.5"""
    return 0.5 * (f.streak - 0.5) + 0.5 * (f.fine - 0.5)


def cells(f, c, color, shapes, soft=0.035, torn=0.10):
    """ช่องสีที่ลอกตามภาพถ่าย"""
    grain = f.rng.random((f.n, f.n)) - 0.5
    for points in shapes:
        c = mix(c, color, step(-soft, soft, f.depth(points) + torn * (0.5 * rough(f) + 0.5 * grain)))
    return c


def halo(f, c, color, shapes, wide, much=1.0):
    """เงาสีเข้มล้อมช่องสี วาดก่อนช่องสี"""
    for points in shapes:
        c = mix(c, color, step(-wide, -wide * 0.3, f.depth(points) + 0.12 * rough(f)) * much)
    return c


def lines(f, c, color, paths, torn=0.05):
    """เส้นหนาบางไม่เท่ากัน paths คือ (แนวเส้น, ความหนา)"""
    for path, wide in paths:
        c = mix(c, color, step(wide * 0.68, wide * 0.32, f.lines([path]) + torn * rough(f)))
    return c


def spray(f, c, color, x, y, r, grain, long=1.0, turn=0.0, much=0.9):
    """แต้มที่ขอบพ่นเป็นละออง"""
    return mix(c, color, step(1.30, 0.55, f.far(x, y, long, turn) / r + much * (grain - 0.5)))


def rings(f, c, x, y, r, bands, long=1.0, turn=0.0):
    """วงซ้อนจากนอกเข้าใน bands คือ (รัศมีเทียบ r, สี)"""
    d = f.far(x, y, long, turn) / r + 0.05 * rough(f)
    for size, color in bands:
        c = mix(c, color, step(size + 0.04, size - 0.04, d))
    return c
