//! สัตว์ตัวเล็ก กระต่าย เม่นแคระ กระรอก

use super::clay::{eye, hair, lump};
use super::hide::Hide;
use super::rig::Bone;
use crate::math::{Rng, UP, V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::Mesh;

fn fur(p: V3, grain: f32, salt: u32) -> f32 {
    1.0 + 0.30 * noise3(v3(p.x * grain, p.y * grain, p.z * grain * 0.35), salt)
        + 0.16 * noise3(p * (grain * 0.25), salt ^ 1)
}

pub const RABBIT: Hide = Hide {
    step: 0.0068,
    fold: 0.032,
    hairs: 4200,
    long: 0.0155,
};
pub const HEDGEHOG: Hide = Hide {
    step: 0.0066,
    fold: 0.016,
    hairs: 500,
    long: 0.008,
};
pub const SQUIRREL: Hide = Hide {
    step: 0.0048,
    fold: 0.020,
    hairs: 3000,
    long: 0.0095,
};

fn hare(p: V3, n: V3) -> [f32; 3] {
    let c = mix3(
        [0.120, 0.076, 0.042],
        [0.50, 0.44, 0.36],
        smoothstep(-0.15, -0.7, n.y),
    );
    c.map(|v| v * fur(p, 170.0, 81))
}

fn hare_face(p: V3, n: V3) -> [f32; 3] {
    let nose = smoothstep(0.222, 0.228, p.z) * smoothstep(0.012, 0.004, p.x.abs());
    let ring = smoothstep(0.024, 0.015, (p - v3(p.x, 0.218, 0.173)).len());
    let c = mix3(hare(p, n), [0.42, 0.34, 0.25], ring * 0.5);
    mix3(c, [0.26, 0.10, 0.085], nose)
}

fn hare_ear(p: V3, n: V3) -> [f32; 3] {
    let inner = smoothstep(0.35, 0.8, n.z) * smoothstep(0.255, 0.28, p.y);
    let c = mix3(hare(p, UP), [0.36, 0.19, 0.145], inner);
    mix3(c, [0.05, 0.034, 0.024], smoothstep(0.362, 0.384, p.y))
}

/// กระต่าย ลำดับชิ้น ตัว หัว หู ขาหน้าซ้ายขวา ขาหลังซ้ายขวา
pub fn rabbit() -> Vec<Bone> {
    let ear = |s: f32| {
        [
            lump(
                [0.018 * s, 0.238, 0.128, 0.013],
                [0.030 * s, 0.310, 0.104, 0.019],
                0.008,
            ),
            lump(
                [0.030 * s, 0.310, 0.104, 0.019],
                [0.038 * s, 0.385, 0.080, 0.008],
                0.008,
            ),
        ]
    };
    let (left, right) = (ear(1.0), ear(-1.0));
    let mut out = vec![
        Bone::new(
            None,
            [0.0; 3],
            &[
                lump(
                    [0.0, 0.128, -0.100, 0.098],
                    [0.0, 0.120, 0.050, 0.074],
                    0.04,
                ),
                lump([0.0, 0.120, 0.050, 0.074], [0.0, 0.142, 0.100, 0.054], 0.04),
            ],
            hare,
        )
        .with(|m| {
            // หางปุยสีขาว
            let mut rng = Rng::new(0x3AB);
            for _ in 0..260 {
                let d = (rng.dir() + v3(0.0, 0.25, -0.7)).norm();
                hair(
                    m,
                    v3(0.0, 0.150, -0.196) + d * 0.010,
                    d * rng.range(0.018, 0.034),
                    0.0055,
                    (d + UP * 0.6).norm(),
                    [[0.40, 0.37, 0.33], [0.74, 0.72, 0.68]],
                );
            }
        }),
        Bone::new(
            Some(0),
            [0.0, 0.150, 0.095],
            &[
                lump(
                    [0.0, 0.165, 0.112, 0.050],
                    [0.0, 0.205, 0.145, 0.050],
                    0.035,
                ),
                lump([0.0, 0.205, 0.148, 0.050], [0.0, 0.190, 0.196, 0.032], 0.03),
                lump(
                    [0.020, 0.183, 0.186, 0.023],
                    [-0.020, 0.183, 0.186, 0.023],
                    0.02,
                ),
            ],
            hare_face,
        )
        .with(|m| {
            for s in [1.0f32, -1.0] {
                eye(m, v3(0.0412 * s, 0.218, 0.173), v3(s, 0.2, 0.3), 0.0130);
                for k in 0..4 {
                    let d = v3(s, -0.25 + 0.17 * k as f32, 0.25).norm();
                    let from = v3(0.020 * s, 0.184, 0.212);
                    hair(m, from, d * 0.055, 0.0012, UP, [[0.3; 3], [0.7; 3]]);
                }
            }
        }),
        Bone::new(
            Some(1),
            [0.0, 0.240, 0.128],
            &[left[0], left[1], right[0], right[1]],
            hare_ear,
        ),
    ];
    for s in [1.0f32, -1.0] {
        let x = 0.040 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.105, 0.080],
            &[
                lump([x, 0.105, 0.078, 0.034], [x, 0.045, 0.086, 0.019], 0.028),
                lump([x, 0.020, 0.088, 0.016], [x, 0.014, 0.118, 0.013], 0.016),
            ],
            hare,
        ));
    }
    for s in [1.0f32, -1.0] {
        let x = 0.066 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.115, -0.100],
            &[
                lump(
                    [x, 0.110, -0.105, 0.064],
                    [x * 1.08, 0.058, -0.055, 0.038],
                    0.035,
                ),
                lump(
                    [x * 1.12, 0.024, -0.105, 0.018],
                    [x * 1.12, 0.016, 0.005, 0.016],
                    0.018,
                ),
            ],
            hare,
        ));
    }
    out
}

fn hood(p: V3, n: V3) -> f32 {
    smoothstep(0.080, 0.062, p.z - 0.35 * (p.y - 0.06)) * smoothstep(-0.55, -0.2, n.y)
}

fn urchin(p: V3, n: V3) -> [f32; 3] {
    let face = [0.30f32, 0.21, 0.13].map(|v| v * fur(p, 200.0, 91));
    let c = mix3(face, [0.05, 0.035, 0.022], hood(p, n));
    mix3(c, [0.012; 3], smoothstep(0.144, 0.149, p.z))
}

/// เม่นแคระ ลำดับชิ้น ตัว ขาสี่ข้าง
pub fn hedgehog() -> Vec<Bone> {
    let mut out = vec![
        Bone::new(
            None,
            [0.0; 3],
            &[
                lump(
                    [0.0, 0.080, -0.030, 0.078],
                    [0.0, 0.070, 0.045, 0.058],
                    0.022,
                ),
                lump(
                    [0.0, 0.055, 0.085, 0.036],
                    [0.0, 0.040, 0.142, 0.011],
                    0.022,
                ),
                lump(
                    [0.026, 0.093, 0.088, 0.013],
                    [-0.026, 0.093, 0.088, 0.013],
                    0.012,
                ),
            ],
            urchin,
        )
        .with(spines),
    ];
    for z in [0.045f32, -0.055] {
        for s in [1.0f32, -1.0] {
            let x = 0.040 * s;
            out.push(Bone::new(
                Some(0),
                [x, 0.040, z],
                &[
                    lump([x, 0.040, z, 0.017], [x, 0.012, z + 0.004, 0.011], 0.012),
                    lump(
                        [x, 0.010, z + 0.004, 0.010],
                        [x, 0.008, z + 0.020, 0.008],
                        0.008,
                    ),
                ],
                |_, _| [0.15, 0.095, 0.060],
            ));
        }
    }
    out
}

/// หนามทั้งหลัง ปลูกบนผิวที่มีอยู่แล้ว
fn spines(m: &mut Mesh) {
    let mut rng = Rng::new(0x4ED);
    let skin = m.vertex_count() as usize;
    let at = |l: &[f32], i: usize| v3(l[i * 3], l[i * 3 + 1], l[i * 3 + 2]);
    for _ in 0..4600 {
        let i = rng.next_u32() as usize % skin.max(1);
        let (p, n) = (at(&m.positions, i), at(&m.normals, i));
        if hood(p, n) < 0.6 || p.y < 0.03 {
            continue;
        }
        let d = (n + v3(0.0, 0.0, -0.55) + rng.dir() * 0.35).norm();
        let pale = rng.range(0.55, 1.0);
        hair(
            m,
            p,
            d * rng.range(0.024, 0.038),
            0.0036,
            n,
            [
                [0.045, 0.030, 0.018],
                [0.44 * pale, 0.35 * pale, 0.22 * pale],
            ],
        );
    }
    for s in [1.0f32, -1.0] {
        eye(m, v3(0.0215 * s, 0.068, 0.111), v3(s, 0.3, 0.6), 0.0066);
    }
}

fn russet(p: V3, n: V3) -> [f32; 3] {
    let c = mix3(
        [0.165, 0.064, 0.021],
        [0.46, 0.33, 0.20],
        smoothstep(-0.1, -0.6, n.y),
    );
    c.map(|v| v * fur(p, 260.0, 101))
}

fn russet_face(p: V3, n: V3) -> [f32; 3] {
    mix3(
        russet(p, n),
        [0.03, 0.02, 0.016],
        smoothstep(0.140, 0.143, p.z),
    )
}

/// กระรอก ลำดับชิ้น ตัว หัว ขาหน้าซ้ายขวา ขาหลังซ้ายขวา โคนหาง ปลายหาง
pub fn squirrel() -> Vec<Bone> {
    let mut out = vec![
        Bone::new(
            None,
            [0.0; 3],
            &[
                lump(
                    [0.0, 0.050, -0.062, 0.042],
                    [0.0, 0.052, 0.030, 0.034],
                    0.02,
                ),
                lump([0.0, 0.052, 0.030, 0.034], [0.0, 0.064, 0.064, 0.026], 0.02),
            ],
            russet,
        ),
        Bone::new(
            Some(0),
            [0.0, 0.066, 0.066],
            &[
                lump(
                    [0.0, 0.070, 0.074, 0.024],
                    [0.0, 0.082, 0.098, 0.027],
                    0.016,
                ),
                lump(
                    [0.0, 0.080, 0.104, 0.024],
                    [0.0, 0.070, 0.130, 0.013],
                    0.012,
                ),
                lump(
                    [0.015, 0.103, 0.092, 0.008],
                    [0.019, 0.121, 0.087, 0.005],
                    0.008,
                ),
                lump(
                    [-0.015, 0.103, 0.092, 0.008],
                    [-0.019, 0.121, 0.087, 0.005],
                    0.008,
                ),
            ],
            russet_face,
        )
        .with(|m| {
            for s in [1.0f32, -1.0] {
                eye(m, v3(0.0208 * s, 0.087, 0.112), v3(s, 0.25, 0.35), 0.0066);
            }
        }),
    ];
    for s in [1.0f32, -1.0] {
        let x = 0.026 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.046, 0.046],
            &[
                lump(
                    [x, 0.046, 0.044, 0.018],
                    [x * 1.25, 0.016, 0.058, 0.009],
                    0.014,
                ),
                lump(
                    [x * 1.25, 0.009, 0.060, 0.007],
                    [x * 1.3, 0.006, 0.078, 0.006],
                    0.008,
                ),
            ],
            russet,
        ));
    }
    for s in [1.0f32, -1.0] {
        let x = 0.032 * s;
        out.push(Bone::new(
            Some(0),
            [x, 0.048, -0.058],
            &[
                lump(
                    [x, 0.046, -0.060, 0.031],
                    [x * 1.3, 0.020, -0.036, 0.015],
                    0.018,
                ),
                lump(
                    [x * 1.35, 0.010, -0.056, 0.0085],
                    [x * 1.4, 0.007, -0.016, 0.0075],
                    0.008,
                ),
            ],
            russet,
        ));
    }
    out.push(
        Bone::new(Some(0), [0.0, 0.058, -0.096], &[], russet).with(|m| {
            plume(
                m,
                &[
                    v3(0.0, 0.056, -0.092),
                    v3(0.0, 0.090, -0.132),
                    v3(0.0, 0.156, -0.150),
                ],
                1,
            );
        }),
    );
    let tail = out.len() - 1;
    out.push(
        Bone::new(Some(tail), [0.0, 0.150, -0.150], &[], russet).with(|m| {
            plume(
                m,
                &[
                    v3(0.0, 0.140, -0.150),
                    v3(0.0, 0.215, -0.150),
                    v3(0.0, 0.262, -0.104),
                ],
                2,
            );
        }),
    );
    out
}

/// หางฟู แกนกลางบางกับขนยาวรอบแกน
fn plume(m: &mut Mesh, line: &[V3; 3], salt: u32) {
    let mut rng = Rng::new(0x7A11 ^ salt);
    let at = |t: f32| {
        let (a, b) = (line[0].lerp(line[1], t), line[1].lerp(line[2], t));
        a.lerp(b, t)
    };
    for i in 0..1100 {
        let t = i as f32 / 1100.0;
        let axis = (at((t + 0.05).min(1.0)) - at((t - 0.05).max(0.0))).norm();
        let d = rng.dir();
        let out = (d - axis * d.dot(axis)).norm();
        // หางแบนข้าง ฟูออกด้านข้างมากกว่าหน้าหลัง
        let out = (out + v3(out.x * 0.35, 0.0, 0.0)).norm();
        let grow = if salt == 2 {
            mix(1.0, 0.75, t)
        } else {
            mix(0.6, 1.0, t)
        };
        let long = rng.range(0.030, 0.056) * grow;
        let tone = rng.range(0.7, 1.2);
        hair(
            m,
            at(t) + out * 0.004,
            (out + axis * 0.9).norm() * long,
            0.0058,
            (out + UP * 0.4).norm(),
            [
                [0.120 * tone, 0.046 * tone, 0.016 * tone],
                [0.34 * tone, 0.165 * tone, 0.066 * tone],
            ],
        );
    }
}
