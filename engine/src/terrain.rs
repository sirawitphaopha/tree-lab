//! ผิวดินที่เป็นเนิน และทางเดินดิน ทุกอย่างบนพื้นวางตามความสูงจากที่นี่

use crate::math::{V3, mix, mix3, noise3, smoothstep, v3};
use crate::mesh::Mesh;

/// ทางเดินดิน 0 คือนอกทาง 1 คือกลางทาง
pub fn trail(x: f32, z: f32) -> f32 {
    let line = 0.35 - 0.05 * x + 0.9 * smoothstep(5.0, 16.0, x) * (x * 0.23).sin();
    let half = 0.62 + 0.18 * noise3(v3(x * 0.7, 0.0, z * 0.3), 910);
    let side = smoothstep(half + 0.55, half, (z - line).abs());
    side * smoothstep(0.2, 1.4, x) * smoothstep(24.0, 17.0, x)
}

/// ความสูงของดิน เมตร โคนต้นกับจุดยืนของกล้องแรกราบเสมอ
pub fn height(x: f32, z: f32, relief: f32) -> f32 {
    let r = (x * x + z * z).sqrt();
    let stand = ((x + 0.4).powi(2) + (z - 21.0).powi(2)).sqrt();
    let open = smoothstep(1.8, 8.5, r) * smoothstep(1.0, 7.0, stand);
    let roll = 0.75 * noise3(v3(x * 0.085, 0.3, z * 0.085), 901)
        + 0.26 * noise3(v3(x * 0.29, 3.1, z * 0.29), 902);
    let path = trail(x, z);
    let bumps = 0.04 * noise3(v3(x * 1.6, 0.0, z * 1.6), 903) * smoothstep(1.0, 2.4, r);
    relief * (open * roll * (1.0 - 0.7 * path) + bumps) - 0.05 * path
}

/// หิมะทับถมไม่เท่ากัน โคนต้นบางกว่าที่โล่ง สูตรเดียวกับที่หน้าเว็บวาด
pub fn drift(x: f32, z: f32) -> f32 {
    let wave = (x * 0.9).sin() * (z * 1.1).sin() * 0.14 + (x * 0.31 + z * 0.23).sin() * 0.10;
    (0.86 + wave) * mix(0.35, 1.0, smoothstep(0.9, 3.0, x.hypot(z)))
}

/// ผิวที่เดินได้จริง ดินบวกหิมะ
pub fn ground(x: f32, z: f32, relief: f32, deep: f32) -> f32 {
    height(x, z, relief) + deep * drift(x, z)
}

pub fn at(x: f32, z: f32, relief: f32) -> V3 {
    v3(x, height(x, z, relief), z)
}

pub fn slope(x: f32, z: f32, relief: f32) -> V3 {
    const E: f32 = 0.12;
    let dx = height(x + E, z, relief) - height(x - E, z, relief);
    let dz = height(x, z + E, relief) - height(x, z - E, relief);
    v3(-dx, 2.0 * E, -dz).norm()
}

/// แผ่นดินเป็นวงซ้อนกัน ใกล้ต้นถี่ ไกลออกไปห่าง
pub fn soil(relief: f32) -> Mesh {
    const RINGS: u32 = 170;
    const SIDES: u32 = 220;
    let mut mesh = Mesh::default();
    let mut last = None;
    for i in 0..=RINGS {
        let r = 70.0 * (i as f32 / RINGS as f32).powf(1.75);
        let row = mesh.vertex_count();
        for j in 0..=SIDES {
            let a = -(j as f32) / SIDES as f32 * std::f32::consts::TAU;
            let (x, z) = (a.cos() * r, a.sin() * r);
            mesh.push(
                at(x, z, relief),
                slope(x, z, relief),
                [x / 2.3, z / 2.3],
                earth(x, z, r),
            );
        }
        if let Some(from) = last {
            // เดินวงทวนเข็มเมื่อมองจากบน หน้าแผ่นจึงหันขึ้นฟ้า
            mesh.bridge(row, from, SIDES);
        }
        last = Some(row);
    }
    mesh
}

fn earth(x: f32, z: f32, r: f32) -> [f32; 3] {
    let q = v3(x, 0.0, z);
    let damp = noise3(q * 0.35, 911) + 0.4 * noise3(q * 1.4, 912);
    let mut c = mix3(
        [1.0, 1.0, 1.0],
        [0.55, 0.75, 0.36],
        smoothstep(0.0, 0.7, damp) * 0.75,
    );
    c = mix3(c, [1.5, 1.38, 1.2], trail(x, z) * 0.85);
    let shade = mix(0.62, 1.0, smoothstep(0.5, 6.0, r)) * (1.0 + 0.25 * noise3(q * 2.7, 913));
    c.map(|v| v * shade)
}
