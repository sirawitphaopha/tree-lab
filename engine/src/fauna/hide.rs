//! หนังผืนเดียวทั้งตัว จำว่าแต่ละจุดขยับตามข้อไหนเท่าไหร่ แล้วปลูกขนสั้นบนผิว

use super::clay::{Clay, hair};
use super::rig::Bone;
use crate::math::{Rng, UP, V3, smoothstep, v3};
use crate::mesh::Mesh;

/// ความละเอียดและขนของสัตว์แต่ละชนิด
pub struct Hide {
    /// ช่องตารางตอนลอกผิว เมตร
    pub step: f32,
    /// ข้อพับยืดผิวกว้างแค่ไหน เมตร
    pub fold: f32,
    pub hairs: usize,
    pub long: f32,
}

/// น้ำหนักสองข้อของจุดหนึ่ง ข้อหลัก ข้อรอง และส่วนของข้อรอง
#[derive(Clone, Copy)]
struct Grip {
    main: usize,
    side: usize,
    share: f32,
}

impl Grip {
    /// เก็บในช่องพิกัดภาพ ตัวสัตว์ไม่ใช้ภาพลาย
    fn pack(self) -> [f32; 2] {
        [(self.main + 64 * self.side) as f32, self.share]
    }
}

fn grip(bones: &[Bone], p: V3, fold: f32) -> Grip {
    let far = |i: usize| {
        bones[i]
            .lumps
            .iter()
            .map(|l| l.dist(p))
            .fold(f32::MAX, f32::min)
    };
    let main = (0..bones.len())
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))
        .unwrap_or(0);
    // ผิวยืดระหว่างชิ้นที่ต่อกันจริงเท่านั้น ขาซ้ายไม่ดึงขาขวา
    let joined = |i: &usize| bones[*i].parent == Some(main) || bones[main].parent == Some(*i);
    let side = (0..bones.len())
        .filter(joined)
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))
        .unwrap_or(main);
    let gap = far(side) - far(main);
    Grip {
        main,
        side,
        share: 0.5 * smoothstep(fold, 0.0, gap),
    }
}

pub fn sew(bones: &[Bone], h: &Hide) -> Mesh {
    let lumps: Vec<_> = bones.iter().flat_map(|b| b.lumps.iter().copied()).collect();
    let tint = |g: Grip, p: V3, n: V3| {
        let (a, b) = ((bones[g.main].paint)(p, n), (bones[g.side].paint)(p, n));
        crate::math::mix3(a, b, g.share)
    };
    let mut skin = Mesh::default();
    Clay { lumps: &lumps }.skin(&mut skin, h.step, |p, n| tint(grip(bones, p, h.fold), p, n));
    let bare = skin.vertex_count() as usize;
    let at = |l: &[f32], i: usize| v3(l[i * 3], l[i * 3 + 1], l[i * 3 + 2]);
    let mut grips: Vec<Grip> = (0..bare)
        .map(|i| grip(bones, at(&skin.positions, i), h.fold))
        .collect();
    let mut rng = Rng::new(0xF0);
    for _ in 0..h.hairs {
        let i = rng.next_u32() as usize % bare.max(1);
        let (p, n, g) = (at(&skin.positions, i), at(&skin.normals, i), grips[i]);
        // ขนลู่ไปทางหาง ขาลู่ลง
        let flow = v3(0.0, -0.35, -1.0);
        let lie = (flow - n * flow.dot(n)).norm();
        let long = h.long * rng.range(0.6, 1.25);
        let tone = rng.range(0.78, 1.22);
        let c = tint(g, p, n);
        // ผิวเปลือยอย่างจมูกกับกีบไม่มีขน
        if c[0] + c[1] + c[2] < 0.09 {
            continue;
        }
        let along = (lie + n * 0.42 + rng.dir() * 0.22).norm() * long;
        let tip = c.map(|v| v * tone * 1.12);
        hair(
            &mut skin,
            p - n * 0.001,
            along,
            long * 0.20,
            (n + UP * 0.15).norm(),
            [c, tip],
        );
        grips.extend([g; 3]);
    }
    for (i, b) in bones.iter().enumerate() {
        if let Some(trim) = b.trim {
            trim(&mut skin);
        }
        grips.resize(
            skin.vertex_count() as usize,
            Grip {
                main: i,
                side: i,
                share: 0.0,
            },
        );
    }
    skin.uvs = grips.into_iter().flat_map(Grip::pack).collect();
    skin
}
