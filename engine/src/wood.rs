//! ผิวไม้ของลำต้น กิ่งใหญ่ และราก

use crate::TreeParams;
use crate::field::{Field, Near};
use crate::math::{UP, V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::{Frame, Mesh, frames};
use crate::nets::{self, Region};
use crate::skeleton::{Knot, Limb};
use crate::traced::Kind;

/// ความกว้างจริงของลายเปลือกหนึ่งผืน เมตร
const BARK_TILE: f32 = 1.5;
const TAU: f32 = std::f32::consts::TAU;

/// rough ปั้นหยาบให้เห็นทรงทันที ใช้ระหว่างที่คนยังเลื่อนแถบอยู่
pub fn build(limbs: &[Limb], p: &TreeParams, rough: bool) -> (Mesh, Field) {
    let field = Field::new(limbs, p.lumps, p.seed);
    let region = Region::find(&field, limbs, p.detail, rough);
    let wraps: Vec<Wrap> = limbs
        .iter()
        .enumerate()
        .map(|(i, l)| Wrap::new(&l.path, i, p))
        .collect();
    let mut mesh = Mesh::default();
    nets::skin(&mut mesh, &field, &region, limbs, &wraps, p);
    for (id, limb) in limbs.iter().enumerate() {
        pipe(&mut mesh, &field, &region, limb, &wraps[id], id as u32, p);
    }
    (mesh, field)
}

/// วิธีพันลายเปลือกรอบกิ่งหนึ่งกิ่ง
pub struct Wrap {
    frames: Vec<Frame>,
    v: Vec<f32>,
    /// จำนวนผืนรอบวง เป็นจำนวนเต็มเสมอ ลายจึงต่อกันสนิท
    pub repeats: f32,
}

impl Wrap {
    fn new(path: &[Knot], id: usize, p: &TreeParams) -> Self {
        let widest = path.iter().map(|k| k.r).fold(0.0, f32::max);
        let tile = BARK_TILE * p.bark_scale;
        let repeats = (TAU * 0.8 * widest / tile).round().max(1.0);
        let mut run = id as f32 * 0.37;
        let mut v = Vec::with_capacity(path.len());
        for (i, k) in path.iter().enumerate() {
            if i > 0 {
                // ลายหดตามรัศมีเท่ากันทั้งสองแกน สะเก็ดจึงไม่เบี้ยว กิ่งเล็กได้ลายละเอียดกว่า
                run += (k.p - path[i - 1].p).len() / (TAU * k.r / repeats).max(tile * 0.22);
            }
            v.push(run);
        }
        Wrap {
            frames: frames(path),
            v,
            repeats,
        }
    }

    /// ตำแหน่งบนลายของจุดใดก็ได้บนผิวกิ่งนี้
    ///
    /// ไล่หาวงแหวนที่ระนาบผ่านจุดนี้พอดี ใช้จุดที่ใกล้ที่สุดบนแนวกิ่งไม่ได้
    /// เพราะด้านนอกของโค้งทั้งแถบใกล้จุดเดียวกันหมด ลายจะยืดเป็นเส้น
    pub fn place(&self, path: &[Knot], p: V3, n: Near) -> [f32; 2] {
        let last = path.len() - 1;
        let mut s = mix(n.from as f32, n.to as f32, n.t);
        let mut over = 0.0;
        for _ in 0..10 {
            let (i, f) = split(s, last);
            let axis = self.frames[i].axis.lerp(self.frames[i + 1].axis, f).norm();
            over = (p - path[i].p.lerp(path[i + 1].p, f)).dot(axis);
            let gap = (path[i + 1].p - path[i].p).len().max(1e-4);
            let next = (s + (over / gap).clamp(-4.0, 4.0) * 0.7).clamp(0.0, last as f32);
            if (next - s).abs() < 0.02 {
                break;
            }
            s = next;
        }
        let (i, f) = split(s, last);
        let arm = p - path[i].p.lerp(path[i + 1].p, f);
        let side = self.frames[i].side.lerp(self.frames[i + 1].side, f);
        let up = self.frames[i].up.lerp(self.frames[i + 1].up, f);
        let turn = arm.dot(up).atan2(arm.dot(side)) / TAU;
        let mut v = mix(self.v[i], self.v[i + 1], f);
        let per_metre = (self.v[i + 1] - self.v[i]) / (path[i + 1].p - path[i].p).len().max(1e-4);
        if s <= 0.0 || s >= last as f32 {
            // เลยปลายแนวกิ่ง ลายเดินต่อด้วยอัตราเดิม
            v += over * per_metre;
        }
        // ผิวง่ามที่กางออกห่างแกน มุมรอบแกนแทบไม่เปลี่ยน ลายต้องเดินตามระยะที่กางออกด้วย
        // ไม่งั้นยืดเป็นเส้นขนาน เลื่อนทั้งสองแกนพร้อมกัน ผิวจะเอียงทางไหนลายก็ไม่ยุบเป็นเส้น
        let r = mix(path[i].r, path[i + 1].r, f);
        let flare = (arm.len() - r * 1.1 - 0.02).max(0.0) * per_metre;
        [turn.rem_euclid(1.0) * self.repeats + flare, v + flare]
    }
}

fn split(s: f32, last: usize) -> (usize, f32) {
    let i = (s as usize).min(last.saturating_sub(1));
    (i, s - i as f32)
}

/// วงแหวนนี้มีกิ่งอื่นอยู่ใกล้แค่ไหน
pub enum Crowd {
    /// ไม่มีใครใกล้ คิดแบบท่อเดี่ยวได้
    Alone,
    /// ใกล้พอจะบังแสง แต่เนื้อไม่ถึงกัน
    Near,
    /// เนื้อเชื่อมกัน
    Joined,
}

impl Crowd {
    /// คืนรัศมีของกิ่งที่ใกล้ที่สุดด้วย
    pub fn around(field: &Field, k: &Knot, id: u32) -> (Self, f32) {
        let (gap, other_r) = field.others(k.p, id);
        let between = gap - k.r;
        let crowd = if between < 1.3 * k.r.min(other_r) + 0.08 {
            Crowd::Joined
        } else if between < 0.6 {
            Crowd::Near
        } else {
            Crowd::Alone
        };
        (crowd, other_r)
    }
}

/// ท่อของกิ่งนอกบริเวณง่าม ปลายที่เข้าหาง่ามซ้อนกับเนื้อง่ามเล็กน้อย
fn pipe(
    mesh: &mut Mesh,
    field: &Field,
    region: &Region,
    limb: &Limb,
    wrap: &Wrap,
    id: u32,
    p: &TreeParams,
) {
    let path = &limb.path;
    let widest = path.iter().map(|k| k.r).fold(0.0, f32::max);
    let sides = ((TAU * widest / (0.07 / p.detail)) as u32).clamp(10, 130);
    let mut ring: Option<u32> = None;
    for (i, (k, f)) in path.iter().zip(&wrap.frames).enumerate() {
        let inside = (0..sides).all(|j| {
            let q = k.p + f.around(j as f32 / sides as f32) * k.r;
            region.holds(q + f.axis * 0.13) && region.holds(q - f.axis * 0.13)
        });
        if inside {
            ring = None;
            continue;
        }
        let (crowd, _) = Crowd::around(field, k, id);
        let flare = f.axis * slope_of_radius(path, i);
        let from = mesh.vertex_count();
        for j in 0..sides {
            let u = j as f32 / sides as f32;
            let dir = f.around(u);
            let (q, n, open) = match crowd {
                Crowd::Alone => {
                    let (q, n) = alone(field, k, dir, flare);
                    (q, n, 1.0)
                }
                Crowd::Near => {
                    let (q, n) = alone(field, k, dir, flare);
                    (q, n, field.openness(q, n))
                }
                Crowd::Joined => joined(field, k, dir, id),
            };
            mesh.push(
                q,
                n,
                [u * wrap.repeats, wrap.v[i]],
                tint(q, n, open, limb.kind, p),
            );
        }
        close_ring(mesh, from, sides, wrap.repeats);
        if let Some(last) = ring {
            mesh.bridge(last, from, sides);
        }
        ring = Some(from);
    }
    if let (Some(ring), Some(last), Some(f)) = (ring, path.last(), wrap.frames.last()) {
        let bulge = if limb.kind == Kind::Stub { 0.2 } else { 0.9 };
        let end = last.p + f.axis * (last.r * bulge);
        let uv = [0.5 * wrap.repeats, wrap.v[path.len() - 1] + 0.05];
        let tip = mesh.push(end, f.axis, uv, tint(end, f.axis, 0.9, limb.kind, p));
        mesh.cap(ring, tip, sides);
    }
}

/// จุดสุดท้ายของวงซ้ำจุดแรก ต่างกันแค่ตำแหน่งบนลาย
fn close_ring(mesh: &mut Mesh, from: u32, sides: u32, repeats: f32) {
    let xyz = from as usize * 3;
    let uv = from as usize * 2;
    for i in xyz..xyz + 3 {
        mesh.positions.push(mesh.positions[i]);
        mesh.normals.push(mesh.normals[i]);
        mesh.colors.push(mesh.colors[i]);
    }
    let v = mesh.uvs[uv + 1];
    mesh.uvs.extend_from_slice(&[repeats, v]);
    debug_assert_eq!(mesh.vertex_count(), from + sides + 1);
}

fn slope_of_radius(path: &[Knot], i: usize) -> f32 {
    let (a, b) = (path[i.saturating_sub(1)], path[(i + 1).min(path.len() - 1)]);
    (b.r - a.r) / (b.p - a.p).len().max(1e-4)
}

/// จุดบนกิ่งเดี่ยว คืนตำแหน่งกับทิศผิว
fn alone(field: &Field, k: &Knot, dir: V3, flare: V3) -> (V3, V3) {
    const E: f32 = 0.02;
    let start = k.p + dir * k.r;
    let h = field.lump(start, k.r);
    let at = |d: V3| (field.lump(start + d * E, k.r) - h) / E;
    let g = v3(at(v3(1.0, 0.0, 0.0)), at(UP), at(v3(0.0, 0.0, 1.0)));
    let along = g - dir * g.dot(dir);
    (start + dir * h, (dir - along - flare).norm())
}

/// จุดบนกิ่งเล็กที่เนื้อเชื่อมกับกิ่งอื่น ดันไปอยู่บนผิวรวม
///
/// จุดที่จมในกิ่งอื่นปล่อยไว้ข้างใน ผิวสองกิ่งจึงตัดกันตรงกลางง่ามพอดี ไม่ทับซ้อนกัน
fn joined(field: &Field, k: &Knot, dir: V3, id: u32) -> (V3, V3, f32) {
    let start = k.p + dir * k.r;
    let (gap, other_r) = field.others(start, id);
    let soft = 0.55 * k.r.min(other_r);
    let keep = smoothstep(-soft, 0.0, gap);
    if keep <= 0.0 {
        return (start, dir, 0.3);
    }
    let mut q = start;
    let mut n = field.slope(q, 0.02);
    for i in 0..3 {
        let d = field.union(q);
        if d.abs() < 0.003 {
            break;
        }
        q = q - n * d.clamp(-0.5 * k.r, 0.5 * k.r);
        if i < 2 {
            n = field.slope(q, 0.02);
        }
    }
    q = start.lerp(q, keep);
    n = field.slope(q, 0.012 + k.r * 0.03);
    (q, n, field.openness(q, n))
}

/// สีที่คูณทับลายเปลือก เงาในซอก มอสด้านบน และโทนน้ำตาลส้มเป็นหย่อม
pub fn tint(q: V3, n: V3, open: f32, kind: Kind, p: &TreeParams) -> [f32; 3] {
    const MOSS: [f32; 3] = [0.60, 0.80, 0.30];
    const WARM: [f32; 3] = [1.18, 0.88, 0.62];
    const BROKEN: [f32; 3] = [1.4, 0.95, 0.55];
    let patch = noise3(q * 0.8, p.seed ^ 31);
    let grain = noise3(q * 3.1, p.seed ^ 32);
    let mut c = [1.0; 3];

    let warm = smoothstep(0.0, 0.5, patch + 0.25 * grain) * (1.0 - 0.5 * n.y.max(0.0));
    c = mix3(c, WARM, (warm * p.warmth * 0.8).clamp(0.0, 1.0));
    let damp = 0.75 * n.y + 0.55 * noise3(q * 1.3, p.seed ^ 33) + 0.3 * grain;
    let low = smoothstep(1.6, 0.1, q.y) * 0.25;
    let moss = smoothstep(0.15, 0.95, damp + low + 0.22);
    c = mix3(c, MOSS, (moss * p.moss).clamp(0.0, 0.95));
    if kind == Kind::Stub {
        c = mix3(c, BROKEN, 0.6);
    }
    let shade = 0.2 + 0.8 * open;
    let tone = shade * (1.0 + 0.2 * grain);
    c.map(|x| x * tone)
}
