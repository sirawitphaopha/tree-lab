//! ป่ารอบลาน ต้นไม้หลายชนิด ทรง ความสูง สีเปลือก และใบไม่เหมือนกัน แต่ยังเห็นท้องฟ้าเหนือยอด

mod evergreen;
mod kinds;
#[cfg(test)]
mod tests;

use crate::FloorParams;
use crate::atlas::Cell;
use crate::cards::Card;
use crate::math::{Rng, UP, V3, mix, v3};
use crate::mesh::Mesh;
use crate::terrain;
use kinds::{ALL, Plot};

const TAU: f32 = std::f32::consts::TAU;

fn around(rng: &mut Rng, near: f32, far: f32, spread: f32, relief: f32) -> V3 {
    let a = rng.range(0.0, TAU);
    let r = near + (far - near) * rng.unit().powf(spread);
    terrain::at(a.cos() * r, a.sin() * r, relief)
}

/// คืนใบกับลำต้นแยกก้อน
pub fn ring(p: &FloorParams) -> (Mesh, Mesh) {
    let mut leaves = Mesh::default();
    let mut trunks = Mesh::default();
    let mut rng = Rng::new(p.seed ^ 0x7E);
    let mut taken: Vec<(V3, f32)> = Vec::new();
    for i in 0..(118.0 * p.forest) as usize {
        // ลองหลายจุดแล้วเอาจุดที่ห่างต้นอื่นที่สุด ป่าไม่กระจุกและไม่เป็นแถว
        let q = (0..6)
            .map(|_| around(&mut rng, 26.5, 53.0, 0.9, p.relief))
            .max_by(|a, b| room(&taken, *a).total_cmp(&room(&taken, *b)))
            .unwrap_or_default();
        // ชนิดเดียวกันขึ้นเป็นหย่อม แถบความหลากหลายต่ำสุดเหลือชนิดเดียว
        let kind = if rng.unit() < p.variety {
            let patch = crate::math::noise3(q * 0.045, p.seed ^ 0x51) * 0.5 + 0.5;
            let pick = patch * 0.35 + rng.unit() * 0.95 - 0.15;
            ALL[((pick * ALL.len() as f32) as usize).min(ALL.len() - 1)]
        } else {
            ALL[0]
        };
        let mut plot = Plot {
            leaves: &mut leaves,
            trunks: &mut trunks,
            rng: Rng::new(crate::math::scramble(
                p.seed ^ (i as u32).wrapping_mul(0x9E37),
            )),
            at: q,
            seed: p.seed ^ i as u32,
        };
        let wide = kind(&mut plot);
        taken.push((q, wide));
    }
    hedge(&mut leaves, p);
    (leaves, trunks)
}

/// ไม้ชนิดเดียวต้นเดียว ปลูกที่จุดกลาง คืนใบกับลำต้น
pub fn single(kind: usize, seed: u32) -> (Mesh, Mesh) {
    let (mut leaves, mut trunks) = (Mesh::default(), Mesh::default());
    if let Some(grow) = ALL.get(kind) {
        grow(&mut Plot {
            leaves: &mut leaves,
            trunks: &mut trunks,
            rng: Rng::new(crate::math::scramble(seed)),
            at: V3::default(),
            seed,
        });
    }
    (leaves, trunks)
}

fn room(taken: &[(V3, f32)], q: V3) -> f32 {
    taken
        .iter()
        .map(|(o, r)| (*o - q).len() - r)
        .fold(8.0, f32::min)
}

/// พุ่มเตี้ยกับไม้ชั้นล่าง ปิดแนวที่พื้นดินชนกับป่า
fn hedge(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x4ED6);
    for _ in 0..(5200.0 * p.forest) as usize {
        let q = around(&mut rng, 25.0, 50.0, 0.9, p.relief);
        let axis = (UP + rng.dir() * 0.55).norm();
        let size = rng.range(0.9, 2.3);
        let tone = rng.range(0.10, 0.5);
        let cell = match rng.next_u32() % 5 {
            0 | 1 => Cell::Ground,
            2 => Cell::Fern,
            3 => Cell::SprigA,
            _ => Cell::SprigB,
        };
        let base = q + UP * rng.range(-0.25, 1.7) * rng.unit();
        let inward = v3(-q.x, 0.0, -q.z).norm();
        let gold = rng.unit() * p.variety;
        Card {
            droop: size * 0.2,
            light: Some((UP + inward * 0.6).norm()),
            ..Card::new(
                base,
                axis,
                size,
                cell,
                [
                    mix(0.62, 0.95, gold) * tone,
                    tone,
                    mix(0.36, 0.26, gold) * tone,
                ],
            )
        }
        .put(mesh, &mut rng);
    }
}
