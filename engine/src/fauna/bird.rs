//! นกตัวเล็กที่เกาะกิ่งและกกไข่ ขนสีกลาง ๆ ให้หน้าเว็บย้อมเป็นหลายพันธุ์

use super::clay::{eye, lump};
use super::hide::Hide;
use super::rig::Bone;
use crate::math::{UP, V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::Knot;

pub const HEAD: usize = 1;
/// ปีกซ้ายแล้วปีกขวา
pub const WING: usize = 2;
pub const LEGS: usize = 4;

pub const HIDE: Hide = Hide {
    step: 0.0044,
    fold: 0.014,
    hairs: 900,
    long: 0.0085,
};

fn plume(p: V3, n: V3) -> [f32; 3] {
    let belly = smoothstep(0.15, -0.5, n.y);
    let scale = 1.0 + 0.16 * noise3(v3(p.x * 170.0, p.y * 170.0, p.z * 70.0), 111);
    mix3([0.36, 0.36, 0.38], [0.74, 0.69, 0.60], belly).map(|v| v * scale)
}

fn crown(p: V3, n: V3) -> [f32; 3] {
    let cap = smoothstep(0.112, 0.124, p.y);
    let mask = smoothstep(0.010, 0.004, (p.y - 0.113).abs()) * smoothstep(0.045, 0.060, p.z);
    mix3(plume(p, n), [0.10, 0.10, 0.12], (cap * 0.7).max(mask))
}

/// ลำดับชิ้น ตัวกับหาง หัว ปีกซ้ายขวา ขา
pub fn bones() -> Vec<Bone> {
    vec![
        Bone::new(
            None,
            [0.0; 3],
            &[
                lump(
                    [0.0, 0.062, -0.040, 0.027],
                    [0.0, 0.069, 0.016, 0.036],
                    0.014,
                ),
                lump(
                    [0.0, 0.069, 0.016, 0.035],
                    [0.0, 0.088, 0.036, 0.025],
                    0.014,
                ),
                lump(
                    [0.0, 0.060, -0.050, 0.020],
                    [0.0, 0.055, -0.078, 0.011],
                    0.014,
                ),
            ],
            plume,
        )
        .with(|m| {
            // หางเป็นขนแบนห้าเส้นแผ่ออก
            for i in -2..=2i32 {
                let a = i as f32 * 0.075;
                let root = v3(i as f32 * 0.004, 0.056 - 0.0006 * i.abs() as f32, -0.066);
                let dir = v3(a.sin(), -0.10, -a.cos()).norm();
                feather(m, root, dir, 0.098 - 0.006 * i.abs() as f32, 0.018, 0.24);
            }
        }),
        Bone::new(
            Some(0),
            [0.0, 0.094, 0.038],
            &[lump(
                [0.0, 0.098, 0.044, 0.023],
                [0.0, 0.112, 0.054, 0.0235],
                0.012,
            )],
            crown,
        )
        .with(beak),
        Bone::new(Some(0), [0.024, 0.084, 0.020], &[], plume).with(|m| wing(m, 1.0)),
        Bone::new(Some(0), [-0.024, 0.084, 0.020], &[], plume).with(|m| wing(m, -1.0)),
        Bone::new(Some(0), [0.0, 0.046, 0.0], &[], plume).with(legs),
    ]
}

fn knot(x: f32, y: f32, z: f32, r: f32) -> Knot {
    Knot { p: v3(x, y, z), r }
}

fn beak(m: &mut Mesh) {
    let path = [
        knot(0.0, 0.110, 0.072, 0.0062),
        knot(0.0, 0.108, 0.086, 0.0036),
        knot(0.0, 0.105, 0.098, 0.0006),
    ];
    m.tube(&path, 8, 1.0, [0.35, 0.22, 0.06]);
    for s in [1.0f32, -1.0] {
        eye(m, v3(0.0198 * s, 0.1155, 0.062), v3(s, 0.1, 0.35), 0.0044);
    }
}

fn legs(m: &mut Mesh) {
    const HORN: [f32; 3] = [0.20, 0.12, 0.07];
    for s in [1.0f32, -1.0] {
        let x = 0.012 * s;
        let foot = knot(x, 0.003, 0.004, 0.0016);
        let shank = [
            knot(x, 0.046, 0.002, 0.0028),
            knot(x, 0.022, -0.004, 0.0020),
            foot,
        ];
        m.tube(&shank, 6, 1.0, HORN);
        for a in [-0.45f32, 0.0, 0.45, std::f32::consts::PI] {
            let tip = foot.p + v3(a.sin(), -0.05, a.cos()) * 0.014;
            m.tube(&[foot, Knot { p: tip, r: 0.0008 }], 5, 1.0, HORN);
        }
    }
}

/// ปีกข้างเดียวกางเต็มที่ ขนปีกเรียงซ้อนกันจากโคนถึงปลาย
fn wing(m: &mut Mesh, s: f32) {
    let base = m.vertex_count();
    let root = v3(0.024 * s, 0.084, 0.020);
    // แผ่นปกคลุมด้านหน้าของปีก
    let rows = 8;
    let mut last = None;
    for i in 0..=rows {
        let t = i as f32 / rows as f32;
        let lead = root
            + v3(
                s * 0.150 * t,
                0.012 * (t * 2.4).sin(),
                0.018 * (t * 2.6).sin() - 0.012 * t,
            );
        let back = lead + v3(0.0, -0.004, -mix(0.046, 0.016, t));
        for (n, shift) in [(UP, 0.0012f32), (-UP, -0.0012)] {
            let c = mix(0.38, 0.25, t);
            m.push(lead + UP * shift, n, [0.0, 0.0], [c; 3]);
            m.push(back + UP * shift, n, [0.0, 0.0], [c * 0.8; 3]);
        }
        let row = base + i * 4;
        if let Some(b) = last {
            let quad = |m: &mut Mesh, a: u32, c: u32| {
                m.tri(a, a + 1, c);
                m.tri(a + 1, c + 1, c);
                m.tri(a, c, a + 1);
                m.tri(a + 1, c, c + 1);
            };
            quad(m, b, row);
            quad(m, b + 2, row + 2);
        }
        last = Some(row);
    }
    for i in 0..15 {
        let t = i as f32 / 14.0;
        let at = root
            + v3(
                s * 0.150 * t,
                0.010 * (t * 2.4).sin() - 0.0008 * (i % 2) as f32,
                -0.012 - 0.010 * t,
            );
        // ขนปลายปีกชี้ออกข้าง ขนโคนปีกชี้ไปหลัง
        let a = mix(0.05, 1.12, t * t);
        let dir = v3(s * a.sin(), 0.0, -a.cos());
        feather(
            m,
            at,
            dir,
            mix(0.062, 0.088, (t * 3.0).sin().max(0.0)),
            0.019,
            mix(0.32, 0.11, t),
        );
    }
}

/// ขนแบนหนึ่งเส้น เห็นได้สองด้าน
fn feather(m: &mut Mesh, root: V3, dir: V3, long: f32, wide: f32, tone: f32) {
    let side = dir.cross(UP).norm();
    for n in [UP, -UP] {
        let lift = n * 0.0004;
        let mut last = None;
        for i in 0..=5 {
            let t = i as f32 / 5.0;
            let half = wide * 0.5 * (0.55 + 0.45 * (t * 2.6).sin()) * (1.0 - t.powi(6)).max(0.02);
            let p = root + dir * (long * t) + lift;
            let c = tone * mix(1.15, 0.62, t);
            let row = m.push(p - side * half, n, [0.0, 0.0], [c * 0.85; 3]);
            m.push(p + side * half, n, [0.0, 0.0], [c * 1.1; 3]);
            if let Some(b) = last {
                if n.y > 0.0 {
                    m.tri(b, b + 1, row);
                    m.tri(b + 1, row + 1, row);
                } else {
                    m.tri(b, row, b + 1);
                    m.tri(b + 1, row, row + 1);
                }
            }
            last = Some(row);
        }
    }
}
