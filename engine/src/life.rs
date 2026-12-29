//! สมองของแมลงและนก บินหาดอกไม้ เกาะพัก หลบฝน ออกตามเวลาของมัน

use wasm_bindgen::prelude::wasm_bindgen;

use crate::fauna::Fauna;
use crate::math::{Rng, UP, V3, mix, noise3, smoothstep, v3};
use crate::terrain;
use crate::{FloorParams, TreeParams, floor};

const TAU: f32 = std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Butterfly,
    Moth,
    Dragonfly,
    Bird,
    Bee,
    Gnat,
    Firefly,
}

struct Critter {
    kind: Kind,
    p: V3,
    v: V3,
    /// จุดที่กำลังไป
    goal: V3,
    /// เวลาที่เหลือของการเกาะพัก
    rest: f32,
    phase: f32,
    size: f32,
    tint: f32,
    /// ลำดับในพวกเดียวกัน 0 ถึง 1 ใช้ตัดสินว่าโผล่ไหมเมื่อปรับจำนวน
    rank: f32,
    /// ความชัดตอนนี้ ค่อย ๆ โผล่ค่อย ๆ หาย
    seen: f32,
}

impl Critter {
    /// จางจนมองไม่เห็นแล้วไม่ต้องวาด ไม่งั้นเหลือเป็นจุดค้างบนจอ
    fn shown(&self) -> f32 {
        if self.seen < 0.02 { 0.0 } else { self.seen }
    }

    /// ตัวมีปีก สิบค่า ตำแหน่ง 3 · หันซ้ายขวา · ก้มเงย · มุมปีก · กว้างปีก · ลึกปีก · สี · ชนิด
    fn wing(&self, clock: f32) -> Option<[f32; 10]> {
        let (span, chord, kind) = match self.kind {
            Kind::Butterfly => (0.075, 0.095, 0.0),
            Kind::Moth => (0.06, 0.07, 1.0),
            Kind::Dragonfly => (0.125, 0.048, 2.0),
            Kind::Bird => (0.42, 0.62, 3.0),
            _ => return None,
        };
        let (p, v) = (self.p, self.v);
        let flat = (v.x * v.x + v.z * v.z).sqrt();
        let pitch = v.y.atan2(flat.max(0.05)).clamp(-0.6, 0.6);
        let k = self.size * self.shown();
        Some([
            p.x,
            p.y,
            p.z,
            v.x.atan2(v.z),
            pitch,
            flap(self, clock),
            span * k,
            chord * k,
            self.tint,
            kind,
        ])
    }

    /// ตัวจุดเล็ก หกค่า ตำแหน่ง 3 · ขนาด · ความสว่าง · ชนิด (0 ผึ้ง 1 แมลงหวี่ 2 หิ่งห้อย)
    fn dot(&self, clock: f32) -> Option<[f32; 6]> {
        let (size, glow, kind) = match self.kind {
            Kind::Bee => (0.017, 1.0, 0.0),
            Kind::Gnat => (0.006, 1.0, 1.0),
            Kind::Firefly => {
                // กะพริบเป็นจังหวะ สว่างวาบแล้วค่อยจาง
                let beat = (clock * mix(0.28, 0.46, self.tint) + self.phase).fract();
                (
                    0.05,
                    smoothstep(0.0, 0.08, beat) * smoothstep(0.62, 0.12, beat),
                    2.0,
                )
            }
            _ => return None,
        };
        let p = self.p;
        Some([
            p.x,
            p.y,
            p.z,
            size * self.size * self.shown(),
            glow * self.shown(),
            kind,
        ])
    }
}

/// ลำดับเลขชนิดแมลงที่หน้าเว็บใช้ตอนวางตัวเดียว
const BUGS: [Kind; 6] = [
    Kind::Butterfly,
    Kind::Moth,
    Kind::Dragonfly,
    Kind::Bee,
    Kind::Gnat,
    Kind::Firefly,
];

/// แมลงตัวเดียวที่จุดกลาง ปีกขยับตามเวลา ได้สิบค่าถ้ามีปีก หกค่าถ้าเป็นจุดเล็ก แบบเดียวกับของทั้งฝูง
///
/// kind คือ 0 ผีเสื้อ 1 ผีเสื้อกลางคืน 2 แมลงปอ 3 ผึ้ง 4 แมลงหวี่ 5 หิ่งห้อย · tint เลือกสี 0 ถึง 1
/// flying กระพือปีกแบบกำลังบิน ไม่อย่างนั้นเกาะพักขยับปีกช้า ๆ พอให้ดูทรง
#[wasm_bindgen]
#[must_use]
pub fn bug_model(kind: usize, tint: f32, clock: f32, flying: bool) -> Vec<f32> {
    let Some(&kind) = BUGS.get(kind) else {
        return Vec::new();
    };
    let bug = Critter {
        kind,
        p: V3::default(),
        v: v3(0.0, 0.0, 0.01),
        goal: V3::default(),
        rest: if flying { 0.0 } else { 1.0 },
        phase: 0.0,
        size: 1.0,
        tint,
        rank: 0.0,
        seen: 1.0,
    };
    let wing = bug.wing(clock).map(|w| w.to_vec());
    wing.or_else(|| bug.dot(clock).map(|d| d.to_vec()))
        .unwrap_or_default()
}

/// สภาพรอบตัวที่แมลงรู้สึก
#[wasm_bindgen]
#[derive(Clone, Copy, Default)]
pub struct Mood {
    pub night: f32,
    pub rain: f32,
    pub gust: f32,
    pub relief: f32,
    pub butterflies: f32,
    pub bees: f32,
    pub dragonflies: f32,
    pub fireflies: f32,
    pub birds: f32,
    pub rabbits: f32,
    pub hedgehogs: f32,
    pub deer: f32,
    pub squirrels: f32,
    /// หิมะหนากี่เมตร
    pub deep: f32,
}

#[wasm_bindgen]
impl Mood {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

#[wasm_bindgen]
pub struct Life {
    list: Vec<Critter>,
    blooms: Vec<V3>,
    rng: Rng,
    clock: f32,
    fauna: Fauna,
    mood: Mood,
}

/// ตำแหน่งรัง ว่างหรือไม่ครบคือไม่มีรัง
fn nest_at(q: &[f32]) -> Option<V3> {
    match q {
        [x, y, z] => Some(v3(*x, *y, *z)),
        _ => None,
    }
}

/// แถบปรับจำนวนได้ถึงสองเท่า จึงเตรียมไว้สองเท่าของค่าตั้งต้น
const CREW: [(Kind, usize); 7] = [
    (Kind::Butterfly, 44),
    (Kind::Moth, 16),
    (Kind::Dragonfly, 30),
    (Kind::Bird, 18),
    (Kind::Bee, 48),
    (Kind::Gnat, 150),
    (Kind::Firefly, 360),
];

#[wasm_bindgen]
impl Life {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(params: &FloorParams, tree: &TreeParams, nest: &[f32]) -> Self {
        let p = params.safe();
        let mut rng = Rng::new(p.seed ^ 0x11FE);
        let mut blooms: Vec<V3> = floor::flower_spots(&p)
            .iter()
            .map(|&(q, tall, _)| q + UP * (tall * 0.86))
            .collect();
        // จุดเกาะบนลำต้นและกิ่งต่ำ เผื่อปรับดอกไม้เหลือศูนย์
        for i in 0..14 {
            let a = i as f32 / 14.0 * TAU;
            blooms.push(v3(a.cos() * 0.8, 1.0 + 0.16 * i as f32, a.sin() * 0.8));
        }
        let mut list = Vec::new();
        for (kind, count) in CREW {
            for i in 0..count {
                let home = place(&mut rng, kind, p.relief);
                list.push(Critter {
                    kind,
                    p: home,
                    v: v3(0.0, 0.0, 0.01),
                    goal: place(&mut rng, kind, p.relief),
                    rest: 0.0,
                    phase: rng.range(0.0, 100.0),
                    size: rng.range(0.75, 1.25),
                    tint: rng.unit(),
                    rank: (i as f32 + 0.5) / count as f32,
                    seen: 0.0,
                });
            }
        }
        Life {
            list,
            blooms,
            rng,
            clock: 0.0,
            fauna: Fauna::new(&p, tree, nest_at(nest)),
            mood: Mood::default(),
        }
    }

    /// ต้นไม้เปลี่ยนทรงหรือรังย้าย สัตว์บนพื้นอยู่ที่เดิม
    pub fn plant(&mut self, tree: &TreeParams, nest: &[f32]) {
        self.fauna.plant(tree, nest_at(nest));
    }

    /// ท่าของสัตว์ทุกตัวในชนิด เมทริกซ์ 16 ค่าต่อชิ้นต่อตัว
    #[must_use]
    pub fn animals(&self, kind: usize) -> Vec<f32> {
        self.fauna.poses(kind, self.clock)
    }

    #[must_use]
    pub fn shades(&self) -> Vec<f32> {
        self.fauna.shades(&self.mood)
    }

    pub fn step(&mut self, dt: f32, mood: &Mood) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.clock += dt;
        self.mood = *mood;
        self.fauna.step(dt, self.clock, mood);
        for c in &mut self.list {
            let there = presence(c.kind, mood)
                * smoothstep(c.rank, c.rank + 0.02, 0.5 * amount(c.kind, mood));
            c.seen += (there - c.seen) * (dt * 1.4).min(1.0);
            if c.seen > 0.004 {
                fly(c, dt, self.clock, mood, &self.blooms, &mut self.rng);
            }
        }
    }

    /// ตัวมีปีกทั้งหมด สิบค่าต่อตัว
    #[must_use]
    pub fn winged(&self) -> Vec<f32> {
        let rows = self.list.iter().filter_map(|c| c.wing(self.clock));
        rows.flatten().collect()
    }

    /// ตัวจุดเล็กทั้งหมด หกค่าต่อตัว
    #[must_use]
    pub fn dots(&self) -> Vec<f32> {
        let rows = self.list.iter().filter_map(|c| c.dot(self.clock));
        rows.flatten().collect()
    }
}

fn amount(kind: Kind, m: &Mood) -> f32 {
    match kind {
        Kind::Butterfly | Kind::Moth => m.butterflies,
        Kind::Dragonfly => m.dragonflies,
        Kind::Bird => m.birds,
        Kind::Bee | Kind::Gnat => m.bees,
        Kind::Firefly => m.fireflies,
    }
}

/// ออกมาให้เห็นแค่ไหนตามเวลาและฝน
fn presence(kind: Kind, m: &Mood) -> f32 {
    let day = 1.0 - smoothstep(0.35, 0.75, m.night);
    let dark = smoothstep(0.45, 0.85, m.night);
    let dry = 1.0 - smoothstep(0.15, 0.6, m.rain);
    match kind {
        Kind::Butterfly | Kind::Bee | Kind::Dragonfly => day * mix(0.0, 1.0, dry),
        Kind::Gnat => (1.0 - 0.7 * dark) * dry,
        Kind::Bird => day * (1.0 - smoothstep(0.5, 0.9, m.rain)),
        Kind::Moth => dark * dry,
        Kind::Firefly => dark * (1.0 - smoothstep(0.3, 0.9, m.rain)),
    }
}

fn place(rng: &mut Rng, kind: Kind, relief: f32) -> V3 {
    let a = rng.range(0.0, TAU);
    let (near, far, low, high) = match kind {
        Kind::Bird => (24.0, 46.0, 17.0, 29.0),
        Kind::Dragonfly => (2.5, 13.0, 0.7, 3.4),
        Kind::Firefly => (1.4, 21.0, 0.15, 4.6),
        Kind::Gnat => (1.4, 9.0, 0.7, 4.2),
        Kind::Moth => (1.2, 8.0, 0.8, 5.5),
        Kind::Butterfly | Kind::Bee => (1.6, 13.0, 0.4, 3.6),
    };
    let r = mix(near, far, rng.unit().sqrt());
    let (x, z) = (a.cos() * r, a.sin() * r);
    v3(
        x,
        terrain::height(x, z, relief) + mix(low, high, rng.unit().powf(1.4)),
        z,
    )
}

fn fly(c: &mut Critter, dt: f32, clock: f32, m: &Mood, blooms: &[V3], rng: &mut Rng) {
    if c.rest > 0.0 {
        c.rest -= dt;
        c.v = c.v * 0.6 + v3(c.phase.sin(), 0.0, c.phase.cos()) * 0.002;
        return;
    }
    let (pace, turn, wild) = match c.kind {
        Kind::Butterfly => (0.95, 2.6, 1.7),
        Kind::Moth => (0.9, 3.0, 2.0),
        Kind::Dragonfly => (3.6, 3.4, 0.5),
        Kind::Bird => (7.5, 0.55, 0.7),
        Kind::Bee => (1.5, 4.0, 1.2),
        Kind::Gnat => (0.55, 5.0, 2.4),
        Kind::Firefly => (0.24, 1.1, 0.34),
    };
    let gap = c.goal - c.p;
    let near = gap.len();
    if near < 0.09 + pace * 0.05 {
        arrive(c, m, blooms, rng);
    }
    // ทิศส่ายมาจากเวลาอย่างเดียว ถ้าผูกกับตำแหน่งด้วยจะล็อกไปกับตัวแล้วบินหลุดออกไปเรื่อย ๆ
    let t = clock * 1.1 + c.phase * 3.7;
    let wobble = |salt: u32| noise3(v3(t, c.phase, 0.5), salt);
    let stray = v3(wobble(501), wobble(502), wobble(503)) * wild;
    // ใกล้จุดเกาะแล้วบินนิ่งขึ้น ไม่ส่ายเลยเป้า
    let calm = smoothstep(0.1, 1.2, near);
    let slow = if c.kind == Kind::Bird {
        1.0
    } else {
        mix(0.45, 1.0, calm)
    };
    let mut want = gap.norm() * (pace * slow) + stray * calm;
    want += v3(m.gust * 0.12, 0.0, 0.03 * m.gust) * calm;
    // ลมแรงแค่ไหนก็กลับเข้าลาน
    let leash = if c.kind == Kind::Bird { 50.0 } else { 23.0 };
    let flat = c.p.x.hypot(c.p.z);
    if flat > leash {
        want =
            want - v3(c.p.x, 0.0, c.p.z) * (0.25 * (flat - leash).min(6.0) / flat * (1.0 + pace));
    }
    c.v = c.v.lerp(want, (dt * turn).min(1.0));
    // ผีเสื้อบินกระดกขึ้นลงตามจังหวะปีก
    let bob = if c.kind == Kind::Butterfly {
        0.35 * (clock * 9.0 + c.phase).sin() * calm
    } else {
        0.0
    };
    c.p += (c.v + UP * bob) * dt;
    keep_out(c, m);
}

fn arrive(c: &mut Critter, m: &Mood, blooms: &[V3], rng: &mut Rng) {
    let settles = matches!(c.kind, Kind::Butterfly | Kind::Bee | Kind::Moth);
    let on_bloom = blooms.iter().any(|b| (*b - c.goal).len() < 0.001);
    if settles && on_bloom {
        c.p = c.goal;
        c.rest = if c.kind == Kind::Bee {
            rng.range(0.8, 2.6)
        } else {
            rng.range(2.5, 9.0)
        };
    } else if c.kind == Kind::Dragonfly {
        c.rest = rng.range(0.2, 1.6);
    }
    c.goal = if settles && !blooms.is_empty() && rng.unit() < 0.7 {
        // ลองหลายดอกแล้วเอาดอกที่ใกล้ที่สุด จะได้ไม่บินข้ามลานทุกครั้ง
        let mut best = blooms[rng.next_u32() as usize % blooms.len()];
        for _ in 0..6 {
            let b = blooms[rng.next_u32() as usize % blooms.len()];
            let gap = (b - c.p).len();
            if gap > 0.2 && gap < (best - c.p).len() {
                best = b;
            }
        }
        best
    } else {
        place(rng, c.kind, m.relief)
    };
}

/// ไม่ทะลุลำต้น ไม่มุดดิน
fn keep_out(c: &mut Critter, m: &Mood) {
    let flat = (c.p.x * c.p.x + c.p.z * c.p.z).sqrt();
    let trunk = if c.p.y < 3.6 { 0.95 } else { 0.0 };
    if flat < trunk && c.rest <= 0.0 && c.goal.len() > 1.4 {
        let out = v3(c.p.x, 0.0, c.p.z).norm();
        c.p += out * (trunk - flat);
        c.v += out * 0.3;
    }
    let floor = terrain::ground(c.p.x, c.p.z, m.relief, m.deep) + 0.06;
    if c.p.y < floor {
        c.p.y = floor;
        c.v.y = c.v.y.abs() * 0.5;
    }
}

fn flap(c: &Critter, clock: f32) -> f32 {
    let t = clock + c.phase;
    match c.kind {
        // เกาะอยู่ หุบปีกแล้วขยับช้า ๆ
        Kind::Butterfly | Kind::Moth if c.rest > 0.0 => 0.95 + 0.42 * (t * 1.7).sin(),
        Kind::Butterfly => 0.35 + 0.95 * (t * 26.0).sin(),
        Kind::Moth => 0.2 + 0.8 * (t * 38.0).sin(),
        Kind::Dragonfly => 0.10 + 0.30 * (t * 90.0).sin(),
        // นกกระพือเป็นชุด สลับร่อน
        Kind::Bird => {
            let beat = smoothstep(-0.2, 0.5, (t * 0.55).sin());
            0.12 + beat * 0.62 * (t * 11.0).sin()
        }
        _ => 0.0,
    }
}
