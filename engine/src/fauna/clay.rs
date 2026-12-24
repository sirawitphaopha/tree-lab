//! ดินน้ำมัน ปั้นตัวสัตว์จากท่อนกลมมนที่หลอมติดกัน แล้วลอกผิวเป็นตาข่าย

use crate::math::{V3, mix, v3};
use crate::mesh::Mesh;

/// ท่อนหนึ่งท่อน ปลายสองข้างอ้วนไม่เท่ากันได้
#[derive(Clone, Copy)]
pub struct Lump {
    pub a: V3,
    pub b: V3,
    pub ra: f32,
    pub rb: f32,
    /// รอยต่อหลอมกับท่อนอื่นกว้างแค่ไหน เมตร
    pub soft: f32,
}

/// ท่อนจากพิกัดเรียงกัน [x y z รัศมี] สองปลาย กับความกว้างของรอยหลอม
pub const fn lump(a: [f32; 4], b: [f32; 4], soft: f32) -> Lump {
    Lump {
        a: v3(a[0], a[1], a[2]),
        b: v3(b[0], b[1], b[2]),
        ra: a[3],
        rb: b[3],
        soft,
    }
}

impl Lump {
    pub fn dist(&self, p: V3) -> f32 {
        let ab = self.b - self.a;
        let t = ((p - self.a).dot(ab) / ab.dot(ab).max(1e-9)).clamp(0.0, 1.0);
        (p - self.a - ab * t).len() - mix(self.ra, self.rb, t)
    }
}

pub struct Clay<'a> {
    pub lumps: &'a [Lump],
}

const NONE: u32 = u32::MAX;

impl Clay<'_> {
    pub fn dist(&self, p: V3) -> f32 {
        let mut d = f32::MAX;
        for l in self.lumps {
            let e = l.dist(p);
            let h = (l.soft - (d - e).abs()).max(0.0) / l.soft;
            d = d.min(e) - h * h * l.soft * 0.25;
        }
        d
    }

    fn slope(&self, p: V3, e: f32) -> V3 {
        let at = |d: V3| d * self.dist(p + d * e);
        (at(v3(1.0, -1.0, -1.0))
            + at(v3(-1.0, -1.0, 1.0))
            + at(v3(-1.0, 1.0, -1.0))
            + at(v3(1.0, 1.0, 1.0)))
        .norm()
    }

    /// ลอกผิวใส่ตาข่าย สีคิดจากตำแหน่งกับทิศผิว
    pub fn skin(&self, mesh: &mut Mesh, step: f32, paint: impl Fn(V3, V3) -> [f32; 3]) {
        let (mut lo, mut hi) = (v3(1e9, 1e9, 1e9), v3(-1e9, -1e9, -1e9));
        for l in self.lumps {
            for (q, r) in [(l.a, l.ra), (l.b, l.rb)] {
                let pad = r + step * 2.0 + l.soft * 0.3;
                lo = v3(
                    lo.x.min(q.x - pad),
                    lo.y.min(q.y - pad),
                    lo.z.min(q.z - pad),
                );
                hi = v3(
                    hi.x.max(q.x + pad),
                    hi.y.max(q.y + pad),
                    hi.z.max(q.z + pad),
                );
            }
        }
        let size = hi - lo;
        let n = [size.x, size.y, size.z].map(|s| (s / step).ceil() as usize + 1);
        let at = |x: usize, y: usize, z: usize| x + n[0] * (y + n[1] * z);
        let spot = |x: usize, y: usize, z: usize| lo + v3(x as f32, y as f32, z as f32) * step;
        // คิดหยาบก่อนทีละกล่อง กล่องที่ผิวไม่ผ่านแน่ ๆ ใช้ค่ากลางกล่องทั้งกล่อง
        const BOX: usize = 4;
        let mut value = vec![0.0f32; n[0] * n[1] * n[2]];
        let half = BOX as f32 * 0.5;
        for bz in (0..n[2]).step_by(BOX) {
            for by in (0..n[1]).step_by(BOX) {
                for bx in (0..n[0]).step_by(BOX) {
                    let mid = spot(bx, by, bz) + v3(half, half, half) * step;
                    let d = self.dist(mid);
                    let far = d.abs() > step * BOX as f32 * 1.1;
                    for z in bz..(bz + BOX).min(n[2]) {
                        for y in by..(by + BOX).min(n[1]) {
                            for x in bx..(bx + BOX).min(n[0]) {
                                value[at(x, y, z)] = if far { d } else { self.dist(spot(x, y, z)) };
                            }
                        }
                    }
                }
            }
        }
        let mut cell = vec![NONE; value.len()];
        for z in 0..n[2] - 1 {
            for y in 0..n[1] - 1 {
                for x in 0..n[0] - 1 {
                    let corners: [f32; 8] = std::array::from_fn(|i| {
                        value[at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2 & 1))]
                    });
                    let Some(local) = middle(&corners) else {
                        continue;
                    };
                    let mut p = spot(x, y, z) + local * step;
                    let n = self.slope(p, step * 0.35);
                    p = p - n * self.dist(p).clamp(-step, step);
                    cell[at(x, y, z)] = mesh.push(p, n, [0.0, 0.0], paint(p, n));
                }
            }
        }
        for z in 1..n[2] - 1 {
            for y in 1..n[1] - 1 {
                for x in 1..n[0] - 1 {
                    let here = value[at(x, y, z)] < 0.0;
                    for axis in 0..3usize {
                        let mut o = [x, y, z];
                        o[axis] += 1;
                        if here == (value[at(o[0], o[1], o[2])] < 0.0) {
                            continue;
                        }
                        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
                        let q = [(1, 1), (0, 1), (0, 0), (1, 0)].map(|(da, db)| {
                            let mut c = [x, y, z];
                            c[a] -= da;
                            c[b] -= db;
                            cell[at(c[0], c[1], c[2])]
                        });
                        if q.contains(&NONE) {
                            continue;
                        }
                        let q = if here { q } else { [q[3], q[2], q[1], q[0]] };
                        mesh.tri(q[0], q[1], q[2]);
                        mesh.tri(q[0], q[2], q[3]);
                    }
                }
            }
        }
    }
}

/// จุดกึ่งกลางของรอยตัดในช่อง ไม่มีรอยตัดคืนว่าง
fn middle(c: &[f32; 8]) -> Option<V3> {
    let mut sum = V3::default();
    let mut count = 0.0;
    for i in 0..8usize {
        for (axis, bit) in [1usize, 2, 4].into_iter().enumerate() {
            let j = i | bit;
            if j == i || (c[i] < 0.0) == (c[j] < 0.0) {
                continue;
            }
            let mut p = [(i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32];
            p[axis] = c[i] / (c[i] - c[j]);
            sum += v3(p[0], p[1], p[2]);
            count += 1.0;
        }
    }
    (count > 0.0).then(|| sum * (1.0 / count))
}

/// ขนหรือหนามหนึ่งเส้น แผ่นสามเหลี่ยมเรียวเห็นได้สองด้าน โคนสีเข้มปลายสีอ่อน
pub fn hair(mesh: &mut Mesh, root: V3, along: V3, wide: f32, light: V3, colors: [[f32; 3]; 2]) {
    let side = along.cross(light).norm() * (wide * 0.5);
    let n = (light + along.norm() * 0.4).norm();
    let a = mesh.push(root - side, n, [0.0, 0.0], colors[0]);
    let b = mesh.push(root + side, n, [0.0, 0.0], colors[0]);
    let c = mesh.push(root + along, n, [0.0, 0.0], colors[1]);
    mesh.tri(a, b, c);
    mesh.tri(b, a, c);
}

/// ลูกตาดำ มีจุดสะท้อนแสงเล็ก ๆ ด้านบน
pub fn eye(mesh: &mut Mesh, at: V3, out: V3, r: f32) {
    let rows = 8;
    let profile: Vec<[f32; 2]> = (0..=rows)
        .map(|i| {
            let a = i as f32 / rows as f32 * std::f32::consts::PI;
            [a.sin() * r, -a.cos() * r]
        })
        .collect();
    let shine = (out + v3(0.0, 0.9, 0.2)).norm();
    mesh.turned(
        &crate::mesh::Turned {
            base: at,
            axis: out,
            profile: &profile,
            sides: 12,
        },
        |p, _| {
            if (p - at).norm().dot(shine) > 0.955 {
                [0.85, 0.85, 0.8]
            } else {
                [0.012, 0.009, 0.007]
            }
        },
    );
}
