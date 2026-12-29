//! ใบบนกิ่งเล็ก และม่านเถาที่ห้อยจากพุ่ม

use crate::TreeParams;
use crate::atlas::Cell;
use crate::cards::{CROWN, Card};
use crate::math::{Rng, UP, V3, mix, noise3, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::Shot;
use crate::twigs::Anchor;

pub fn canopy(anchors: &[Anchor], shot: &Shot, p: &TreeParams) -> Mesh {
    let mut mesh = Mesh::default();
    let mut rng = Rng::new(p.seed ^ 0x1EAF);
    for a in anchors {
        let mut left = p.leaves * 2.1;
        while left > 0.0 {
            let on = rng.unit() < left;
            left -= 1.0;
            if !on || hides_trunk(shot, a.p) {
                continue;
            }
            let size = rng.range(0.55, 0.9) * p.leaf_size;
            let axis = (a.dir * 0.7 + rng.dir() * 0.7 + UP * 0.1).norm();
            let cell = if rng.unit() < 0.5 {
                Cell::SprigA
            } else {
                Cell::SprigB
            };
            let color = leaf_color(&mut rng, a.p, p);
            Card {
                droop: size * 0.22,
                ..Card::new(a.p, axis, size, cell, color)
            }
            .put(&mut mesh, &mut rng);
        }
    }
    vines(&mut mesh, &mut rng, anchors, shot, p);
    mesh
}

/// ม่านเถาที่ห้อยจากพุ่ม
fn vines(mesh: &mut Mesh, rng: &mut Rng, anchors: &[Anchor], shot: &Shot, p: &TreeParams) {
    if anchors.is_empty() {
        return;
    }
    let count = (760.0 * p.vines) as usize;
    for _ in 0..count {
        let a = anchors[(rng.next_u32() as usize) % anchors.len()];
        let front = smoothstep(0.0, 2.5, a.p.z);
        if a.p.y < 5.0 || rng.unit() < 0.45 * front {
            continue;
        }
        let long = rng.range(1.6, 6.5) * rng.range(0.6, 1.1) * mix(1.0, 0.6, front);
        let size = rng.range(0.5, 0.72) * p.leaf_size.sqrt();
        let bright = leaf_color(rng, a.p, p);
        rope(mesh, rng, a.p, (long, size), bright, |q| {
            q.y > 1.4 && !hides_trunk(shot, q)
        });
    }
}

/// เถาหนึ่งเส้น ห้อยลงไปเรื่อย ๆ จนยาวครบ หรือถึงจุดที่ free บอกว่าไม่ว่าง
pub fn rope(
    mesh: &mut Mesh,
    rng: &mut Rng,
    from: V3,
    (long, size): (f32, f32),
    mut bright: [f32; 3],
    free: impl Fn(V3) -> bool,
) {
    let mut q = from;
    let mut run = 0.0;
    while run < long && free(q) {
        let sway = v3(rng.range(-0.05, 0.05), 0.0, rng.range(-0.05, 0.05));
        let axis = (sway * 1.5 - UP).norm();
        // ปลายเถาอ่อนกว่า สีจึงสว่างขึ้นทีละน้อย
        bright = bright.map(|c| c * 1.012);
        let wide = size * mix(1.0, 0.7, run / long);
        Card {
            wide,
            ..Card::new(q, axis, size, Cell::Strand, bright)
        }
        .put(mesh, rng);
        let step = size * 0.82;
        q += axis * step;
        run += step;
    }
}

/// ใบที่จะบังลำต้นและง่ามใหญ่เมื่อมองจากมุมเดียวกับภาพ
pub fn hides_trunk(shot: &Shot, p: V3) -> bool {
    if p.z < 0.7 {
        return false;
    }
    let (x, y) = shot.project(p);
    let off = (x - 1010.0).abs();
    (y > 235.0 && off < 260.0) || (y > 440.0 && off < 640.0)
}

pub fn leaf_color(rng: &mut Rng, p: V3, params: &TreeParams) -> [f32; 3] {
    let out = ((p - CROWN).len() / 9.0).min(1.0);
    let clump = 0.5 + 0.7 * noise3(p * 0.55, params.seed ^ 71);
    let light = mix(0.42, 1.12, (0.5 * out + 0.5 * clump).clamp(0.0, 1.0)) * rng.range(0.8, 1.2);
    let gold = (0.5 * params.leaf_tone + 0.25 * clump + rng.range(-0.12, 0.2)).clamp(0.0, 1.0);
    [
        mix(0.58, 1.12, gold) * light,
        mix(0.90, 1.06, gold) * light,
        mix(0.42, 0.20, gold) * light,
    ]
}
