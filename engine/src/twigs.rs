//! กิ่งเล็กที่แตกจากกิ่งใหญ่ และจุดที่จะติดใบ

use crate::TreeParams;
use crate::leaves::hides_trunk;
use crate::math::{Rng, UP, V3, v3};
use crate::mesh::Mesh;
use crate::skeleton::{Knot, Limb, Shot};
use crate::traced::Kind;

/// จุดติดใบหนึ่งช่อ
#[derive(Clone, Copy)]
pub struct Anchor {
    pub p: V3,
    pub dir: V3,
}

/// กิ่งด้านล่างในภาพโล่ง ไม่มีกิ่งเล็ก จึงเริ่มแตกเหนือความสูงนี้
const CROWN_FROM: f32 = 7.6;
const BARE_WITHIN: f32 = 9.0;
const TWIG_COLOR: [f32; 3] = [0.72, 0.68, 0.52];

pub fn grow(mesh: &mut Mesh, limbs: &[Limb], shot: &Shot, p: &TreeParams) -> Vec<Anchor> {
    let rng = Rng::new(p.seed ^ 0x7A11);
    let mut g = Grower {
        mesh,
        rng,
        anchors: Vec::new(),
        detail: p.detail,
    };
    for limb in limbs
        .iter()
        .filter(|l| matches!(l.kind, Kind::Limb | Kind::Guess))
    {
        let n = limb.path.len();
        let mut wait = g.rng.range(0.2, 0.9);
        for i in 1..n {
            let (a, b) = (limb.path[i - 1], limb.path[i]);
            wait -= (b.p - a.p).len();
            let open = b.p.y > CROWN_FROM || b.p.x.abs() > BARE_WITHIN || b.p.z < -5.0;
            if wait > 0.0 || b.r > 0.26 || !open || hides_trunk(shot, b.p) {
                continue;
            }
            wait = g.rng.range(0.45, 1.15) / p.twigs.max(0.05);
            let axis = (b.p - a.p).norm();
            let around = (g.rng.dir() - axis * 0.2).norm();
            let dir = axis * 0.45 + around * 0.85 + UP * 0.45;
            let long = g.rng.range(1.0, 2.4);
            g.branch(b.p, dir, long, (b.r * 0.4).clamp(0.012, 0.045));
        }
        // ปลายกิ่งแตกต่อเป็นพุ่ม
        if n > 1 && p.twigs > 0.0 {
            let (a, b) = (limb.path[n - 2], limb.path[n - 1]);
            let axis = (b.p - a.p).norm();
            for _ in 0..4 {
                let dir = axis + g.rng.dir() * 0.75 + UP * 0.2;
                let long = g.rng.range(1.4, 2.8);
                g.branch(b.p, dir, long, (b.r * 0.7).clamp(0.012, 0.05));
            }
        }
    }
    g.anchors
}

struct Grower<'a> {
    mesh: &'a mut Mesh,
    rng: Rng,
    anchors: Vec<Anchor>,
    detail: f32,
}

impl Grower<'_> {
    fn sides(&self, base: f32) -> u32 {
        (base * self.detail).round().max(3.0) as u32
    }

    fn branch(&mut self, from: V3, dir: V3, long: f32, r: f32) {
        let path = wander(&mut self.rng, from, dir, long, r, 8);
        let (thick, thin) = (self.sides(6.0), self.sides(4.0));
        self.mesh.tube(&path, thick, 1.2, TWIG_COLOR);
        for (i, w) in path.windows(2).enumerate().skip(2) {
            let axis = (w[1].p - w[0].p).norm();
            let dir = axis * 0.6 + self.rng.dir() * 0.9 + v3(0.0, 0.1, 0.0);
            let long = self.rng.range(0.5, 1.15) * (1.15 - i as f32 * 0.06);
            let sub = wander(
                &mut self.rng,
                w[1].p,
                dir,
                long,
                (w[1].r * 0.6).max(0.005),
                5,
            );
            self.mesh.tube(&sub, thin, 0.9, TWIG_COLOR);
            for k in [2, 3, 4] {
                self.anchors.push(Anchor {
                    p: sub[k].p,
                    dir: (sub[k].p - sub[k - 1].p).norm(),
                });
            }
        }
    }
}

/// เส้นทางเดินคดเคี้ยว ปลายเรียวและโน้มลงเล็กน้อย
fn wander(rng: &mut Rng, from: V3, dir: V3, long: f32, r: f32, parts: usize) -> Vec<Knot> {
    let step = long / (parts - 1) as f32;
    let mut d = dir.norm();
    let mut p = from;
    (0..parts)
        .map(|i| {
            let t = i as f32 / (parts - 1) as f32;
            let k = Knot {
                p,
                r: r * (1.0 - 0.75 * t),
            };
            d = (d + rng.dir() * 0.33 - UP * (0.12 * t)).norm();
            p += d * step;
            k
        })
        .collect()
}
