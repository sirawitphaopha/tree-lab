"""ทรงปีกกับเครื่องมือวาดลาย หนึ่งหน่วยคือหนึ่งเซนติเมตร x ออกข้าง y ไปทางหัว"""
import math

import numpy as np


def curve(points, n):
    """เส้นโค้งเรียบผ่านทุกจุด ปลายเปิด"""
    p = np.array([points[0], *points, points[-1]], float)
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1], p[i], p[i + 1], p[i + 2]
        t = np.linspace(0, 1, n, endpoint=False)[:, None]
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return np.vstack([*out, p[-2]])


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (np.asarray(b, np.float32) - a) * np.asarray(t, np.float32)[..., None]


def near(px, py, line):
    """ระยะจากทุกจุดภาพถึงเส้น"""
    best = np.full(np.shape(px), 1e9, np.float32)
    for (ax, ay), (bx, by) in zip(line[:-1], line[1:]):
        dx, dy = bx - ax, by - ay
        t = np.clip(((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1)
        best = np.minimum(best, np.hypot(px - ax - t * dx, py - ay - t * dy))
    return best


def noise(n, cells, rng):
    """จุดสุ่มที่ไล่กันเรียบ หมุนกับบิดแนวไว้ ไม่งั้นเห็นเป็นตารางสี่เหลี่ยมบนปีกดำ"""
    size = cells + 2
    g = rng.random((size, size))
    v, u = np.meshgrid(np.linspace(0, cells, n, endpoint=False), np.linspace(0, cells, n, endpoint=False), indexing="ij")
    y, x = 0.829 * v + 0.559 * u, 0.829 * u - 0.559 * v
    y, x = y + 0.42 * np.sin(1.9 * x + 1.3) + 0.24 * np.sin(3.7 * x - 2.1 * y), x + 0.42 * np.sin(2.1 * y + 0.4) + 0.24 * np.sin(3.3 * y + 2.3 * x)
    i, j = np.floor(y).astype(int), np.floor(x).astype(int)
    f, h = y - i, x - j
    f, h = f * f * (3 - 2 * f), h * h * (3 - 2 * h)
    a, b, c, d = i % size, (i + 1) % size, j % size, (j + 1) % size
    return ((g[a, c] * (1 - f) + g[b, c] * f) * (1 - h) + (g[a, d] * (1 - f) + g[b, d] * f) * h).astype(np.float32)


FORE_ROOT, HIND_ROOT = (0.42, 0.55), (0.36, -0.15)
# จุดหมุนของปีกห่างจากกลางตัวเท่านี้
HINGE = 0.26


class Wing:
    """ปีกหนึ่งข้าง บอกตำแหน่งด้วยมุมรอบโคนปีกกับระยะ 0 ที่โคนถึง 1 ที่ขอบ จุดบนขอบไล่จากขอบหน้าไปขอบหลัง"""

    def __init__(self, edge, hind, scallop, outer):
        self.root, self.hind, self.scallop = np.array(HIND_ROOT if hind else FORE_ROOT), hind, scallop
        self.lanes = 9 if hind else 10
        rim = curve(edge, 40) - self.root
        # ขอบนอกตั้งแต่จุดที่ outer[0] ถึง outer[1] แถบขอบวัดระยะจากเส้นนี้
        self.outer = rim[outer[0] * 40 : outer[1] * 40 + 1 : 10] + self.root
        angle, reach = np.arctan2(rim[:, 1], rim[:, 0]), np.hypot(rim[:, 0], rim[:, 1])
        # หนึ่งมุมมีได้ระยะเดียว ขอบที่วกกลับ (ข้างหางติ่ง จุดแรกชิดโคน) ต้องรีดให้มุมไล่ทางเดียว ไม่งั้นปีกแตกเป็นซี่
        keep = slice(int(np.argmax(angle)), int(np.argmin(angle)) + 1)
        self.angle, self.reach = np.minimum.accumulate(angle[keep])[::-1], reach[keep][::-1]
        self.low, self.high = self.angle[0], self.angle[-1]
        lo = np.minimum(rim.min(0) + self.root, self.root) - 0.15
        hi = np.maximum(rim.max(0) + self.root, self.root) + 0.15
        self.span = float(max(hi - lo))
        self.corner = lo - (self.span - (hi - lo)) / 2
        self.ribs = self.make_ribs()

    def along(self, a):
        return (a - self.low) / (self.high - self.low)

    def rim(self, a):
        """ระยะจากโคนถึงขอบ ขอบหยักตามช่องระหว่างเส้นปีก"""
        t = self.along(a)
        outer = np.clip(np.minimum(t, 1 - t) * 6, 0, 1)
        return np.interp(a, self.angle, self.reach) * (1 - self.scallop * outer * np.sin((t - 0.012) / 0.976 * math.pi * self.lanes) ** 2)

    def make_ribs(self):
        """เส้นปีกแบบผีเสื้อจริง ก้านบนกับก้านล่างล้อมช่องกลางปีก แขนงแตกจากก้านล่างทีละเส้นและจากปลายช่อง เส้นสุดท้ายปิดช่อง"""
        n, wide, ribs = self.lanes, self.high - self.low, []
        low_, high_ = (0.34, 0.74) if self.hind else (0.36, 0.84)
        end = 0.50 if self.hind else 0.56

        def at(t, u):
            a = self.low + wide * t
            return self.root + np.array([math.cos(a), math.sin(a)]) * self.rim(a) * u

        # ก้านล่างกับก้านบน โค้งออกจากโคนไปถึงมุมช่อง
        lower = lambda u: at(low_ + 0.10 * (1 - u / end), u)
        upper = lambda u: at(high_ - 0.10 * (1 - u / end), u)
        bow = (self.root - (lower(end) + upper(end)) / 2) * 0.10

        def branch(a, t, split, k):
            """ออกจากก้านแล้วค่อย ๆ โค้งเข้าหาแนวมุม t"""
            s = float(step(0.0, 0.75, k))
            return a * (1 - s) + at(t, split + (1 - split) * k) * s

        for i in range(n + 1):
            t = 0.012 + 0.976 * i / n
            if t < low_ - 0.16:
                pts = [at(low_ * 0.55 + (t - low_ * 0.55) * float(step(0.0, 0.55, u)), u) for u in np.linspace(0.02, 1, 14)]
            elif t < low_ + 0.06:
                # แขนงจากก้านล่าง ยิ่งใกล้ขอบหลังยิ่งแตกเร็ว
                split = end * (0.52 + 0.40 * (t - low_ + 0.16) / 0.22)
                a = lower(split)
                pts = [lower(u) for u in np.linspace(0.02, split, 7)] + [branch(a, t, split, k) for k in np.linspace(0.08, 1, 10)]
            elif t < high_ + 0.02:
                # แขนงจากปลายช่อง
                k0 = np.clip((t - low_) / (high_ - low_), 0, 1)
                a, b = lower(end) * (1 - k0) + upper(end) * k0 + bow * math.sin(k0 * math.pi), at(t, 1.0)
                pts = [a + (b - a) * k for k in np.linspace(0, 1, 9)]
            else:
                split = end * (0.92 - 0.9 * (t - high_))
                a = upper(split)
                pts = [upper(u) for u in np.linspace(0.02, split, 7)] + [branch(a, t, split, k) for k in np.linspace(0.08, 1, 10)]
            ribs.append(np.array(pts))
        ribs.append(np.array([lower(u) for u in np.linspace(0.02, end, 9)]))
        ribs.append(np.array([upper(u) for u in np.linspace(0.02, end, 9)]))
        k = np.linspace(0, 1, 9)[:, None]
        ribs.append(lower(end) * (1 - k) + upper(end) * k + bow * np.sin(k * math.pi))
        return ribs

    def uv(self, x, y):
        return (x - self.corner[0]) / self.span, (y - self.corner[1]) / self.span

    def columns(self, count):
        """มุมที่จะวางแนวตาข่าย เลือกจุดที่ขอบหักมากก่อน หางติ่งกับรอยหยักจึงไม่หายแม้ใช้จุดน้อย"""
        a = np.linspace(self.low, self.high, 900)
        p = np.stack([np.cos(a), np.sin(a)], 1) * self.rim(a)[:, None]
        kept = [0, 899]
        while len(kept) < count:
            best = (0.0, None)
            for i, j in zip(kept[:-1], kept[1:]):
                if j - i < 2:
                    continue
                q, d = p[i + 1 : j] - p[i], p[j] - p[i]
                off = np.abs(q[:, 0] * d[1] - q[:, 1] * d[0]) / (np.hypot(*d) + 1e-9) + 1e-3 * (j - i)
                k = int(np.argmax(off))
                best = max(best, (float(off[k]), i + 1 + k), key=lambda v: v[0])
            kept = sorted([*kept, best[1]])
        return a[kept]


class Field:
    """ทุกอย่างที่ลายต้องรู้ของจุดภาพทุกจุดบนปีกข้างหนึ่ง"""

    def __init__(self, w, n, rng):
        self.w, self.n, self.hind, self.lanes, self.rng = w, n, w.hind, w.lanes, rng
        v, u = np.meshgrid(1 - (np.arange(n) + 0.5) / n, (np.arange(n) + 0.5) / n, indexing="ij")
        self.x, self.y = (u * w.span + w.corner[0]).astype(np.float32), (v * w.span + w.corner[1]).astype(np.float32)
        dx, dy = self.x - w.root[0], self.y - w.root[1]
        a = np.clip(np.arctan2(dy, dx), w.low, w.high)
        self.out = np.hypot(dx, dy) / w.rim(a)
        # t 0 คือขอบหลัง 1 คือขอบหน้า · lane คือช่องระหว่างเส้นปีก · here คือตำแหน่งในช่อง กลางช่องคือ 0
        self.t = w.along(a)
        self.lane = np.clip((self.t - 0.012) / 0.976 * w.lanes, 0, w.lanes - 1e-3)
        self.here = self.lane - np.floor(self.lane) - 0.5
        self.mid = np.abs(self.here) * 2
        self.big, self.streak, self.fine = (noise(n, c, rng) for c in (9, 26, 60))
        self.rib = np.minimum.reduce([near(self.x, self.y, r) for r in w.ribs])
        self.bar = near(self.x, self.y, w.ribs[-1])
        self.edge = near(self.x, self.y, w.outer)
        # ระยะจากโคนแบบไม่นับรอยหยักของขอบ แถบด้านในปีกจะได้ไม่ซิกแซกตามขอบ
        jag = np.clip(np.minimum(self.t, 1 - self.t) * 6, 0, 1) * np.cos(self.here * math.pi) ** 2
        self.calm = self.out * (1 - w.scallop * jag)
        self.inside = (self.lane > 0.6) & (self.lane < w.lanes - 0.4)
        self.wide = (w.high - w.low) / w.lanes
        self.shapes = {}

    def fill(self, color):
        return np.broadcast_to(np.array(color, np.float32), (self.n, self.n, 3)).copy()

    def dots(self, ring, size, soft=0.6, stretch=1.0, pair=False):
        """จุดเรียงตามช่องที่ระยะ ring จากโคน pair คือช่องละสองจุด"""
        here = np.abs(self.here) - 0.25 if pair else self.here
        d = np.hypot(self.out - ring, here * self.wide * stretch)
        return step(size, size * (1 - soft), d) * self.inside

    def spot(self, x, y, size, soft=0.3, stretch=1.0, turn=0.0):
        """จุดเดี่ยวที่ตำแหน่งจริง stretch ยืดตามแนว turn องศา"""
        return step(size, size * (1 - soft), self.far(x, y, stretch, turn))

    def far(self, x, y, stretch=1.0, turn=0.0):
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        dx, dy = self.x - x, self.y - y
        return np.hypot((dx * c + dy * s) / stretch, dy * c - dx * s)

    def blots(self, c, color, marks, rough=0.16):
        """จุดหลายจุดสีเดียวกัน ขอบไม่เรียบ marks คือ (x, y, ขนาด, ยืด, มุม)"""
        ragged = rough * (0.5 * self.streak + 0.5 * self.fine - 0.5)
        on = np.zeros((self.n, self.n), np.float32)
        for x, y, size, long, turn in marks:
            on = np.maximum(on, step(1.06, 0.92, self.far(x, y, long, turn) / size + ragged))
        return mix(c, color, on)

    def depth(self, points):
        """ลึกจากขอบของรูปปิดที่ลากผ่านทุกจุด ข้างในเป็นบวก ใช้ลอกช่องสีตามภาพถ่ายทีละช่อง"""
        key = tuple(points)
        if key not in self.shapes:
            p = np.array(points, float)
            ring = curve(np.vstack([p[-1], p, p[:2]]), 4)[4:-4]
            deep = np.full((self.n, self.n), -1.0, np.float32)
            (left, low), (right, high) = ring.min(0) - 0.5, ring.max(0) + 0.5
            rows = np.flatnonzero((self.y[:, 0] > low) & (self.y[:, 0] < high))
            cols = np.flatnonzero((self.x[0] > left) & (self.x[0] < right))
            if len(rows) and len(cols):
                box = np.s_[rows[0] : rows[-1] + 1, cols[0] : cols[-1] + 1]
                x, y, on = self.x[box], self.y[box], np.zeros((len(rows), len(cols)), bool)
                for (ax, ay), (bx, by) in zip(ring[:-1], ring[1:]):
                    if ay != by:
                        on ^= ((ay > y) != (by > y)) & (x < (bx - ax) * (y - ay) / (by - ay) + ax)
                deep[box] = near(x, y, ring) * np.where(on, 1, -1)
            self.shapes[key] = deep
        return self.shapes[key]

    def patch(self, points, soft=0.05, rough=0.08):
        return step(-soft, soft, self.depth(points) + rough * (0.5 * self.streak + 0.5 * self.fine - 0.5))

    def lines(self, paths):
        """ระยะถึงเส้นที่ใกล้ที่สุดในชุด ใช้กับเส้นปีกที่ลอกตามภาพถ่าย"""
        key = ("lines", *map(tuple, paths))
        if key not in self.shapes:
            self.shapes[key] = np.minimum.reduce([near(self.x, self.y, curve(p, 4)) for p in paths])
        return self.shapes[key]

    def mosaic(self, c, tall=0.030, wide=0.019):
        """ปูปีกด้วยเกล็ดเรียงเป็นแถวจากโคนไปขอบ เกล็ดละสีเดียว สีเพี้ยนกันนิดหน่อย ขอบลายจึงแตกเป็นเกล็ดแบบปีกจริง"""
        dx, dy = self.x - self.w.root[0], self.y - self.w.root[1]
        reach, turn = np.hypot(dx, dy) + 0.05 * (self.streak - 0.5), np.arctan2(dy, dx)
        row = np.floor(reach / tall).astype(int)
        far = (row + 0.5) * tall
        across = turn * far / wide + 0.5 * (row % 2) + 0.37 * (row % 5)
        col = np.floor(across).astype(int)
        # เลขสุ่มประจำเกล็ด ห้าชุด
        luck = np.random.default_rng(11).random((5, 65537)).astype(np.float32)[:, (row * 7919 + col * 104729) % 65537]
        # เกล็ดเอาสีจากจุดใกล้ตัว บางเกล็ดหลุดมาจากแถวไกล
        stray = 1.0 + 5.0 * (luck[4] > 0.94)
        r = far + (luck[0] - 0.5) * tall * 1.6 * stray
        a = (col + 0.5 - 0.5 * (row % 2) - 0.37 * (row % 5) + (luck[1] - 0.5) * 1.2 * stray) * wide / np.maximum(far, tall)
        u, v = self.w.uv(self.w.root[0] + r * np.cos(a), self.w.root[1] + r * np.sin(a))
        i, j = np.clip(((1 - v) * self.n).astype(int), 0, self.n - 1), np.clip((u * self.n).astype(int), 0, self.n - 1)
        tint = 1 + 0.42 * (luck[2] - 0.5)[..., None] + 0.16 * (np.stack([luck[3], luck[0], luck[1]], -1) - 0.5)
        # โคนเกล็ดจมใต้แถวก่อนหน้าจึงมืด ปลายเกล็ดสว่าง ร่องระหว่างเกล็ดมืดนิดหนึ่ง
        shade = (0.80 + 0.30 * (reach / tall - row)) * (1 - 0.22 * np.abs(2 * (across - col) - 1) ** 3)
        return np.clip(c[i, j] * tint * shade[..., None], 0, 1).astype(np.float32)

    def bars(self, line, start, end, soft=0.06):
        """แถบเรียวจากหัวเส้นกว้าง start ไปท้ายเส้นกว้าง end"""
        line = np.array(line, float)
        d = line[-1] - line[0]
        k = np.clip(((self.x - line[0][0]) * d[0] + (self.y - line[0][1]) * d[1]) / (d @ d), 0, 1)
        half = (start + (end - start) * k) / 2 + 0.06 * (self.streak - 0.5)
        return step(half + soft, half - soft, near(self.x, self.y, line))

    def veins(self, wide, soft=0.4):
        return step(wide, wide * (1 - soft), self.rib)

    def margin(self, wide, soft=0.10):
        """แถบเลียบขอบนอก กว้าง wide เซนติเมตร"""
        return step(wide + soft, wide - soft, self.edge)

    def fringe(self, color, c, start=0.966):
        on = step(start, start + 0.016, self.out + 0.02 * (self.streak - 0.5)) * step(0.62, 0.42, self.mid) * step(0.06, 0.16, self.mid)
        return mix(c, color, on * self.inside * step(0.95, 0.88, self.t) * 0.95)

    def eye(self, c, x, y, size, rings):
        """ลายตา rings คือ (รัศมีเทียบ size, สี) จากนอกเข้าใน"""
        d = np.hypot(self.x - x, self.y - y) / size + 0.03 * (self.streak - 0.5)
        for r, color in rings:
            c = mix(c, color, step(r, r - 0.08, d))
        return c
