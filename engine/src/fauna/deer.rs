//! กวางดาว ตัวผู้มีเขา

use super::clay::{eye, lump};
use super::hide::Hide;
use super::rig::Bone;
use crate::math::{V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::{Knot, smooth};

pub const NECK: usize = 1;
pub const HEAD: usize = 2;
pub const ANTLERS: usize = 3;
pub const TAIL: usize = 4;
/// ขาบนสี่ข้างแล้วขาล่างสี่ข้าง ลำดับ หน้าซ้าย หน้าขวา หลังซ้าย หลังขวา
pub const THIGH: usize = 5;
pub const SHIN: usize = 9;

pub const HIDE: Hide = Hide {
    step: 0.0135,
    fold: 0.085,
    hairs: 5200,
    long: 0.024,
};

const RUST: [f32; 3] = [0.27, 0.120, 0.045];
const DARK: [f32; 3] = [0.105, 0.050, 0.024];
const CREAM: [f32; 3] = [0.50, 0.41, 0.30];

/// ขนสั้นลู่ไปด้านหลัง สีไม่เท่ากันทั้งตัว
fn coat(p: V3, n: V3) -> [f32; 3] {
    let streak = 1.0
        + 0.16 * noise3(v3(p.x * 60.0, p.y * 60.0, p.z * 14.0), 71)
        + 0.12 * noise3(p * 9.0, 72);
    let belly = smoothstep(-0.25, -0.75, n.y);
    let ridge = smoothstep(0.86, 0.98, n.y) * smoothstep(0.07, 0.02, p.x.abs());
    let c = mix3(mix3(RUST, CREAM, belly), DARK, ridge * 0.7);
    c.map(|v| v * streak)
}

/// จุดขาวเรียงเป็นแถวข้างลำตัว
fn dapple(p: V3, n: V3) -> f32 {
    let (u, v) = (p.z * 13.0, (p.y + 0.10 * p.z.abs()) * 14.0);
    let (iu, iv) = (u.floor(), v.floor());
    let jitter = |salt: f32| {
        ((iu * 127.1 + iv * 311.7 + salt).sin() * 43758.5)
            .fract()
            .abs()
    };
    let (du, dv) = (
        u - iu - 0.5 - 0.35 * (jitter(1.0) - 0.5),
        v - iv - 0.5 - 0.35 * (jitter(2.0) - 0.5),
    );
    let r = 0.15 + 0.10 * jitter(3.0);
    smoothstep(r + 0.08, r, du.hypot(dv))
        * smoothstep(-0.35, 0.0, n.y)
        * smoothstep(0.99, 0.9, n.y)
        * smoothstep(0.68, 0.76, p.y)
        * smoothstep(0.40, 0.30, p.z)
}

fn flank(p: V3, n: V3) -> [f32; 3] {
    mix3(coat(p, n), [0.60, 0.53, 0.43], dapple(p, n) * 0.85)
}

fn throat(p: V3, n: V3) -> [f32; 3] {
    mix3(
        coat(p, n),
        CREAM,
        smoothstep(0.1, -0.5, n.y) * smoothstep(0.98, 1.08, p.y),
    )
}

fn face(p: V3, n: V3) -> [f32; 3] {
    let nose = smoothstep(0.846, 0.866, p.z) * smoothstep(-0.75, -0.2, n.y);
    let inner = smoothstep(0.3, 0.7, n.z) * smoothstep(0.08, 0.11, p.x.abs());
    let jaw = smoothstep(0.0, -0.6, n.y);
    // รอบตากับปลายปากสีอ่อน หน้าผากเข้ม
    let brow = smoothstep(0.55, 0.9, n.y) * smoothstep(1.26, 1.32, p.y);
    let c = mix3(coat(p, n), CREAM, jaw.max(inner * 0.8));
    mix3(mix3(c, DARK, brow * 0.6), [0.02, 0.016, 0.014], nose)
}

fn scut(p: V3, n: V3) -> [f32; 3] {
    mix3(coat(p, v3(0.0, 1.0, 0.0)), CREAM, smoothstep(0.1, 0.5, n.z))
}

fn leg(p: V3, n: V3) -> [f32; 3] {
    let c = mix3(coat(p, n), [0.33, 0.20, 0.11], smoothstep(0.55, 0.3, p.y));
    mix3(c, [0.02, 0.017, 0.015], smoothstep(0.055, 0.035, p.y))
}

pub fn bones() -> Vec<Bone> {
    let ear = |s: f32| {
        [
            lump(
                [0.050 * s, 1.312, 0.628, 0.018],
                [0.118 * s, 1.368, 0.60, 0.027],
                0.02,
            ),
            lump(
                [0.118 * s, 1.368, 0.60, 0.027],
                [0.170 * s, 1.402, 0.585, 0.008],
                0.02,
            ),
        ]
    };
    let (left, right) = (ear(1.0), ear(-1.0));
    let mut out = vec![
        Bone::new(
            None,
            [0.0; 3],
            &[
                lump([0.0, 0.840, -0.40, 0.145], [0.0, 0.825, -0.05, 0.155], 0.12),
                lump([0.0, 0.80, -0.10, 0.163], [0.0, 0.820, 0.30, 0.165], 0.12),
                lump([0.0, 0.86, 0.34, 0.130], [0.0, 0.92, 0.42, 0.112], 0.12),
                lump(
                    [0.055, 0.80, -0.38, 0.115],
                    [-0.055, 0.80, -0.38, 0.115],
                    0.12,
                ),
            ],
            flank,
        ),
        Bone::new(
            Some(0),
            [0.0, 0.90, 0.38],
            &[
                lump([0.0, 0.93, 0.44, 0.102], [0.0, 1.08, 0.535, 0.074], 0.10),
                lump([0.0, 1.08, 0.535, 0.074], [0.0, 1.235, 0.615, 0.059], 0.06),
            ],
            throat,
        ),
        Bone::new(
            Some(NECK),
            [0.0, 1.265, 0.625],
            &[
                lump([0.0, 1.275, 0.650, 0.066], [0.0, 1.238, 0.755, 0.047], 0.05),
                lump([0.0, 1.238, 0.755, 0.044], [0.0, 1.198, 0.862, 0.031], 0.04),
                left[0],
                left[1],
                right[0],
                right[1],
            ],
            face,
        )
        .with(|m| {
            for s in [1.0f32, -1.0] {
                eye(m, v3(0.0535 * s, 1.289, 0.698), v3(s, 0.15, 0.35), 0.0145);
            }
        }),
        Bone::new(Some(HEAD), [0.0, 1.32, 0.62], &[], face).with(antlers),
        Bone::new(
            Some(0),
            [0.0, 0.90, -0.53],
            &[lump(
                [0.0, 0.89, -0.54, 0.034],
                [0.0, 0.73, -0.605, 0.018],
                0.05,
            )],
            scut,
        ),
    ];
    for s in [1.0f32, -1.0] {
        let x = 0.092 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.78, 0.33],
            &[
                lump([x * 0.9, 0.78, 0.33, 0.085], [x, 0.60, 0.322, 0.052], 0.09),
                lump([x, 0.60, 0.322, 0.052], [x, 0.41, 0.335, 0.031], 0.03),
            ],
            leg,
        ));
    }
    for s in [1.0f32, -1.0] {
        let x = 0.092 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.80, -0.36],
            &[
                lump([x * 0.8, 0.80, -0.37, 0.115], [x, 0.62, -0.37, 0.078], 0.10),
                lump([x, 0.62, -0.37, 0.070], [x, 0.43, -0.475, 0.034], 0.04),
            ],
            leg,
        ));
    }
    for (upper, z, foot) in [(0.41f32, 0.335f32, 0.345f32), (0.43, -0.475, -0.445)] {
        for s in [1.0f32, -1.0] {
            let x = 0.092 * s;
            let parent = THIGH + usize::from(z < 0.0) * 2 + usize::from(s < 0.0);
            out.push(Bone::new(
                Some(parent),
                [x, upper, z],
                &[
                    lump([x, upper - 0.02, z, 0.029], [x, 0.10, foot, 0.0185], 0.03),
                    lump(
                        [x, 0.10, foot, 0.0185],
                        [x, 0.03, foot + 0.018, 0.024],
                        0.02,
                    ),
                ],
                leg,
            ));
        }
    }
    out
}

fn antlers(out: &mut Mesh) {
    let mut m = Mesh::default();
    for s in [1.0f32, -1.0] {
        let at = |x: f32, y: f32, z: f32, r: f32| Knot {
            // เขาพองามเทียบกับหัว ไม่สูงเท่าตัว
            p: v3(
                x * s * 0.92,
                1.322 + (y - 1.325) * 0.74,
                0.635 + (z - 0.635) * 0.85,
            ),
            r: r * 0.95,
        };
        let beam = smooth(
            &[
                at(0.030, 1.310, 0.635, 0.0145),
                at(0.085, 1.44, 0.575, 0.0125),
                at(0.185, 1.60, 0.500, 0.0105),
                at(0.215, 1.78, 0.520, 0.0075),
                at(0.175, 1.92, 0.590, 0.0035),
            ],
            2.0,
            0.02,
            0.04,
        );
        let brow = [
            at(0.050, 1.37, 0.615, 0.010),
            at(0.068, 1.42, 0.70, 0.0075),
            at(0.075, 1.52, 0.745, 0.003),
        ];
        let tine = [
            at(0.205, 1.68, 0.500, 0.0085),
            at(0.250, 1.78, 0.440, 0.006),
            at(0.255, 1.87, 0.420, 0.0025),
        ];
        for path in [
            &beam[..],
            &smooth(&brow, 2.0, 0.02, 0.04),
            &smooth(&tine, 2.0, 0.02, 0.04),
        ] {
            m.tube(path, 9, 1.0, [0.27, 0.20, 0.125]);
        }
    }
    // ปลายเขาสีงาช้าง โคนเข้มและขรุขระ
    for (c, p) in m
        .colors
        .as_chunks_mut::<3>()
        .0
        .iter_mut()
        .zip(m.positions.as_chunks::<3>().0)
    {
        let tip = smoothstep(1.45, 1.74, p[1]);
        let rough = 1.0 + 0.3 * noise3(v3(p[0], p[1], p[2]) * 70.0, 73);
        for (v, ivory) in c.iter_mut().zip([0.55f32, 0.48, 0.36]) {
            *v = mix(*v, ivory, tip) * rough;
        }
    }
    out.absorb(m);
}
