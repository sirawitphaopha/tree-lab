//! ของแข็งบนพื้นป่าและบนลำต้น หิน เห็ด ขอนไม้ กิ่งแห้ง

use crate::FloorParams;
use crate::atlas::Cell;
use crate::cards::Card;
use crate::math::{Rng, UP, V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::{Mesh, Turned};
use crate::skeleton::{Knot, smooth};
use crate::terrain;

const TAU: f32 = std::f32::consts::TAU;

fn spot(rng: &mut Rng, near: f32, far: f32, relief: f32) -> V3 {
    let (a, r) = (rng.range(0.0, TAU), mix(near, far, rng.unit().powf(0.75)));
    terrain::at(a.cos() * r, a.sin() * r, relief)
}

pub fn stones(mesh: &mut Mesh, p: &FloorParams) {
    for i in 0..(170.0 * p.stones) as u32 {
        let (mut rng, q, size) = stone_spot(p, i);
        stone(mesh, &mut rng, q, size);
    }
}

fn stone_spot(p: &FloorParams, i: u32) -> (Rng, V3, f32) {
    let mut rng = Rng::new(crate::math::scramble(
        p.seed ^ 0x570E ^ i.wrapping_mul(0x9E37),
    ));
    let q = spot(&mut rng, 1.9, 25.0, p.relief);
    // ส่วนใหญ่เป็นก้อนเล็ก มีก้อนใหญ่แทรกบ้าง
    let size = if i.is_multiple_of(9) {
        rng.range(0.22, 0.6)
    } else {
        rng.range(0.035, 0.15)
    };
    (rng, q, size)
}

/// หินก้อนใหญ่ที่สัตว์ต้องเดินอ้อม
pub fn boulders(p: &FloorParams) -> impl Iterator<Item = (V3, f32)> + '_ {
    (0..(170.0 * p.stones) as u32)
        .map(|i| stone_spot(p, i))
        .filter(|(_, _, size)| *size > 0.2)
        .map(|(_, q, size)| (q, size * 1.25))
}

pub fn stone(mesh: &mut Mesh, rng: &mut Rng, q: V3, size: f32) {
    let (rows, sides) = if size > 0.2 { (18u32, 26u32) } else { (9, 13) };
    let stretch = v3(
        rng.range(0.8, 1.35),
        rng.range(0.5, 0.85),
        rng.range(0.8, 1.3),
    );
    let turn = rng.range(0.0, TAU);
    let seed = rng.next_u32();
    let gray = rng.range(0.055, 0.13);
    let shape = |d: V3| {
        let bump = 1.0
            + 0.32 * noise3(d * 1.3, seed)
            + 0.13 * noise3(d * 3.1, seed ^ 1)
            + 0.05 * noise3(d * 8.0, seed ^ 2);
        let e = v3(d.x * stretch.x, d.y * stretch.y, d.z * stretch.z) * (bump * size);
        v3(
            e.x * turn.cos() - e.z * turn.sin(),
            e.y,
            e.x * turn.sin() + e.z * turn.cos(),
        )
    };
    let mut last = None;
    for i in 0..=rows {
        let up = i as f32 / rows as f32 * std::f32::consts::PI;
        let row = mesh.vertex_count();
        for j in 0..=sides {
            let a = j as f32 / sides as f32 * TAU;
            let at =
                |up: f32, a: f32| shape(v3(up.sin() * a.cos(), -up.cos(), -up.sin() * a.sin()));
            let e = at(up, a);
            let (du, da) = (
                at(up + 0.05, a) - at(up - 0.05, a),
                at(up, a + 0.05) - at(up, a - 0.05),
            );
            let mut n = da.cross(du).norm();
            if n.dot(e) < 0.0 {
                n = -n;
            }
            let speck = 1.0 + 0.3 * noise3(e * (30.0 / size.max(0.1)), seed ^ 3);
            let moss = smoothstep(0.25, 0.8, n.y + 0.45 * noise3(e * (5.0 / size), seed ^ 4));
            let c = mix3(
                [gray * speck, gray * speck * 0.97, gray * speck * 0.88],
                [0.17, 0.24, 0.07],
                moss * 0.8,
            );
            let low = smoothstep(-0.4, 0.3, e.y / size);
            mesh.push(
                q + e + UP * (size * 0.2),
                n,
                [0.0, 0.0],
                c.map(|v| v * mix(0.4, 1.0, low)),
            );
        }
        if let Some(from) = last {
            mesh.bridge(from, row, sides);
        }
        last = Some(row);
    }
}

pub fn mushrooms(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x3A5B);
    for _ in 0..(95.0 * p.mushrooms) as usize {
        let q = spot(&mut rng, 1.1, 16.0, p.relief);
        if terrain::trail(q.x, q.z) > 0.6 {
            continue;
        }
        mushroom_ring(mesh, &mut rng, q, p.relief);
    }
}

/// เห็ดหนึ่งกอ ทุกดอกในกอเป็นชนิดเดียวกัน
pub fn mushroom_ring(mesh: &mut Mesh, rng: &mut Rng, q: V3, relief: f32) {
    const CAPS: [[f32; 3]; 4] = [
        [0.62, 0.36, 0.16],
        [0.72, 0.13, 0.07],
        [0.82, 0.74, 0.58],
        [0.48, 0.34, 0.24],
    ];
    let kind = rng.next_u32() as usize % CAPS.len();
    for _ in 0..2 + (rng.unit() * 6.0) as usize {
        let (dx, dz) = (rng.range(-0.16, 0.16), rng.range(-0.16, 0.16));
        let base = terrain::at(q.x + dx, q.z + dz, relief) - UP * 0.01;
        let axis = (UP + rng.dir() * 0.18).norm();
        mushroom(
            mesh,
            base,
            axis,
            rng.range(0.035, 0.105),
            CAPS[kind],
            kind == 1,
        );
    }
}

fn mushroom(mesh: &mut Mesh, base: V3, axis: V3, tall: f32, cap: [f32; 3], dotted: bool) {
    let w = tall * 0.62;
    let profile = [
        [w * 0.24, 0.0],
        [w * 0.17, tall * 0.35],
        [w * 0.15, tall * 0.7],
        [w * 0.55, tall * 0.68],
        [w * 0.98, tall * 0.66],
        [w, tall * 0.74],
        [w * 0.86, tall * 0.88],
        [w * 0.55, tall * 1.0],
        [w * 0.2, tall * 1.06],
        [0.0, tall * 1.07],
    ];
    mesh.turned(
        &Turned {
            base,
            axis,
            profile: &profile,
            sides: 14,
        },
        |p, i| match i {
            0..=2 => [0.80, 0.74, 0.62],
            3 | 4 => [0.62, 0.52, 0.40],
            _ if dotted && noise3(p * 130.0, 77) > 0.28 => [0.93, 0.90, 0.82],
            _ => cap.map(|c| c * (0.85 + 0.25 * i as f32 / 9.0)),
        },
    );
}

/// เห็ดหิ้งครึ่งวงกลมยื่นจากเนื้อไม้ out คือทิศออกจากผิวไม้
pub fn bracket(mesh: &mut Mesh, at: V3, out: V3, wide: f32, tone: f32) {
    let flat = (out - UP * out.y).norm();
    let side = UP.cross(flat);
    // ขอบหน้าห้อยลงนิดหนึ่ง เบี้ยวไม่เท่ากันทุกดอก
    let sway = (at.x * 41.0 + at.y * 67.0 + at.z * 53.0).sin();
    let tip = (UP + flat * 0.20 + side * (0.16 * sway)).norm();
    let (rows, sides) = (8u32, 18u32);
    // แผ่นบนนูน แผ่นล่างเรียบ ต่อกันที่ขอบ
    for (dir, thick) in [(1.0f32, 0.62f32), (-1.0, 0.26)] {
        let mut last = None;
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let row = mesh.vertex_count();
            for j in 0..=sides {
                let a = (j as f32 / sides as f32 - 0.5) * std::f32::consts::PI * 1.08;
                let rim = 1.0 + 0.07 * (a * 5.0 + sway * 3.0).sin() + 0.03 * (a * 13.0).sin();
                let r = wide * t * rim;
                let lift = dir * thick * wide * (1.0 - t * t).max(0.0).sqrt() * 0.6;
                let q = at + flat * (a.cos() * r - wide * 0.12) + side * (a.sin() * r) + UP * lift;
                let q = q - UP * ((q - at).dot(tip) - (q - at).dot(UP));
                let n = (tip * dir + (flat * a.cos() + side * a.sin()) * (t * 0.8)).norm();
                let ring = 0.74 + 0.26 * (t * 24.0 + sway).sin();
                let c = if dir > 0.0 {
                    // กลางดอกน้ำตาลไหม้ ขอบนอกสีครีม
                    let old = mix3([0.085, 0.042, 0.022], [0.27, 0.145, 0.062], t);
                    let pale = smoothstep(0.80, 0.98, t);
                    mix3(old.map(|v| v * ring), [0.46, 0.35, 0.20], pale).map(|v| v * tone)
                } else {
                    [0.34 * tone, 0.26 * tone, 0.16 * tone]
                };
                mesh.push(q, n, [0.0, 0.0], c);
            }
            if let Some(from) = last {
                if dir > 0.0 {
                    mesh.bridge(row, from, sides);
                } else {
                    mesh.bridge(from, row, sides);
                }
            }
            last = Some(row);
        }
    }
}

/// ขอนไม้ล้ม x z ทิศ ความยาว รัศมี
pub type Fallen = (f32, f32, f32, f32, f32);
const PLACES: [Fallen; 7] = [
    (-6.2, 4.6, 0.35, 4.6, 0.24),
    (6.8, 6.4, 2.2, 3.4, 0.17),
    (-3.4, -6.8, 1.1, 5.2, 0.28),
    (8.6, -4.4, 0.7, 3.8, 0.2),
    (-10.5, -1.5, 1.9, 4.4, 0.22),
    (3.6, 11.5, 2.75, 2.6, 0.13),
    (-7.5, 11.0, 2.1, 3.2, 0.16),
];

fn fallen(p: &FloorParams) -> &'static [Fallen] {
    let n = (PLACES.len() as f32 * p.logs.min(1.0)).round() as usize;
    &PLACES[..n.min(PLACES.len())]
}

/// แนวขอนไม้ที่สัตว์ต้องเดินอ้อม ปลายสองข้างกับรัศมี
pub fn log_lines(p: &FloorParams) -> impl Iterator<Item = (V3, V3, f32)> {
    fallen(p).iter().map(|&(x, z, yaw, long, r)| {
        let half = v3(yaw.cos(), 0.0, yaw.sin()) * (long * 0.5);
        (v3(x, 0.0, z) - half, v3(x, 0.0, z) + half, r)
    })
}

/// ขอนไม้ล้มกับกิ่งแห้ง ก้อนไม้ใช้ลายเปลือก มอสบนขอนเป็นแผ่นใบ
pub fn logs(wood: &mut Mesh, solid: &mut Mesh, leaves: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x10C5);
    for &place in fallen(p) {
        log(wood, solid, leaves, &mut rng, place, p.relief);
    }
    for _ in 0..(420.0 * p.logs) as usize {
        let q = spot(&mut rng, 0.9, 19.0, p.relief);
        stick(wood, &mut rng, q, p.relief);
    }
}

/// ขอนไม้หนึ่งท่อน มีมอสบนหลังและเห็ดหิ้งข้างขอน
pub fn log(
    wood: &mut Mesh,
    solid: &mut Mesh,
    leaves: &mut Mesh,
    rng: &mut Rng,
    (x, z, yaw, long, r): Fallen,
    relief: f32,
) {
    let dir = v3(yaw.cos(), 0.0, yaw.sin());
    let knots = [0.0f32, 0.3, 0.65, 1.0].map(|t| {
        let (qx, qz) = (x + dir.x * long * (t - 0.5), z + dir.z * long * (t - 0.5));
        let sag = 0.1 * noise3(v3(t * 3.0, x, z), 31);
        Knot {
            p: terrain::at(qx, qz, relief) + UP * (r * 0.62) + v3(sag, 0.0, -sag),
            r: r * mix(1.05, 0.78, t),
        }
    });
    let path = smooth(&knots, 0.5, 0.06, 0.16);
    wood.log(&path, 26, 1.3, [0.60, 0.55, 0.42]);
    for _ in 0..(long * 95.0) as usize {
        let k = path[rng.next_u32() as usize % path.len()];
        let a = rng.range(-1.25, 1.25);
        let n = (UP * a.cos() + dir.cross(UP) * a.sin()).norm();
        if noise3(k.p * 1.9 + n, 32) < -0.12 {
            continue;
        }
        let size = rng.range(0.05, 0.13);
        let tone = rng.range(0.55, 1.05);
        let color = [0.95 * tone, 1.05 * tone, 0.6 * tone];
        let axis = (n + rng.dir() * 0.4).norm();
        Card {
            wide: size * 1.7,
            light: Some(n),
            parts: 1,
            ..Card::new(k.p + n * (k.r * 0.97), axis, size, Cell::Moss, color)
        }
        .put(leaves, rng);
    }
    for i in 0..5 {
        let k = path[(i * 2 + 1) * path.len() / 11];
        let out = dir.cross(UP) * if i % 2 == 0 { 1.0 } else { -1.0 };
        bracket(
            solid,
            k.p + out * k.r * 0.95 + UP * (k.r * 0.2),
            out,
            rng.range(0.05, 0.12),
            rng.range(0.7, 1.05),
        );
    }
}

/// กิ่งแห้งหนึ่งกิ่งนอนบนดิน
pub fn stick(wood: &mut Mesh, rng: &mut Rng, q: V3, relief: f32) {
    let yaw = rng.range(0.0, TAU);
    let long = rng.range(0.2, 1.3);
    let r = rng.range(0.004, 0.019);
    let mut bend = 0.0;
    let knots: Vec<Knot> = (0..5)
        .map(|i| {
            let t = i as f32 / 4.0;
            bend += rng.range(-0.35, 0.35);
            let a = yaw + bend;
            let (x, z) = (q.x + a.cos() * long * t, q.z + a.sin() * long * t);
            Knot {
                p: terrain::at(x, z, relief) + UP * (r + 0.012 + 0.03 * bend.abs()),
                r: r * (1.0 - 0.55 * t),
            }
        })
        .collect();
    let tone = rng.range(0.55, 1.0);
    wood.tube(&knots, 6, 1.0, [0.8 * tone, 0.7 * tone, 0.55 * tone]);
}
