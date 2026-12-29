//! พืชบนพื้นป่า ไม้คลุมดิน หญ้า วัชพืช ดอกไม้ เฟิร์น กล้าไม้ ใบไม้แห้ง

use crate::FloorParams;
use crate::atlas::Cell;
use crate::cards::Card;
use crate::math::{Rng, UP, V3, mix, noise3, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::{Knot, smooth};
use crate::terrain;

const TAU: f32 = std::f32::consts::TAU;

/// ที่ว่างบนพื้น สุ่มถี่ใกล้ต้น เว้นที่ยืนของกล้องแรก
fn plot(rng: &mut Rng, near: f32, far: f32, spread: f32, relief: f32) -> V3 {
    loop {
        let a = rng.range(0.0, TAU);
        let r = near + (far - near) * rng.unit().powf(spread);
        let (x, z) = (a.cos() * r, a.sin() * r);
        if (x + 0.4).powi(2) + (z - 21.0).powi(2) > 1.4 {
            return terrain::at(x, z, relief);
        }
    }
}

fn times(base: f32, amount: f32) -> usize {
    (base * amount) as usize
}

fn heading(rng: &mut Rng) -> V3 {
    let yaw = rng.range(0.0, TAU);
    v3(yaw.cos(), 0.0, yaw.sin())
}

/// พืชทั้งหมดเป็นแผ่นใบ ก้อนที่สองคือลำต้นของกล้าไม้
pub fn grow(p: &FloorParams) -> (Mesh, Mesh) {
    let mut leaves = Mesh::default();
    let mut stems = Mesh::default();
    cover(&mut leaves, p);
    grass(&mut leaves, p);
    weeds(&mut leaves, p);
    flowers(&mut leaves, p);
    ferns(&mut leaves, p);
    seedlings(&mut leaves, p);
    saplings(&mut leaves, &mut stems, p);
    litter(&mut leaves, p);
    (leaves, stems)
}

fn cover(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x6205);
    for _ in 0..times(17_000.0, p.cover) {
        let q = plot(&mut rng, 1.4, 34.0, 0.72, p.relief);
        let patch = noise3(q * 0.32, p.seed ^ 61) + 0.3 * noise3(q * 1.1, p.seed ^ 63);
        if terrain::trail(q.x, q.z) > 0.15 || patch > 0.22 {
            continue;
        }
        creeper(mesh, &mut rng, q, p.seed);
    }
}

/// ไม้คลุมดินหนึ่งช่อ ไกลลำต้นช่อใหญ่ขึ้น
pub fn creeper(mesh: &mut Mesh, rng: &mut Rng, q: V3, seed: u32) {
    let axis = (heading(rng) + UP * rng.range(0.3, 1.2)).norm();
    let far = smoothstep(9.0, 28.0, q.len());
    let size = rng.range(0.24, 0.5) * mix(1.0, 2.0, far);
    let tone = rng.range(0.32, 0.85) * (0.85 + 0.5 * noise3(q * 0.9, seed ^ 62));
    let color = [0.72 * tone, 0.95 * tone, 0.5 * tone];
    let base = q + UP * rng.range(-0.03, 0.07);
    Card {
        droop: 0.1,
        ..Card::new(base, axis, size, Cell::Ground, color)
    }
    .put(mesh, rng);
}

fn grass(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x92A5);
    for _ in 0..times(9000.0, p.grass) {
        let q = plot(&mut rng, 1.5, 32.0, 0.7, p.relief);
        let meadow = noise3(q * 0.3, p.seed ^ 64) + 0.35 * noise3(q * 1.0, p.seed ^ 65);
        let edge = terrain::trail(q.x, q.z);
        // หญ้าชอบที่โล่งกับสองข้างทางเดิน
        if edge > 0.6 || (meadow < -0.02 && edge < 0.05) {
            continue;
        }
        tussock(mesh, &mut rng, q, edge);
    }
}

/// กอหญ้า แผ่นไขว้กันสองแผ่น มองจากทางไหนก็เต็มกอ edge คือใกล้ทางเดินแค่ไหน
pub fn tussock(mesh: &mut Mesh, rng: &mut Rng, q: V3, edge: f32) {
    let tall = rng.range(0.22, 0.62)
        * mix(1.0, 0.5, edge)
        * mix(1.0, 1.5, smoothstep(12.0, 28.0, q.len()));
    let tone = rng.range(0.5, 1.05);
    let gold = rng.range(0.0, 0.5);
    let color = [
        mix(0.8, 1.3, gold) * tone,
        tone,
        mix(0.6, 0.55, gold) * tone,
    ];
    upright(
        mesh,
        rng,
        q,
        Upright {
            tall,
            wide: tall * 1.05,
            cell: Cell::Grass,
            color,
            fans: 2,
        },
    );
}

/// แผ่นตั้งไขว้กันหลายแผ่นที่จุดเดียว
#[derive(Clone, Copy)]
struct Upright {
    tall: f32,
    wide: f32,
    cell: Cell,
    color: [f32; 3],
    fans: usize,
}

fn upright(mesh: &mut Mesh, rng: &mut Rng, q: V3, u: Upright) {
    let start = rng.range(0.0, TAU);
    for i in 0..u.fans {
        let a = start + i as f32 / u.fans as f32 * std::f32::consts::PI;
        let side = v3(a.cos(), 0.0, a.sin());
        let axis =
            (UP + side.cross(UP) * rng.range(-0.22, 0.22) + side * rng.range(-0.1, 0.1)).norm();
        Card {
            wide: u.wide,
            side: Some(side),
            light: Some((UP + side.cross(UP) * 0.35).norm()),
            ..Card::new(q - UP * 0.015, axis, u.tall, u.cell, u.color)
        }
        .put(mesh, rng);
    }
}

fn weeds(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x3EED);
    for _ in 0..times(3200.0, p.weeds) {
        let q = plot(&mut rng, 1.3, 26.0, 0.72, p.relief);
        if terrain::trail(q.x, q.z) > 0.75 {
            continue;
        }
        weed(mesh, &mut rng, q);
    }
}

/// วัชพืชใบกว้างหนึ่งกอ
pub fn weed(mesh: &mut Mesh, rng: &mut Rng, q: V3) {
    let tall = rng.range(0.14, 0.46);
    let tone = rng.range(0.45, 1.0);
    let color = [0.85 * tone, tone, 0.62 * tone];
    upright(
        mesh,
        rng,
        q,
        Upright {
            tall,
            wide: tall * 1.1,
            cell: Cell::Weed,
            color,
            fans: 3,
        },
    );
}

/// ที่ขึ้นของดอกไม้ แมลงใช้รายชื่อเดียวกันนี้หาที่เกาะ
pub fn flower_spots(p: &FloorParams) -> Vec<(V3, f32, bool)> {
    let mut rng = Rng::new(p.seed ^ 0xF10E);
    (0..times(620.0, p.flowers))
        .filter_map(|_| {
            let q = plot(&mut rng, 2.0, 22.0, 0.75, p.relief);
            let tall = rng.range(0.24, 0.46);
            let white = noise3(q * 0.22, p.seed ^ 66) > -0.03;
            (terrain::trail(q.x, q.z) < 0.5).then_some((q, tall, white))
        })
        .collect()
}

fn flowers(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0xF10F);
    for (q, tall, white) in flower_spots(p) {
        flower(mesh, &mut rng, q, tall, white);
    }
}

/// ดอกไม้ป่าหนึ่งกอ ดอกขาวหรือดอกม่วง
pub fn flower(mesh: &mut Mesh, rng: &mut Rng, q: V3, tall: f32, white: bool) {
    let cell = if white { Cell::Daisy } else { Cell::Violet };
    let tone = rng.range(0.85, 1.15);
    upright(
        mesh,
        rng,
        q,
        Upright {
            tall,
            wide: tall,
            cell,
            color: [tone; 3],
            fans: 2,
        },
    );
}

fn ferns(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0xFE12);
    for _ in 0..times(230.0, p.ferns) {
        let q = plot(&mut rng, 1.9, 27.0, 0.8, p.relief);
        if terrain::trail(q.x, q.z) > 0.3 {
            continue;
        }
        fern(mesh, &mut rng, q);
    }
}

/// เฟิร์นพื้นหนึ่งกอ ใบโค้งออกรอบกอ
pub fn fern(mesh: &mut Mesh, rng: &mut Rng, q: V3) {
    let big = rng.range(0.45, 1.3);
    let fronds = 9 + (rng.unit() * 6.0) as usize;
    for i in 0..fronds {
        let a = (i as f32 + rng.unit() * 0.6) / fronds as f32 * TAU;
        let out = v3(a.cos(), 0.0, a.sin());
        let axis = (UP * rng.range(0.8, 1.4) + out * 0.8).norm();
        let tall = big * rng.range(0.7, 1.05);
        let tone = rng.range(0.45, 1.0);
        Card {
            wide: tall * 0.5,
            droop: tall * 0.65,
            side: Some(axis.cross(UP).norm()),
            light: Some((UP + out * 0.4).norm()),
            parts: 6,
            ..Card::new(q, axis, tall, Cell::Fern, [0.85 * tone, tone, 0.7 * tone])
        }
        .put(mesh, rng);
    }
}

/// ต้นอ่อนสูงไม่ถึงเข่า
fn seedlings(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x5EED);
    for _ in 0..times(1300.0, p.saplings) {
        let q = plot(&mut rng, 1.7, 28.0, 0.75, p.relief);
        if terrain::trail(q.x, q.z) > 0.35 {
            continue;
        }
        let tall = rng.range(0.2, 0.75);
        let tone = rng.range(0.55, 1.15);
        let cell = if rng.unit() < 0.5 {
            Cell::SprigA
        } else {
            Cell::SprigB
        };
        let color = [0.9 * tone, 1.08 * tone, 0.5 * tone];
        upright(
            mesh,
            &mut rng,
            q,
            Upright {
                tall,
                wide: tall * 0.85,
                cell,
                color,
                fans: 2,
            },
        );
    }
}

fn saplings(leaves: &mut Mesh, stems: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x5A91);
    for _ in 0..times(74.0, p.saplings) {
        let q = plot(&mut rng, 5.0, 27.0, 0.85, p.relief);
        // เว้นแนวหน้ากล้องไว้ให้เห็นต้นใหญ่
        let blocks = q.z > 2.0 && (q.x + 0.4).abs() < 1.5 + (21.0 - q.z).max(0.0) * 0.32;
        if terrain::trail(q.x, q.z) > 0.1 || blocks {
            continue;
        }
        sapling(leaves, stems, &mut rng, q);
    }
}

/// ต้นไม้เล็กหนึ่งต้น สูงหนึ่งถึงสี่เมตร มีลำต้นกับกิ่งจริง
pub fn sapling(leaves: &mut Mesh, stems: &mut Mesh, rng: &mut Rng, q: V3) {
    let tall = rng.range(0.9, 4.2) * rng.range(0.75, 1.0);
    let lean = heading(rng) * (tall * rng.range(0.03, 0.2));
    let r = 0.008 + tall * 0.0085;
    let knots = [0.0f32, 0.35, 0.7, 1.0].map(|t| Knot {
        p: q + lean * (t * t) + UP * (tall * t - 0.04) + rng.dir() * (0.05 * tall * t),
        r: r * (1.0 - 0.75 * t),
    });
    let trunk = smooth(&knots, 5.0, 0.08, 0.25);
    stems.tube(&trunk, 8, 1.1, [0.62, 0.55, 0.42]);
    let boughs = 5 + (tall * 4.5) as usize;
    for i in 0..boughs {
        let t = mix(0.28, 1.0, (i as f32 + rng.unit()) / boughs as f32);
        let k = trunk[((trunk.len() - 1) as f32 * t) as usize];
        let out = (heading(rng) + UP * rng.range(0.25, 0.9)).norm();
        let reach = tall * mix(0.34, 0.12, t) * rng.range(0.7, 1.2);
        let end = k.p + out * reach;
        let twig = [
            k,
            Knot {
                p: k.p.lerp(end, 0.55) + UP * (0.03 * tall),
                r: k.r * 0.5,
            },
            Knot { p: end, r: 0.003 },
        ];
        stems.tube(&twig, 5, 1.0, [0.62, 0.55, 0.42]);
        let tone = rng.range(0.6, 1.2);
        for j in 0..3 {
            let at = k.p.lerp(end, 0.45 + 0.27 * j as f32);
            let axis = (out + rng.dir() * 0.7).norm();
            let size = rng.range(0.28, 0.5) * mix(0.75, 1.25, tall / 4.0);
            let cell = if rng.unit() < 0.5 {
                Cell::SprigA
            } else {
                Cell::SprigB
            };
            Card {
                droop: size * 0.2,
                light: Some((UP + out * 0.6).norm()),
                ..Card::new(at, axis, size, cell, [0.85 * tone, tone, 0.42 * tone])
            }
            .put(leaves, rng);
        }
    }
}

/// ใบแห้งนอนราบตามผิวดิน หนาแน่นใต้ต้นและบนทางเดิน
fn litter(mesh: &mut Mesh, p: &FloorParams) {
    let mut rng = Rng::new(p.seed ^ 0x11AF);
    let total = times(3600.0, p.litter);
    for i in 0..total {
        let q = plot(&mut rng, 0.6, 17.0, 0.7, p.relief);
        let n = terrain::slope(q.x, q.z, p.relief);
        let lift = 0.006 + 0.035 * (i as f32 / total as f32);
        dead_leaves(mesh, &mut rng, q, n, lift);
    }
}

/// แผ่นใบไม้แห้งหนึ่งแผ่น แนบผิวดินที่หันไปทาง n
pub fn dead_leaves(mesh: &mut Mesh, rng: &mut Rng, q: V3, n: V3, lift: f32) {
    let flat = heading(rng);
    let axis = (flat - n * flat.dot(n) + n * rng.range(-0.03, 0.1)).norm();
    let size = rng.range(0.5, 1.05);
    let tone = rng.range(0.5, 1.1);
    Card {
        side: Some(axis.cross(n).norm()),
        light: Some(n),
        parts: 1,
        ..Card::new(
            q + n * lift - axis * (size * 0.5),
            axis,
            size,
            Cell::Litter,
            [tone, tone * 0.95, tone * 0.9],
        )
    }
    .put(mesh, rng);
}
