//! แปลงแนวกิ่งในภาพเป็นแนวกิ่งสามมิติ แล้วทำให้โค้งลื่น

use crate::TreeParams;
use crate::math::{Rng, V3, mix, noise3, smoothstep, v3};
use crate::traced::{FRONT, Kind, ROPES, TRACES};

/// กล้องที่ถ่ายภาพต้นฉบับ คำนวณจากโคนต้นที่ y 1062 โดยประมาณว่ายืนห่าง 21 ม. ตาสูง 1.6 ม.
pub struct Shot {
    eye: V3,
    focal: f32,
    sin: f32,
    cos: f32,
}

pub const PHOTO_W: f32 = 2000.0;
pub const PHOTO_H: f32 = 1333.0;
const EYE: V3 = v3(-0.4, 1.6, 21.0);
const FOCAL: f32 = 1570.0;
const PITCH: f32 = 0.1707;

impl Shot {
    pub fn new() -> Self {
        Shot {
            eye: EYE,
            focal: FOCAL,
            sin: PITCH.sin(),
            cos: PITCH.cos(),
        }
    }

    /// จุดในภาพที่ระยะ z คืนตำแหน่งจริงกับจำนวนเมตรต่อหนึ่งพิกเซล
    pub fn place(&self, px: f32, py: f32, z: f32) -> (V3, f32) {
        let u = (px - PHOTO_W * 0.5) / self.focal;
        let v = (PHOTO_H * 0.5 - py) / self.focal;
        let ray = v3(u, v * self.cos + self.sin, v * self.sin - self.cos);
        let t = (z - self.eye.z) / ray.z;
        (self.eye + ray * t, t / self.focal)
    }

    /// ตำแหน่งจริงไปตกตรงไหนในภาพ
    pub fn project(&self, p: V3) -> (f32, f32) {
        let q = p - self.eye;
        let depth = (q.y * self.sin - q.z * self.cos).max(0.1);
        let up = q.y * self.cos + q.z * self.sin;
        (
            PHOTO_W * 0.5 + q.x / depth * self.focal,
            PHOTO_H * 0.5 - up / depth * self.focal,
        )
    }

    /// [x, y, z, มุมเงย, มุมมองแนวตั้งเป็นองศา]
    pub fn describe(&self) -> Vec<f32> {
        let fov = 2.0 * (PHOTO_H * 0.5 / self.focal).atan();
        vec![self.eye.x, self.eye.y, self.eye.z, PITCH, fov.to_degrees()]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Knot {
    pub p: V3,
    pub r: f32,
}

pub struct Limb {
    pub kind: Kind,
    pub path: Vec<Knot>,
}

/// กิ่งทั้งหมดที่เนื้อเชื่อมกัน รวมราก
pub fn limbs(shot: &Shot, p: &TreeParams) -> Vec<Limb> {
    let mut out: Vec<Limb> = TRACES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let knots = to_world(shot, t.knots, p.thickness);
            let mut path = smooth(&knots, 0.3, 0.05, 0.12);
            if i > 0 {
                bend(&mut path, p.crook, p.seed);
            }
            Limb { kind: t.kind, path }
        })
        .collect();
    out.extend(FRONT.iter().map(|t| {
        let knots: Vec<Knot> = t
            .iter()
            .map(|&[x, y, z, r]| Knot {
                p: v3(x, y, z),
                r: r * p.thickness,
            })
            .collect();
        let mut path = smooth(&knots, 0.3, 0.05, 0.12);
        // แต่งเองทั้งกิ่ง จึงคดได้มากกว่ากิ่งที่ลอกจากภาพ
        bend(&mut path, p.crook + 0.7, p.seed ^ 0x3F);
        Limb {
            kind: Kind::Guess,
            path,
        }
    }));
    out.extend(roots(p));
    out
}

pub fn ropes(shot: &Shot, p: &TreeParams) -> Vec<Vec<Knot>> {
    ROPES
        .iter()
        .map(|r| {
            smooth(
                &to_world(shot, r, mix(1.0, p.thickness, 0.5)),
                1.0,
                0.1,
                0.14,
            )
        })
        .collect()
}

fn to_world(shot: &Shot, knots: &[[f32; 4]], thickness: f32) -> Vec<Knot> {
    knots
        .iter()
        .map(|&[x, y, z, r]| {
            let (p, m_per_px) = shot.place(x, y, z);
            Knot {
                p,
                r: r * m_per_px * thickness,
            }
        })
        .collect()
}

/// รากแผ่รอบโคน จมลงดินที่ปลาย ภาพเห็นแค่ด้านหน้า ด้านหลังเดา
fn roots(p: &TreeParams) -> Vec<Limb> {
    let mut rng = Rng::new(p.seed ^ 0x51);
    let base = 0.86 * p.thickness;
    // มุม (องศา 90 คือหันเข้ากล้อง) ความยาว ความหนา
    const SPREAD: [(f32, f32, f32); 9] = [
        (128.0, 1.3, 1.1),
        (58.0, 1.5, 0.95),
        (12.0, 1.7, 1.0),
        (170.0, 1.9, 1.0),
        (92.0, 0.9, 0.75),
        (212.0, 1.8, 0.95),
        (252.0, 1.6, 0.9),
        (292.0, 1.9, 1.0),
        (332.0, 1.5, 0.85),
    ];
    SPREAD
        .iter()
        .map(|&(deg, long, fat)| {
            let a = deg.to_radians();
            let dir = v3(a.cos(), 0.0, a.sin());
            let side = v3(-a.sin(), 0.0, a.cos()) * rng.range(-0.35, 0.35);
            let at = |out: f32, y: f32, sway: f32, r: f32| Knot {
                p: dir * (base * out) + side * sway + v3(0.0, y, 0.0),
                r: r * fat * p.thickness,
            };
            let knots = [
                at(0.35, 1.05, 0.0, 0.28),
                at(0.72, 0.42, 0.0, 0.27),
                at(1.05, 0.12, 0.3, 0.22),
                at(1.05 + 0.5 * long, -0.02, 0.9, 0.15),
                at(1.05 + long, -0.14, 1.8, 0.09),
            ];
            Limb {
                kind: Kind::Root,
                path: smooth(&knots, 0.35, 0.05, 0.1),
            }
        })
        .collect()
}

/// เส้นโค้งผ่านทุกจุด แล้วแบ่งช่วงให้ห่างตามรัศมี
pub fn smooth(knots: &[Knot], per_radius: f32, min_step: f32, max_step: f32) -> Vec<Knot> {
    let n = knots.len();
    if n < 2 {
        return knots.to_vec();
    }
    let span: Vec<f32> = knots
        .windows(2)
        .map(|w| (w[1].p - w[0].p).len().max(1e-4))
        .collect();
    let slope = |i: usize| -> (V3, f32) {
        let seg = |k: usize| {
            let (a, b) = (knots[k], knots[k + 1]);
            ((b.p - a.p) * (1.0 / span[k]), (b.r - a.r) / span[k])
        };
        if i == 0 {
            return seg(0);
        }
        if i == n - 1 {
            return seg(n - 2);
        }
        let ((pa, ra), (pb, rb)) = (seg(i - 1), seg(i));
        let w = span[i - 1] / (span[i - 1] + span[i]);
        (pa.lerp(pb, w), mix(ra, rb, w))
    };
    let mut out = vec![knots[0]];
    for k in 0..n - 1 {
        let (a, b, h) = (knots[k], knots[k + 1], span[k]);
        let ((ma, ra), (mb, rb)) = (slope(k), slope(k + 1));
        let step = (a.r.min(b.r) * per_radius).clamp(min_step, max_step);
        let parts = (h / step).ceil().max(1.0) as usize;
        for s in 1..=parts {
            let t = s as f32 / parts as f32;
            let (t2, t3) = (t * t, t * t * t);
            let (h00, h10) = (2.0 * t3 - 3.0 * t2 + 1.0, (t3 - 2.0 * t2 + t) * h);
            let (h01, h11) = (-2.0 * t3 + 3.0 * t2, (t3 - t2) * h);
            let r = a.r * h00 + ra * h10 + b.r * h01 + rb * h11;
            out.push(Knot {
                p: a.p * h00 + ma * h10 + b.p * h01 + mb * h11,
                r: r.max(a.r.min(b.r) * 0.8),
            });
        }
    }
    out
}

/// เพิ่มความคดโดยโคนกิ่งยังติดที่เดิม
fn bend(path: &mut [Knot], crook: f32, seed: u32) {
    if crook <= 0.0 {
        return;
    }
    let mut run = 0.0;
    let mut last = path[0].p;
    for k in path.iter_mut() {
        run += (k.p - last).len();
        last = k.p;
        let hold = smoothstep(0.3, 2.2, run);
        let amp = crook * hold * (0.05 + 0.3 * k.r);
        let q = k.p * 0.9;
        k.p += v3(
            noise3(q, seed ^ 11),
            noise3(q, seed ^ 12),
            noise3(q, seed ^ 13),
        ) * (amp * 1.6);
    }
}
