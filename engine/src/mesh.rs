//! ก้อนตาข่ายสามมิติที่ส่งให้หน้าเว็บ และท่อธรรมดาสำหรับกิ่งเล็กกับเถา

use crate::math::V3;
use crate::skeleton::Knot;

#[derive(Clone, Default)]
pub struct Mesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub colors: Vec<f32>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn vertex_count(&self) -> u32 {
        (self.positions.len() / 3) as u32
    }

    pub fn push(&mut self, p: V3, n: V3, uv: [f32; 2], color: [f32; 3]) -> u32 {
        let id = self.vertex_count();
        self.positions.extend_from_slice(&[p.x, p.y, p.z]);
        self.normals.extend_from_slice(&[n.x, n.y, n.z]);
        self.uvs.extend_from_slice(&uv);
        self.colors.extend_from_slice(&color);
        id
    }

    /// รวมตาข่ายอีกก้อนเข้ามา
    pub fn absorb(&mut self, o: Mesh) {
        let shift = self.vertex_count();
        self.positions.extend(o.positions);
        self.normals.extend(o.normals);
        self.uvs.extend(o.uvs);
        self.colors.extend(o.colors);
        self.indices
            .extend(o.indices.into_iter().map(|i| i + shift));
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend_from_slice(&[a, b, c]);
    }

    /// ต่อวงแหวนสองวงที่มีจุด sides + 1 จุด หน้าของแผ่นหันออกนอกท่อ
    pub fn bridge(&mut self, from: u32, to: u32, sides: u32) {
        for j in 0..sides {
            let (a, b, c, d) = (from + j, from + j + 1, to + j, to + j + 1);
            self.tri(a, b, c);
            self.tri(b, d, c);
        }
    }

    /// ปิดปลายท่อด้วยจุดเดียว
    pub fn cap(&mut self, ring: u32, tip: u32, sides: u32) {
        for j in 0..sides {
            self.tri(ring + j, ring + j + 1, tip);
        }
    }

    /// ท่อกลมปลายแหลม สำหรับกิ่งเล็กและเถา
    pub fn tube(&mut self, path: &[Knot], sides: u32, tile: f32, color: [f32; 3]) {
        let Some(last) = path.last().copied() else {
            return;
        };
        if path.len() < 2 {
            return;
        }
        let frames = frames(path);
        // กิ่งอวบพันลายครบผืน กิ่งเล็กใช้แถบแคบของลาย สะเก็ดจึงไม่ยืดเป็นปล้อง
        let girth = std::f32::consts::TAU * path[0].r;
        let turns = girth / tile;
        let turns = if turns > 0.6 {
            turns.round().max(1.0)
        } else {
            turns.max(0.12)
        };
        let tile = girth / turns;
        let mut v = 0.0;
        let mut ring = 0;
        for (i, (k, f)) in path.iter().zip(&frames).enumerate() {
            if i > 0 {
                v += (k.p - path[i - 1].p).len() / tile;
            }
            let from = self.vertex_count();
            for j in 0..=sides {
                let u = j as f32 / sides as f32;
                let dir = f.around(u);
                self.push(k.p + dir * k.r, dir, [u * turns, v], color);
            }
            if i > 0 {
                self.bridge(ring, from, sides);
            }
            ring = from;
        }
        let axis = frames[frames.len() - 1].axis;
        let tip = self.push(last.p + axis * last.r, axis, [0.5 * turns, v], color);
        self.cap(ring, tip, sides);
    }
}

impl Mesh {
    /// ขอนไม้ ท่อที่ปิดหัวท้ายด้วยหน้าตัด
    pub fn log(&mut self, path: &[Knot], sides: u32, tile: f32, color: [f32; 3]) {
        if path.len() < 2 {
            return;
        }
        self.tube(path, sides, tile, color);
        let ends = [
            (path[0], path[0].p - path[1].p),
            (
                path[path.len() - 1],
                path[path.len() - 1].p - path[path.len() - 2].p,
            ),
        ];
        for (k, dir) in ends {
            let axis = dir.norm();
            let side = axis.any_side();
            let up = axis.cross(side);
            let cut = [1.5, 1.25, 0.85];
            let middle = self.push(
                k.p + axis * (k.r * 0.05),
                axis,
                [0.5, 0.5],
                cut.map(|c| c * 0.7),
            );
            for j in 0..=sides {
                let a = j as f32 / sides as f32 * std::f32::consts::TAU;
                let out = side * a.cos() + up * a.sin();
                // หน้าตัดเห็นวงปีจากลายเปลือกที่ขดเป็นวง
                let id = self.push(
                    k.p + out * (k.r * 1.01) + axis * 0.004,
                    axis,
                    [a * 0.06, 0.3],
                    cut,
                );
                if j > 0 {
                    self.tri(middle, id - 1, id);
                }
            }
        }
    }
}

/// ของทรงกลมที่หมุนรอบแกน เช่น เห็ด ไข่
pub struct Turned<'a> {
    pub base: V3,
    pub axis: V3,
    /// [รัศมี ความสูงตามแกน] จากล่างขึ้นบน
    pub profile: &'a [[f32; 2]],
    pub sides: u32,
}

impl Mesh {
    /// ปั้นของทรงกลม สีคิดจากตำแหน่งกับลำดับวง
    pub fn turned(&mut self, t: &Turned, color: impl Fn(V3, usize) -> [f32; 3]) {
        let axis = t.axis.norm();
        let side = axis.any_side();
        let up = axis.cross(side);
        let n = t.profile.len();
        let mut last = None;
        for (i, &[r, h]) in t.profile.iter().enumerate() {
            let (a, b) = (
                t.profile[i.saturating_sub(1)],
                t.profile[(i + 1).min(n - 1)],
            );
            // เส้นตั้งฉากกับแนวเส้นรอบรูป
            let (dr, dh) = (b[0] - a[0], b[1] - a[1]);
            let row = self.vertex_count();
            for j in 0..=t.sides {
                let turn = j as f32 / t.sides as f32 * std::f32::consts::TAU;
                let out = side * turn.cos() + up * turn.sin();
                let p = t.base + axis * h + out * r;
                let normal = (out * dh - axis * dr).norm();
                self.push(
                    p,
                    normal,
                    [j as f32 / t.sides as f32, i as f32 / n as f32],
                    color(p, i),
                );
            }
            if let Some(from) = last {
                self.bridge(from, row, t.sides);
            }
            last = Some(row);
        }
    }
}

/// แกนของวงแหวนหนึ่งวง
pub struct Frame {
    pub axis: V3,
    pub side: V3,
    pub up: V3,
}

impl Frame {
    /// ทิศออกจากแกน เมื่อเดินรอบวง u ส่วน
    pub fn around(&self, u: f32) -> V3 {
        let a = u * std::f32::consts::TAU;
        self.side * a.cos() + self.up * a.sin()
    }
}

/// แกนของทุกวงแหวนตามแนวกิ่ง หมุนตามกันไม่ให้ลายบิด
pub fn frames(path: &[Knot]) -> Vec<Frame> {
    let n = path.len();
    let mut side = V3::default();
    (0..n)
        .map(|i| {
            let axis = (path[(i + 1).min(n - 1)].p - path[i.saturating_sub(1)].p).norm();
            side = if i == 0 {
                axis.any_side()
            } else {
                (side - axis * side.dot(axis)).norm()
            };
            Frame {
                axis,
                side,
                up: axis.cross(side),
            }
        })
        .collect()
}
