//! รังนกที่โคนกิ่งหัก สานจากกิ่งแห้งหลายร้อยเส้น มีไข่อยู่ข้างใน

use crate::TreeParams;
use crate::field::Field;
use crate::math::{Rng, UP, V3, mix, mix3, noise3, v3};
use crate::mesh::{Mesh, Turned};
use crate::skeleton::{Knot, Limb, Shot, smooth};

const TAU: f32 = std::f32::consts::TAU;
/// รัศมีปากรัง เมตร
const RIM: f32 = 0.185;

/// จุดตั้งรัง บนหลังกิ่งหักใกล้ลำต้น เลือกจากผิวไม้จริงที่ปั้นแล้ว
///
/// ต้องมีไม้รองข้างใต้ ปากรังไม่ชนกิ่งข้าง ๆ และมองจากด้านบนเฉียงลงมาเห็นไข่
pub fn spot(shot: &Shot, limbs: &[Limb], field: &Field) -> V3 {
    let (guess, _) = shot.place(1122.0, 822.0, 0.62);
    let mut best = (f32::MAX, guess);
    // ไล่ตามแกนกิ่ง ปรับกิ่งหนาบางหรือคดแค่ไหน ที่วางก็ยังอยู่บนไม้
    for knot in limbs.iter().flat_map(|l| &l.path) {
        let far = (knot.p - guess).len();
        if far > 1.3 {
            continue;
        }
        for (dx, dz) in [
            (0.0, 0.0),
            (0.07, 0.0),
            (-0.07, 0.0),
            (0.0, 0.07),
            (0.0, -0.07),
        ] {
            let at = knot.p + v3(dx, knot.r, dz);
            let Some((cost, y)) = seat(field, at) else {
                continue;
            };
            let cost = cost + 0.15 * far;
            if cost < best.0 {
                best = (cost, v3(at.x, y, at.z));
            }
        }
    }
    best.1
}

/// หย่อนจากข้างบนลงมาจนแตะผิวไม้ ไม่มีไม้ข้างใต้หรือเริ่มในเนื้อไม้ถือว่าใช้ไม่ได้
fn landing(field: &Field, x: f32, from: f32, z: f32) -> Option<f32> {
    let mut y = from;
    for step in 0..40 {
        let d = field.union(v3(x, y, z));
        if d < 0.004 {
            return (step > 0).then_some(y);
        }
        y -= d.clamp(0.004, 0.05);
    }
    None
}

/// ความไม่เหมาะของจุดนี้ กับความสูงที่ควรตั้งรัง
fn seat(field: &Field, at: V3) -> Option<(f32, f32)> {
    let from = at.y + 0.55;
    let middle = landing(field, at.x, from, at.z)?;
    let (mut low, mut high) = (middle, middle);
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        // ข้างกิ่งเล็กไม่มีไม้รอง นับเป็นที่ต่ำมาก แต่ยังวางคร่อมกิ่งได้
        let y = landing(field, at.x + a.cos() * 0.11, from, at.z + a.sin() * 0.11);
        let y = y.unwrap_or(middle - 0.35);
        (low, high) = (low.min(y), high.max(y));
    }
    // จมลงนิดเดียวให้ดูมีน้ำหนัก แต่ก้นรังยังพ้นผิวไม้ที่นูนที่สุด
    let y = high + 0.062;
    let tight = |q: V3, room: f32| (room - field.union(q)).max(0.0);
    let mut walls = 0.0f32;
    for k in 0..10 {
        let a = k as f32 / 10.0 * TAU;
        walls = walls.max(tight(
            v3(at.x + a.cos() * 0.17, y + 0.07, at.z + a.sin() * 0.17),
            0.03,
        ));
    }
    // กล้องรังนกมองลงมาจากทิศนี้
    let view = (1..=8).map(|k| {
        let t = k as f32 / 8.0;
        tight(v3(at.x + 0.34 * t, y + 0.44 * t, at.z + 0.5 * t), 0.05)
    });
    let cost = 3.0 * (high - middle) + (middle - low).min(0.35) + 9.0 * walls;
    Some((cost + 6.0 * view.sum::<f32>(), y))
}

/// twigs คือรัง eggs คือไข่ แยกก้อนเพราะผิวคนละแบบ
pub fn build(twigs: &mut Mesh, eggs: &mut Mesh, at: V3, p: &TreeParams) {
    let mut rng = Rng::new(p.seed ^ 0xE665);
    weave(twigs, &mut rng, at);
    clutch(eggs, &mut rng, at, p.eggs.round() as usize);
}

/// ความสูงของผนังรังที่ระดับ t จากก้นถึงปาก กับรัศมี
fn wall(t: f32) -> (f32, f32) {
    (RIM * (0.30 + 0.70 * t.powf(0.55)), mix(-0.075, 0.062, t))
}

fn weave(mesh: &mut Mesh, rng: &mut Rng, at: V3) {
    for i in 0..860 {
        let t = (i as f32 / 860.0).powf(0.8);
        let lining = i % 5 == 0;
        let (r, y) = wall(t);
        let thick = if lining {
            rng.range(-0.055, -0.03)
        } else {
            rng.range(-0.028, 0.034)
        };
        let start = rng.range(0.0, TAU);
        let sweep = rng.range(0.7, 2.1) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let tilt = rng.range(-0.028, 0.034);
        // บางเส้นปลายโผล่ออกนอกรัง
        let stray = if !lining && rng.unit() < 0.2 {
            rng.range(0.02, 0.09)
        } else {
            0.0
        };
        let knots: Vec<Knot> = (0..6)
            .map(|k| {
                let s = k as f32 / 5.0;
                let a = start + sweep * s;
                let out = (r + thick + stray * s * s).max(0.012);
                let bump = rng.range(-0.005, 0.005);
                let q = v3(
                    a.cos() * out,
                    y + tilt * (s - 0.5) * 2.0 + bump + stray * 0.4 * s * s,
                    a.sin() * out,
                );
                let fat = if lining { 0.0011 } else { 0.0021 };
                Knot {
                    p: at + q,
                    r: fat * (1.15 - 0.6 * s),
                }
            })
            .collect();
        let straw = rng.unit();
        let color = if lining {
            [1.55, 1.32, 0.86]
        } else {
            mix3([0.62, 0.50, 0.34], [1.30, 1.05, 0.66], straw)
        };
        let deep = mix(0.55, 1.0, t);
        mesh.tube(
            &smooth(&knots, 20.0, 0.018, 0.03),
            5,
            0.35,
            color.map(|c| c * deep),
        );
    }
}

/// ไข่วางเอนพิงกันกลางรัง
fn clutch(mesh: &mut Mesh, rng: &mut Rng, at: V3, count: usize) {
    const PLACES: [(f32, f32); 6] = [
        (0.036, 0.010),
        (-0.026, 0.030),
        (-0.020, -0.034),
        (0.026, 0.066),
        (0.030, -0.052),
        (-0.070, 0.0),
    ];
    for &(x, z) in PLACES.iter().take(count.min(PLACES.len())) {
        let far = (x * x + z * z).sqrt();
        let base = at + v3(x, -0.052 + far * 0.32, z);
        let inward = v3(-x, 0.0, -z).norm();
        let axis = (inward * rng.range(0.7, 1.3) + UP * 0.55 + rng.dir() * 0.25).norm();
        egg(mesh, base, axis, rng.range(0.0275, 0.0305), rng.next_u32());
    }
}

/// ไข่ฟ้าอมเขียว จุดกระสีน้ำตาลหนาแน่นด้านป้าน
fn egg(mesh: &mut Mesh, middle: V3, axis: V3, half: f32, seed: u32) {
    let rows = 44;
    let profile: Vec<[f32; 2]> = (0..=rows)
        .map(|i| {
            let a = i as f32 / rows as f32 * std::f32::consts::PI;
            // ปลายบนเรียวกว่าปลายล่าง
            let wide = 0.76 + 0.10 * (1.0 - 2.0 * i as f32 / rows as f32);
            [a.sin() * half * wide, -a.cos() * half]
        })
        .collect();
    let turned = Turned {
        base: middle,
        axis,
        profile: &profile,
        sides: 56,
    };
    mesh.turned(&turned, |p, i| {
        let blunt = 1.0 - i as f32 / rows as f32;
        let q = p - middle;
        let spots = noise3(q * 210.0, seed) + 0.5 * noise3(q * 470.0, seed ^ 5);
        let need = mix(0.62, 0.26, blunt);
        let mark = crate::math::smoothstep(need, need + 0.12, spots);
        let shell = mix3(
            [0.46, 0.66, 0.64],
            [0.60, 0.78, 0.74],
            0.5 + 0.5 * noise3(q * 40.0, seed ^ 9),
        );
        mix3(shell, [0.20, 0.11, 0.07], mark * 0.9)
    });
}
