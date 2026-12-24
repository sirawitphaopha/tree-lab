//! ปั้นผิวตรงง่ามกิ่งเป็นเนื้อชิ้นเดียว โดยเดินหาผิวในตารางสามมิติ (surface nets)

use std::collections::{HashMap, HashSet};

use crate::TreeParams;
use crate::field::{Field, Near};
use crate::math::{V3, mix, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::Limb;
use crate::traced::Kind;
use crate::wood::{Crowd, Wrap, tint};

/// ช่องตารางของงานละเอียดกับงานหยาบ เมตร
const FINE: f32 = 0.06;
const ROUGH: f32 = 0.115;
/// จำนวนช่องต่อด้านของกล่อง
const B: i32 = 8;
/// ง่ามของกิ่งที่เล็กกว่านี้ใช้ท่อธรรมดาพอ ตารางหยาบไปสำหรับกิ่งเล็ก
const THICK: f32 = 0.12;

type Id = [i32; 3];

/// บริเวณที่กิ่งใหญ่เชื่อมกัน
pub struct Region {
    blocks: HashSet<Id>,
    /// ขนาดช่องตาราง
    h: f32,
}

fn grid(p: V3, size: f32) -> Id {
    [p.x, p.y, p.z].map(|v| (v / size).floor() as i32)
}

fn corner(id: Id, size: f32) -> V3 {
    v3(id[0] as f32, id[1] as f32, id[2] as f32) * size
}

impl Region {
    pub fn find(field: &Field, limbs: &[Limb], detail: f32, rough: bool) -> Self {
        let h = if rough { ROUGH } else { FINE / detail };
        let block = h * B as f32;
        let mut blocks = HashSet::new();
        for (id, limb) in limbs.iter().enumerate() {
            for k in &limb.path {
                let (crowd, other) = Crowd::around(field, k, id as u32);
                if !matches!(crowd, Crowd::Joined) || k.r.max(other) < THICK {
                    continue;
                }
                let pad = k.r + 0.16;
                let (lo, hi) = (
                    grid(k.p - v3(pad, pad, pad), block),
                    grid(k.p + v3(pad, pad, pad), block),
                );
                for z in lo[2]..=hi[2] {
                    for y in lo[1].max(-1)..=hi[1] {
                        for x in lo[0]..=hi[0] {
                            blocks.insert([x, y, z]);
                        }
                    }
                }
            }
        }
        Region { blocks, h }
    }

    pub fn holds(&self, p: V3) -> bool {
        self.blocks.contains(&grid(p, self.h * B as f32))
    }
}

struct Spot {
    p: V3,
    n: V3,
    open: f32,
}

pub fn skin(
    mesh: &mut Mesh,
    field: &Field,
    region: &Region,
    limbs: &[Limb],
    wraps: &[Wrap],
    p: &TreeParams,
) {
    let mut order: Vec<Id> = region.blocks.iter().copied().collect();
    order.sort_unstable();
    let mut cells: HashMap<Id, u32> = HashMap::new();
    let mut spots: Vec<Spot> = Vec::new();
    // ขอบตารางที่ผิวตัดผ่าน จุดเริ่ม แกน และทิศที่ออกนอกเนื้อ
    let mut edges: Vec<(Id, usize, bool)> = Vec::new();
    for b in order {
        walk(field, b, region.h, &mut cells, &mut spots, &mut edges);
    }

    // รากกินพื้นที่ลำต้นได้เฉพาะที่ยื่นออกไปชัด ๆ ลายลำต้นจึงยาวลงถึงโคน
    let handicap = |limb: u32| {
        if limbs[limb as usize].kind == Kind::Root {
            0.16
        } else {
            0.0
        }
    };
    let mut made: HashMap<(u32, u32, i32), u32> = HashMap::new();
    for (at, axis, outward) in edges {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let around = [(-1, -1), (0, -1), (0, 0), (-1, 0)].map(|(da, db)| {
            let mut c = at;
            c[a] += da;
            c[b] += db;
            cells.get(&c).copied()
        });
        let [Some(i), Some(j), Some(k), Some(l)] = around else {
            continue;
        };
        let quad = if outward { [i, j, k, l] } else { [l, k, j, i] };
        let mid = quad
            .iter()
            .fold(V3::default(), |s, &q| s + spots[q as usize].p)
            * 0.25;
        let rank = |n: &Near| handicap(n.limb) + start_cap(n);
        let Some((owner, _)) = field.owner(mid, rank) else {
            continue;
        };
        let wrap = &wraps[owner.limb as usize];
        let path = &limbs[owner.limb as usize].path;
        let kind = limbs[owner.limb as usize].kind;
        let mut first = None;
        let ids = quad.map(|q| {
            let s = &spots[q as usize];
            let near = field
                .owner(s.p, |n| if n.limb == owner.limb { -50.0 } else { 0.0 })
                .map_or(owner, |(n, _)| n);
            let mut uv = wrap.place(path, s.p, near);
            // มุมที่ข้ามรอยต่อด้านหลังกิ่ง ต้องนับรอบต่อ ไม่ย้อนกลับไปศูนย์
            let start = *first.get_or_insert(uv[0]);
            let turns = ((start - uv[0]) / wrap.repeats).round();
            uv[0] += turns * wrap.repeats;
            *made
                .entry((q, owner.limb, turns as i32))
                .or_insert_with(|| {
                    // สันร่องเข้มตรงรอยที่สองกิ่งมาชนกัน ต้นไม้จริงมีสันแบบนี้ และช่วยกลืนรอยต่อของลาย
                    let lead = field.owner(s.p, rank).map_or(1.0, |(_, lead)| lead);
                    let ridge = mix(0.42, 1.0, smoothstep(0.0, 0.09, lead));
                    let color = tint(s.p, s.n, s.open, kind, p).map(|c| c * ridge);
                    mesh.push(s.p, s.n, uv, color)
                })
        });
        mesh.tri(ids[0], ids[1], ids[2]);
        mesh.tri(ids[0], ids[2], ids[3]);
    }
}

/// โคนกิ่งที่จมในกิ่งแม่ ให้ลายของกิ่งแม่คลุมแทน แต้มต่อหมดไปเมื่อพ้นโคนราวหนึ่งรัศมี
fn start_cap(n: &Near) -> f32 {
    let along = mix(n.from as f32, n.to as f32, n.t);
    0.45 * (1.0 - along / 5.0).max(0.0)
}

/// เดินในกล่องหนึ่งกล่อง เก็บจุดบนผิวและขอบที่ผิวตัดผ่าน
fn walk(
    field: &Field,
    block: Id,
    h: f32,
    cells: &mut HashMap<Id, u32>,
    spots: &mut Vec<Spot>,
    edges: &mut Vec<(Id, usize, bool)>,
) {
    let size = h * B as f32;
    let from = corner(block, size);
    let half = size * 0.5;
    if field.union(from + v3(half, half, half)).abs() > size * 1.05 {
        return;
    }
    let n = (B + 1) as usize;
    let mut value = vec![f32::NAN; n * n * n];
    let at = |x: usize, y: usize, z: usize| x + n * (y + n * z);
    // กล่องย่อยที่ผิวไม่มีทางผ่าน ใส่ค่ากลางกล่องแทนการคิดทุกจุด
    let part = B as usize / 2;
    for i in 0..8 {
        let o = [i & 1, i >> 1 & 1, i >> 2 & 1].map(|v| v * part);
        let mid = from + v3(o[0] as f32, o[1] as f32, o[2] as f32) * h + v3(half, half, half) * 0.5;
        let d = field.union(mid);
        let skip = d.abs() > half * 1.15;
        for z in o[2]..=o[2] + part {
            for y in o[1]..=o[1] + part {
                for x in o[0]..=o[0] + part {
                    let v = &mut value[at(x, y, z)];
                    if skip {
                        // จุดที่คิดจริงไว้แล้วแม่นกว่า ห้ามทับ
                        if v.is_nan() {
                            *v = d;
                        }
                    } else {
                        *v = field.union(from + v3(x as f32, y as f32, z as f32) * h);
                    }
                }
            }
        }
    }
    let base = block.map(|v| v * B);
    let side = B as usize;
    for z in 0..side {
        for y in 0..side {
            for x in 0..side {
                let id = [base[0] + x as i32, base[1] + y as i32, base[2] + z as i32];
                let here = value[at(x, y, z)];
                for (axis, next) in [at(x + 1, y, z), at(x, y + 1, z), at(x, y, z + 1)]
                    .into_iter()
                    .enumerate()
                {
                    if (here < 0.0) != (value[next] < 0.0) {
                        edges.push((id, axis, here < 0.0));
                    }
                }
                let corners: [f32; 8] = std::array::from_fn(|i| {
                    value[at(x + (i & 1), y + (i >> 1 & 1), z + (i >> 2 & 1))]
                });
                if let Some(local) = crossing(&corners) {
                    let mut p = corner(id, h) + local * h;
                    p = p - lean(&corners) * field.union(p).clamp(-h, h);
                    let n = field.slope(p, 0.022);
                    cells.insert(id, spots.len() as u32);
                    spots.push(Spot {
                        p,
                        n,
                        open: field.openness(p, n),
                    });
                }
            }
        }
    }
}

/// ทิศผิวคร่าว ๆ จากค่ามุมทั้งแปด
fn lean(c: &[f32; 8]) -> V3 {
    let gap = |bit: usize| {
        (0..8)
            .map(|i| if i & bit == 0 { -c[i] } else { c[i] })
            .sum::<f32>()
    };
    v3(gap(1), gap(2), gap(4)).norm()
}

/// จุดกึ่งกลางของรอยตัดทั้งหมดในช่องเดียว ไม่มีรอยตัดคืนว่าง
fn crossing(c: &[f32; 8]) -> Option<V3> {
    let mut sum = V3::default();
    let mut count = 0.0;
    for i in 0..8usize {
        for bit in [1, 2, 4] {
            let j = i | bit;
            if j == i || (c[i] < 0.0) == (c[j] < 0.0) {
                continue;
            }
            let t = c[i] / (c[i] - c[j]);
            let p = v3((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32);
            let step = match bit {
                1 => v3(t, 0.0, 0.0),
                2 => v3(0.0, t, 0.0),
                _ => v3(0.0, 0.0, t),
            };
            sum += p + step;
            count += 1.0;
        }
    }
    (count > 0.0).then(|| sum * (1.0 / count))
}
