//! ของที่ขึ้นบนต้นไม้ เฟิร์น มอสฟู พืชเล็ก กล้วยไม้ ฝอยลม เห็ดหิ้ง

use crate::TreeParams;
use crate::atlas::Cell;
use crate::cards::Card;
use crate::field::Field;
use crate::math::{Rng, UP, V3, mix, noise3, v3};
use crate::mesh::Mesh;
use crate::props;
use crate::skeleton::Limb;
use crate::traced::Kind;

const TAU: f32 = std::f32::consts::TAU;

/// จุดบนกิ่งพร้อมทิศขึ้นที่ตั้งฉากกับกิ่ง
#[derive(Clone, Copy)]
pub struct Perch {
    pub p: V3,
    pub up: V3,
    pub axis: V3,
    pub r: f32,
}

/// จุดบนหลังกิ่งที่น้ำขัง ของพวกนี้ชอบขึ้น
pub fn perches(limbs: &[Limb]) -> Vec<Perch> {
    let mut out = Vec::new();
    for l in limbs.iter().filter(|l| l.kind != Kind::Root) {
        let n = l.path.len();
        for i in 4..n.saturating_sub(4) {
            let k = l.path[i];
            let axis = (l.path[i + 1].p - l.path[i - 1].p).norm();
            if !(0.06..0.55).contains(&k.r) || axis.y.abs() > 0.88 || !(2.4..14.5).contains(&k.p.y)
            {
                continue;
            }
            let up = (UP - axis * axis.y).norm();
            out.push(Perch {
                p: k.p + up * (k.r * 0.93),
                up,
                axis,
                r: k.r,
            });
        }
    }
    out
}

/// สุ่มจุดที่ห่างกันพอ ไม่ขึ้นซ้อนที่เดียว
fn scatter<'a>(spots: &'a [Perch], rng: &mut Rng, want: usize, apart: f32) -> Vec<&'a Perch> {
    let mut taken: Vec<&Perch> = Vec::new();
    if spots.is_empty() {
        return taken;
    }
    for _ in 0..want * 6 {
        if taken.len() >= want {
            break;
        }
        let s = &spots[rng.next_u32() as usize % spots.len()];
        if taken.iter().all(|t| (t.p - s.p).len() >= apart) {
            taken.push(s);
        }
    }
    taken
}

pub fn ferns(mesh: &mut Mesh, spots: &[Perch], p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0xFE27);
    for (i, s) in scatter(spots, &mut rng, (120.0 * p.ferns) as usize, 0.4)
        .into_iter()
        .enumerate()
    {
        if s.r > 0.17 && i % 9 == 2 {
            birds_nest(mesh, &mut rng, s)
        } else {
            clump(mesh, &mut rng, s)
        }
    }
}

/// กอเฟิร์นใบฝอย โค้งห้อยออกรอบกอ
pub fn clump(mesh: &mut Mesh, rng: &mut Rng, s: &Perch) {
    let big = rng.range(0.22, 0.95) * mix(0.7, 1.05, (s.r / 0.3).min(1.0));
    let count = 8 + (rng.unit() * 8.0) as usize;
    for i in 0..count {
        let a = (i as f32 + rng.unit() * 0.7) / count as f32 * TAU;
        let out = v3(a.cos(), 0.0, a.sin());
        let axis = (s.up * rng.range(0.55, 1.2) + out * rng.range(0.6, 1.0)).norm();
        let tall = big * rng.range(0.7, 1.05);
        let tone = rng.range(0.6, 1.1);
        Card {
            wide: tall * 0.5,
            droop: tall * rng.range(0.45, 0.85),
            side: Some(axis.cross(UP).norm()),
            light: Some((UP * 0.8 + out * 0.5).norm()),
            parts: 7,
            ..Card::new(s.p, axis, tall, Cell::Fern, [0.88 * tone, tone, 0.8 * tone])
        }
        .put(mesh, rng);
    }
}

/// เฟิร์นข้าหลวง ใบยาวแข็งชูเป็นกระถาง
pub fn birds_nest(mesh: &mut Mesh, rng: &mut Rng, s: &Perch) {
    let big = rng.range(0.65, 1.0);
    for i in 0..15 {
        let a = i as f32 * 2.4 + rng.range(-0.2, 0.2);
        let out = v3(a.cos(), 0.0, a.sin());
        let lean = 0.25 + 0.06 * i as f32;
        let axis = (s.up + out * lean).norm();
        let tall = big * rng.range(0.75, 1.05);
        let tone = rng.range(0.75, 1.15);
        Card {
            wide: tall * 0.3,
            droop: tall * 0.3 * lean,
            side: Some(axis.cross(out.cross(UP).cross(axis)).norm()),
            light: Some((UP * 0.7 + out * 0.6).norm()),
            parts: 6,
            ..Card::new(
                s.p + out * 0.04,
                axis,
                tall,
                Cell::Strap,
                [0.95 * tone, 1.05 * tone, 0.7 * tone],
            )
        }
        .put(mesh, rng);
    }
}

pub fn epiphytes(mesh: &mut Mesh, spots: &[Perch], p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0xE91F);
    for s in scatter(spots, &mut rng, (330.0 * p.epiphytes) as usize, 0.13) {
        epiphyte(mesh, &mut rng, s);
    }
}

/// ต้นอ่อน วัชพืช หรือหญ้าหนึ่งกอที่งอกบนหลังกิ่ง
pub fn epiphyte(mesh: &mut Mesh, rng: &mut Rng, s: &Perch) {
    let slide = s.axis.cross(s.up) * (rng.range(-0.6, 0.6) * s.r);
    let base = s.p + slide - s.up * (slide.len() * 0.35);
    let (cell, tall) = match rng.next_u32() % 5 {
        0 | 1 => (Cell::Weed, rng.range(0.08, 0.24)),
        2 => (Cell::Grass, rng.range(0.10, 0.26)),
        3 => (Cell::SprigA, rng.range(0.14, 0.36)),
        _ => (Cell::Ground, rng.range(0.10, 0.22)),
    };
    let tone = rng.range(0.6, 1.15);
    for fan in 0..3 {
        let a = fan as f32 * 1.05 + s.p.x * 7.0;
        let side = (s.axis * a.cos() + s.axis.cross(s.up) * a.sin()).norm();
        let axis = (s.up + UP * 0.4 + rng.dir() * 0.25).norm();
        Card {
            side: Some(side),
            light: Some((s.up + UP * 0.4).norm()),
            ..Card::new(base, axis, tall, cell, [0.85 * tone, tone, 0.58 * tone])
        }
        .put(mesh, rng);
    }
}

pub fn orchids(mesh: &mut Mesh, spots: &[Perch], p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0x0AC1);
    let low: Vec<Perch> = spots
        .iter()
        .filter(|s| s.p.y < 9.0 && s.r > 0.1)
        .copied()
        .collect();
    for s in scatter(&low, &mut rng, (30.0 * p.orchids) as usize, 0.8) {
        orchid(mesh, &mut rng, s);
    }
}

/// กล้วยไม้หนึ่งกอ ช่อดอกโน้มออกข้างกิ่ง
pub fn orchid(mesh: &mut Mesh, rng: &mut Rng, s: &Perch) {
    let tall = rng.range(0.34, 0.6);
    let out = s.axis.cross(s.up) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
    for lean in [0.15f32, 0.7] {
        let axis = (s.up + out * lean).norm();
        Card {
            side: Some(s.axis),
            light: Some((s.up + out).norm()),
            droop: tall * 0.16,
            parts: 4,
            ..Card::new(s.p, axis, tall, Cell::Orchid, [1.0; 3])
        }
        .put(mesh, rng);
    }
}

pub fn beards(mesh: &mut Mesh, spots: &[Perch], p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0xBEA2);
    for s in scatter(spots, &mut rng, (420.0 * p.beard) as usize, 0.1) {
        beard(mesh, &mut rng, s);
    }
}

/// ฝอยลมหนึ่งกระจุกห้อยจากท้องกิ่ง
pub fn beard(mesh: &mut Mesh, rng: &mut Rng, s: &Perch) {
    let slide = s.axis.cross(s.up) * (rng.range(-0.75, 0.75) * s.r);
    let base = s.p - s.up * (s.r * 1.8) + slide + s.up * (slide.len() * 0.5);
    let tall = rng.range(0.16, 0.75) * mix(0.6, 1.0, (s.r / 0.25).min(1.0));
    let tone = rng.range(0.6, 1.05);
    for turn in [0.0f32, 1.4] {
        let side = (s.axis * turn.cos() + s.axis.cross(s.up) * turn.sin()).norm();
        let axis = (rng.dir() * 0.06 - UP).norm();
        Card {
            wide: tall * 0.55,
            side: Some(side),
            light: Some((UP + side.cross(UP) * 0.6).norm()),
            ..Card::new(base, axis, tall, Cell::Beard, [tone, tone, tone * 0.9])
        }
        .put(mesh, rng);
    }
}

/// เห็ดหิ้งซ้อนเป็นชั้นบนลำต้นและโคนกิ่งใหญ่
pub fn brackets(mesh: &mut Mesh, field: &Field, p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0x5E1F);
    for _ in 0..(15.0 * p.brackets) as usize {
        let turn = rng.range(0.0, TAU);
        let low = rng.range(0.3, 3.0);
        shelf(mesh, &mut rng, turn, low, |dir, y| {
            // ยิงจากข้างนอกเข้าหาแกนต้นจนชนผิวไม้
            let mut far = 2.6;
            for _ in 0..60 {
                let d = field.union(dir * far + UP * y);
                if d < 0.004 || far < 0.1 {
                    break;
                }
                far -= d.clamp(0.004, 0.2);
            }
            let q = dir * far + UP * y;
            let n = field.slope(q, 0.03);
            let sound = far >= 0.2 && n.y.abs() <= 0.42 && n.dot(dir) >= 0.5;
            sound.then_some((q, n))
        });
    }
}

/// เห็ดหิ้งหนึ่งกอ รอบทิศ turn สูงราว low · bark บอกจุดบนผิวไม้กับทิศผิว ไม่มีผิวให้เกาะคืน None
pub fn shelf(
    mesh: &mut Mesh,
    rng: &mut Rng,
    turn: f32,
    low: f32,
    bark: impl Fn(V3, f32) -> Option<(V3, V3)>,
) {
    let tone = rng.range(0.7, 1.2);
    // กอหนึ่งมีดอกใหญ่กลางกอ ดอกเล็กรอบ ๆ ไม่เรียงเป็นขั้นบันได
    let grown = rng.range(0.6, 1.25);
    for _ in 0..4 + (rng.unit() * 8.0) as usize {
        let (side, up) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let a = turn + side * 0.34;
        let dir = v3(a.cos(), 0.0, a.sin());
        let Some((q, n)) = bark(dir, low + up * 0.24) else {
            continue;
        };
        let middle = 1.0 - 0.62 * (side * side + up * up).min(1.0);
        let wide = grown * middle * rng.range(0.07, 0.135);
        props::bracket(mesh, q, n, wide, tone * rng.range(0.85, 1.15));
    }
}

/// ก้อนมอสฟูบนผิวไม้ที่หันขึ้น เลือกจุดจากผิวจริงที่ปั้นแล้ว
pub fn moss(mesh: &mut Mesh, bark: &Mesh, p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0x3055);
    let n = bark.vertex_count() as usize;
    if n == 0 {
        return;
    }
    let at = |list: &[f32], i: usize| v3(list[i * 3], list[i * 3 + 1], list[i * 3 + 2]);
    let mut left = (17_000.0 * p.tufts) as usize;
    for _ in 0..left * 9 {
        if left == 0 {
            break;
        }
        let i = rng.next_u32() as usize % n;
        let (q, face) = (at(&bark.positions, i), at(&bark.normals, i));
        let damp = noise3(q * 1.3, p.seed ^ 33) + 0.4 * noise3(q * 4.0, p.seed ^ 34);
        let dark = bark.colors[i * 3 + 1] < 0.22;
        if face.y < 0.12 || q.y < 0.05 || dark || damp < 0.3 - 0.6 * face.y {
            continue;
        }
        left -= 1;
        let axis = (face * 0.75 + UP * 0.35 + rng.dir() * 0.45).norm();
        // กลางหย่อมมอสฟูหนา ขอบหย่อมบาง
        let size = rng.range(0.045, 0.10) * mix(0.8, 1.7, (damp + 0.2).clamp(0.0, 1.0));
        let tone = rng.range(0.55, 1.15);
        Card {
            wide: size * 1.8,
            light: Some((face + UP * 0.3).norm()),
            parts: 1,
            ..Card::new(
                q - face * 0.012,
                axis,
                size,
                Cell::Moss,
                [0.95 * tone, 1.05 * tone, 0.65 * tone],
            )
        }
        .put(mesh, &mut rng);
    }
}
