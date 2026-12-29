//! ของในป่าทีละชิ้น วางเดี่ยวที่จุดกลาง ใช้ตัวปั้นเดียวกับทั้งป่า แก้ชิ้นไหนที่นี่กับในป่าเปลี่ยนพร้อมกัน

use crate::decor::{self, Perch};
use crate::math::{Rng, UP, V3, v3};
use crate::skeleton::{Knot, smooth};
use crate::{Parts, TreeParams, floor, leaves, nest, props, woods};
use wasm_bindgen::prelude::wasm_bindgen;

/// สีเปลือกของกิ่งที่วางรองไว้
const BARK: [f32; 3] = [0.9, 0.82, 0.66];
/// ความสูงกับรัศมีของกิ่งรอง ของที่เกาะต้นไม้วางบนกิ่งนี้
const BRANCH: (f32, f32) = (1.0, 0.13);

/// โต๊ะวางของหนึ่งชิ้น
struct Bench {
    rng: Rng,
    seed: u32,
    /// ช่อง soil เก็บกิ่งไม้ที่รองอยู่ หน้าเว็บซ่อนได้ ไม่ติดไปกับไฟล์ที่บันทึก
    out: Parts,
}

type Make = fn(&mut Bench);

const ITEMS: [(&str, Make); 30] = [
    ("broadleaf", |b| b.tree(0)),
    ("giant", |b| b.tree(1)),
    ("fir", |b| b.tree(2)),
    ("birch", |b| b.tree(3)),
    ("umbrella", |b| b.tree(4)),
    ("palm", |b| b.tree(5)),
    ("bamboo", |b| b.tree(6)),
    ("blossom", |b| b.tree(7)),
    ("snag", |b| b.tree(8)),
    ("sapling", |b| {
        floor::sapling(&mut b.out.leaves, &mut b.out.wood, &mut b.rng, ORIGIN);
    }),
    ("nest", Bench::nest),
    ("treefern", |b| {
        let s = b.branch();
        decor::clump(&mut b.out.leaves, &mut b.rng, &s);
    }),
    ("strapfern", |b| {
        let s = b.branch();
        decor::birds_nest(&mut b.out.leaves, &mut b.rng, &s);
    }),
    ("orchid", |b| {
        let s = b.branch();
        decor::orchid(&mut b.out.leaves, &mut b.rng, &s);
    }),
    ("epiphyte", |b| {
        let s = b.branch();
        decor::epiphyte(&mut b.out.leaves, &mut b.rng, &s);
    }),
    ("tuft", Bench::moss),
    ("beard", |b| {
        let s = b.branch();
        decor::beard(&mut b.out.leaves, &mut b.rng, &s);
    }),
    ("bracket", Bench::shelf),
    ("vine", Bench::vine),
    ("cover", |b| {
        for _ in 0..6 {
            let q = b.near(0.16);
            floor::creeper(&mut b.out.leaves, &mut b.rng, q, b.seed);
        }
    }),
    ("grass", |b| {
        floor::tussock(&mut b.out.leaves, &mut b.rng, ORIGIN, 0.0);
    }),
    ("weeds", |b| {
        floor::weed(&mut b.out.leaves, &mut b.rng, ORIGIN);
    }),
    ("daisy", |b| b.flower(true)),
    ("violet", |b| b.flower(false)),
    ("floorfern", |b| {
        floor::fern(&mut b.out.leaves, &mut b.rng, ORIGIN);
    }),
    ("litter", |b| {
        for i in 0..5 {
            let q = b.near(0.3);
            let lift = 0.006 + 0.004 * i as f32;
            floor::dead_leaves(&mut b.out.leaves, &mut b.rng, q, UP, lift);
        }
    }),
    ("stone", |b| {
        let size = b.rng.range(0.25, 0.6);
        props::stone(&mut b.out.solid, &mut b.rng, ORIGIN, size);
    }),
    ("mushroom", |b| {
        props::mushroom_ring(&mut b.out.solid, &mut b.rng, ORIGIN, 0.0);
    }),
    ("log", Bench::log),
    ("twig", |b| {
        props::stick(&mut b.out.wood, &mut b.rng, ORIGIN, 0.0);
    }),
];

const ORIGIN: V3 = v3(0.0, 0.0, 0.0);

/// ชื่อของทุกชิ้นที่ปั้นเดี่ยวได้
#[wasm_bindgen]
#[must_use]
pub fn item_names() -> Vec<String> {
    ITEMS.iter().map(|(name, _)| (*name).to_owned()).collect()
}

/// ปั้นของหนึ่งชิ้น seed ต่างกันได้คนละตัวของชนิดเดียวกัน ไม่รู้จักชื่อได้ก้อนว่าง
#[wasm_bindgen]
#[must_use]
pub fn build_item(name: &str, seed: u32) -> Parts {
    let mut bench = Bench {
        rng: Rng::new(crate::math::scramble(seed ^ 0x17E4)),
        seed,
        out: Parts::default(),
    };
    if let Some((_, make)) = ITEMS.iter().find(|(n, _)| *n == name) {
        make(&mut bench);
    }
    bench.out
}

impl Bench {
    fn near(&mut self, far: f32) -> V3 {
        v3(self.rng.range(-far, far), 0.0, self.rng.range(-far, far))
    }

    fn tree(&mut self, kind: usize) {
        (self.out.leaves, self.out.wood) = woods::single(kind, self.seed);
    }

    fn flower(&mut self, white: bool) {
        let tall = self.rng.range(0.24, 0.46);
        floor::flower(&mut self.out.leaves, &mut self.rng, ORIGIN, tall, white);
    }

    /// กิ่งนอนที่ของเกาะอยู่ คืนจุดบนหลังกิ่ง
    fn branch(&mut self) -> Perch {
        let (high, r) = BRANCH;
        let knots = [-0.55f32, -0.2, 0.2, 0.55].map(|x| Knot {
            p: v3(x, high - 0.05 * x * x, 0.02 * (x * 5.0).sin()),
            r: r * (1.0 - 0.12 * x),
        });
        // ห่วงถี่พอให้มอสหาผิวเกาะได้ทั่ว
        self.out
            .soil
            .tube(&smooth(&knots, 0.1, 0.012, 0.016), 48, 1.3, BARK);
        Perch {
            p: v3(0.0, high + r * 0.93, 0.0),
            up: UP,
            axis: v3(1.0, 0.0, 0.0),
            r,
        }
    }

    fn moss(&mut self) {
        self.branch();
        let p = TreeParams {
            tufts: 0.02,
            seed: self.seed,
            ..TreeParams::default()
        };
        decor::moss(&mut self.out.leaves, &self.out.soil, &p);
    }

    fn shelf(&mut self) {
        let r = 0.3;
        let knots = [0.0f32, 0.5, 1.0].map(|y| Knot {
            p: v3(0.0, y, -r),
            r,
        });
        self.out
            .soil
            .tube(&smooth(&knots, 0.2, 0.05, 0.1), 40, 1.3, BARK);
        // หันกอมาทางหน้ากล้อง
        let front = std::f32::consts::FRAC_PI_2;
        decor::shelf(&mut self.out.solid, &mut self.rng, front, 0.5, |dir, y| {
            Some((dir * r + v3(0.0, y, -r), dir))
        });
    }

    fn vine(&mut self) {
        let size = self.rng.range(0.5, 0.72);
        let long = self.rng.range(1.6, 2.6);
        let tone = self.rng.range(0.6, 1.0);
        leaves::rope(
            &mut self.out.leaves,
            &mut self.rng,
            v3(0.0, 3.4, 0.0),
            (long, size),
            [0.8 * tone, 0.98 * tone, 0.32 * tone],
            |_| true,
        );
    }

    fn nest(&mut self) {
        let s = self.branch();
        let p = TreeParams {
            seed: self.seed,
            ..TreeParams::default()
        };
        let at = s.p + UP * 0.07;
        nest::build(&mut self.out.wood, &mut self.out.solid, at, &p);
    }

    fn log(&mut self) {
        let (long, r) = (self.rng.range(2.6, 4.6), self.rng.range(0.15, 0.27));
        let Parts {
            wood,
            solid,
            leaves,
            ..
        } = &mut self.out;
        props::log(
            wood,
            solid,
            leaves,
            &mut self.rng,
            (0.0, 0.0, 0.0, long, r),
            0.0,
        );
    }
}
