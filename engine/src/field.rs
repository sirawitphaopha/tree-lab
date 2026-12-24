//! สนามระยะของกิ่งทุกกิ่ง ใช้เชื่อมง่ามให้เนื้อต่อกันเป็นชิ้นเดียว

use crate::math::{UP, V3, mix, noise3, smoothstep, v3};
use crate::skeleton::{Knot, Limb};

struct Seg {
    a: V3,
    ab: V3,
    inv_len2: f32,
    ra: f32,
    rb: f32,
    limb: u32,
    /// ลำดับจุดบนแนวกิ่งเดิมที่ท่อนนี้เริ่มและจบ
    from: u32,
    to: u32,
}

/// กิ่งหนึ่งกิ่งมองจากจุดหนึ่ง
#[derive(Clone, Copy)]
pub struct Near {
    pub limb: u32,
    /// ระยะถึงผิว ติดลบคืออยู่ในเนื้อ
    pub d: f32,
    pub r: f32,
    /// ทิศออกจากแกนกิ่ง
    pub out: V3,
    pub from: u32,
    pub to: u32,
    pub t: f32,
}

/// ระยะที่ยังนับว่ากิ่งข้างเคียงมีผล เมตร
const REACH: f32 = 0.7;
const CELL: f32 = 0.3;
const FAR: f32 = 9.0;
const CROWD: usize = 14;

pub struct Field {
    segs: Vec<Seg>,
    min: V3,
    dims: [usize; 3],
    starts: Vec<u32>,
    items: Vec<u32>,
    lumps: f32,
    seed: u32,
}

/// รวมท่อนสั้น ๆ ให้ยาวราวครึ่งรัศมี สนามระยะแทบไม่เปลี่ยนแต่คิดเร็วขึ้นหลายเท่า
fn coarse(path: &[Knot]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    for i in 1..path.len() {
        let long = (path[i].p - path[from].p).len();
        if i + 1 == path.len() || long >= (path[i].r * 0.7).max(0.14) {
            out.push((from, i));
            from = i;
        }
    }
    out
}

impl Field {
    pub fn new(limbs: &[Limb], lumps: f32, seed: u32) -> Self {
        let mut segs = Vec::new();
        let (mut lo, mut hi) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
        for (i, l) in limbs.iter().enumerate() {
            for (from, to) in coarse(&l.path) {
                let (a, b) = (l.path[from], l.path[to]);
                let ab = b.p - a.p;
                segs.push(Seg {
                    a: a.p,
                    ab,
                    inv_len2: 1.0 / ab.dot(ab).max(1e-9),
                    ra: a.r,
                    rb: b.r,
                    limb: i as u32,
                    from: from as u32,
                    to: to as u32,
                });
            }
            for k in &l.path {
                lo = v3(lo.x.min(k.p.x), lo.y.min(k.p.y), lo.z.min(k.p.z));
                hi = v3(hi.x.max(k.p.x), hi.y.max(k.p.y), hi.z.max(k.p.z));
            }
        }
        let pad = v3(2.0, 2.0, 2.0);
        let min = lo - pad;
        let size = hi + pad - min;
        let count = |s: f32| (s / CELL).ceil().max(1.0) as usize;
        let dims = [count(size.x), count(size.y), count(size.z)];
        let mut f = Field {
            segs,
            min,
            dims,
            starts: Vec::new(),
            items: Vec::new(),
            lumps,
            seed,
        };
        f.fill_grid();
        f
    }

    fn fill_grid(&mut self) {
        let total = self.dims[0] * self.dims[1] * self.dims[2];
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for (id, s) in self.segs.iter().enumerate() {
            let mid = s.a + s.ab * 0.5;
            let ball = s.ab.len() * 0.5 + s.ra.max(s.rb) + REACH;
            let near = ball + CELL * 0.87;
            let from = self.coords(mid - v3(ball, ball, ball));
            let to = self.coords(mid + v3(ball, ball, ball));
            for z in from[2]..=to[2] {
                for y in from[1]..=to[1] {
                    for x in from[0]..=to[0] {
                        let c =
                            self.min + v3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * CELL;
                        if (c - mid).len() < near {
                            pairs.push((self.index([x, y, z]) as u32, id as u32));
                        }
                    }
                }
            }
        }
        // เรียงตามช่องแล้วตามลำดับท่อน ท่อนของกิ่งเดียวกันจึงอยู่ติดกันเสมอ
        pairs.sort_unstable();
        let mut starts = vec![0u32; total + 1];
        for &(c, _) in &pairs {
            starts[c as usize + 1] += 1;
        }
        for i in 0..total {
            starts[i + 1] += starts[i];
        }
        self.starts = starts;
        self.items = pairs.into_iter().map(|(_, s)| s).collect();
    }

    fn coords(&self, p: V3) -> [usize; 3] {
        let q = (p - self.min) * (1.0 / CELL);
        let c = |v: f32, n: usize| (v.max(0.0) as usize).min(n - 1);
        [
            c(q.x, self.dims[0]),
            c(q.y, self.dims[1]),
            c(q.z, self.dims[2]),
        ]
    }

    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        x + self.dims[0] * (y + self.dims[1] * z)
    }

    /// เรียกกับกิ่งทุกกิ่งใกล้จุดนี้ กิ่งละครั้ง
    fn each_limb(&self, p: V3, mut visit: impl FnMut(Near)) {
        let c = self.index(self.coords(p));
        let (from, to) = (self.starts[c] as usize, self.starts[c + 1] as usize);
        let mut best: Option<Near> = None;
        for &id in &self.items[from..to] {
            let s = &self.segs[id as usize];
            let ap = p - s.a;
            let t = (ap.dot(s.ab) * s.inv_len2).clamp(0.0, 1.0);
            let r = mix(s.ra, s.rb, t);
            let arm = ap - s.ab * t;
            let d = arm.len() - r;
            match &mut best {
                Some(b) if b.limb == s.limb => {
                    if d < b.d {
                        *b = Near {
                            limb: s.limb,
                            d,
                            r,
                            out: arm,
                            from: s.from,
                            to: s.to,
                            t,
                        };
                    }
                }
                _ => {
                    if let Some(b) = best.take() {
                        visit(b);
                    }
                    best = Some(Near {
                        limb: s.limb,
                        d,
                        r,
                        out: arm,
                        from: s.from,
                        to: s.to,
                        t,
                    });
                }
            }
        }
        if let Some(b) = best {
            visit(b);
        }
    }

    /// ระยะถึงกิ่งอื่นที่ใกล้ที่สุด กับรัศมีของกิ่งนั้น
    pub fn others(&self, p: V3, own: u32) -> (f32, f32) {
        let mut best = (FAR, 0.1);
        self.each_limb(p, |n| {
            if n.limb != own && n.d < best.0 {
                best = (n.d, n.r);
            }
        });
        best
    }

    /// กิ่งที่เป็นเจ้าของผิวตรงนี้ กับระยะที่ชนะกิ่งอันดับสอง
    ///
    /// handicap คือระยะที่บวกให้กิ่งที่ไม่อยากให้ชนะง่าย
    pub fn owner(&self, p: V3, handicap: impl Fn(&Near) -> f32) -> Option<(Near, f32)> {
        let mut best: Option<(f32, Near)> = None;
        let mut second = FAR;
        self.each_limb(p, |n| {
            let score = n.d + handicap(&n);
            match best {
                Some((s, _)) if score >= s => second = second.min(score),
                _ => {
                    second = best.map_or(FAR, |(s, _)| s);
                    best = Some((score, n));
                }
            }
        });
        best.map(|(s, n)| (n, second - s))
    }

    /// ระยะถึงผิวรวมหลังเชื่อมง่าม
    ///
    /// กิ่งที่ซ้อนไปทางเดียวกันไม่พองเพิ่ม กิ่งที่หันสวนกันได้ง่ามโค้งกว้าง
    pub fn union(&self, p: V3) -> f32 {
        let mut near = [None::<Near>; CROWD];
        let mut n = 0;
        self.each_limb(p, |x| {
            if x.d < REACH && n < CROWD {
                near[n] = Some(x);
                n += 1;
            }
        });
        near[..n].sort_unstable_by(|a, b| {
            let d = |x: &Option<Near>| x.map_or(FAR, |x| x.d);
            d(a).total_cmp(&d(b))
        });
        let mut list = near[..n].iter().flatten();
        let Some(first) = list.next() else { return FAR };
        let (mut d, mut r, mut out) = (first.d, first.r, first.out.norm());
        for x in list {
            let dir = x.out.norm();
            let facing = 0.5 - 0.5 * out.dot(dir);
            let k = 1.7 * facing * r.min(x.r) + 0.02;
            let gap = d - x.d;
            let h = (k - gap.abs()).max(0.0) / k;
            if h <= 0.0 {
                continue;
            }
            let share = (0.5 + 0.5 * gap / k).clamp(0.0, 1.0);
            d = d.min(x.d) - h * h * k * 0.25;
            r = mix(r, x.r, share);
            out = out.lerp(dir, share).norm();
        }
        // ปุ่มปมสูงไม่เกิน 0.3 ไกลกว่านั้นไม่มีผลกับผิว
        if d.abs() > 0.3 {
            d
        } else {
            d - self.lump(p, r)
        }
    }

    /// ปุ่มปมใหญ่ คลื่นเล็ก และร่องสันรอบลำต้น เมตร
    pub fn lump(&self, p: V3, r: f32) -> f32 {
        if self.lumps <= 0.0 {
            return 0.0;
        }
        let size = (r / 0.3).min(1.0);
        let mut h =
            noise3(p * 1.7, self.seed ^ 21) * 0.075 + noise3(p * 5.3, self.seed ^ 22) * 0.02;
        if p.y < 5.5 && r > 0.3 {
            // สันนูนไล่จากรากขึ้นไปตามแนวกิ่ง
            let a = v3(p.x, 0.0, p.z).norm();
            let rib = noise3(v3(a.x * 2.1, p.y * 0.22, a.z * 2.1), self.seed ^ 23);
            h += 0.13 * rib * smoothstep(5.5, 2.5, p.y);
        }
        self.lumps * size * h
    }

    pub fn slope(&self, p: V3, e: f32) -> V3 {
        let at = |x: f32, y: f32, z: f32| {
            let d = v3(x, y, z);
            d * self.union(p + d * e)
        };
        let g = at(1.0, -1.0, -1.0) + at(-1.0, -1.0, 1.0) + at(-1.0, 1.0, -1.0) + at(1.0, 1.0, 1.0);
        if g.len() > 1e-6 { g.norm() } else { UP }
    }

    /// ความโล่งรอบผิว 0 คืออยู่ในซอก 1 คือเปิดโล่ง
    pub fn openness(&self, p: V3, n: V3) -> f32 {
        let mut dark = 0.0;
        for (h, w) in [(0.12, 0.45), (0.3, 0.35), (0.6, 0.3)] {
            dark += w * ((h - self.union(p + n * h)) / h).clamp(0.0, 1.0);
        }
        1.0 - dark
    }
}
