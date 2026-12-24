//! ชนิดไม้ของป่ารอบลาน แต่ละชนิดวาดทั้งต้นแล้วคืนรัศมีพุ่ม ไม้เขียวทั้งปีอยู่ไฟล์ evergreen

use super::evergreen::{bamboo, fir, palm};
use crate::atlas::Cell;
use crate::cards::Card;
use crate::math::{Rng, UP, V3, mix, noise3, smoothstep, v3};
use crate::mesh::Mesh;
use crate::skeleton::{Knot, smooth};

pub const TAU: f32 = std::f32::consts::TAU;
/// ใบที่ไม่เปลี่ยนสีตามฤดู เลื่อนพิกัดภาพออกไปสองหน่วยให้หน้าเว็บรู้
const EVERGREEN: f32 = 2.0;

/// ที่ปลูกหนึ่งต้น
pub struct Plot<'a> {
    pub leaves: &'a mut Mesh,
    pub trunks: &'a mut Mesh,
    pub rng: Rng,
    pub at: V3,
    pub seed: u32,
}

pub const ALL: [fn(&mut Plot) -> f32; 9] = [
    broadleaf, giant, fir, birch, umbrella, palm, bamboo, blossom, snag,
];

struct Crown {
    middle: V3,
    wide: f32,
    high: f32,
    count: usize,
    /// ใบใหญ่แค่ไหน เล็กสุดถึงใหญ่สุด
    size: (f32, f32),
    color: [f32; 3],
    /// พุ่มโปร่งแค่ไหน 1 คือเหลือแต่เปลือกพุ่ม
    hollow: f32,
}

impl Plot<'_> {
    pub fn stem(&mut self, knots: &[Knot], sides: u32, bark: [f32; 3]) {
        self.trunks
            .tube(&smooth(knots, 3.0, 0.4, 1.1), sides, 1.8, bark);
    }

    /// ลำต้นตั้งเอนนิดหน่อย คืนตำแหน่งตามความสูง
    pub fn trunk(
        &mut self,
        tall: f32,
        r: f32,
        lean: f32,
        bark: [f32; 3],
    ) -> impl Fn(f32) -> V3 + use<> {
        let q = self.at;
        let lean = v3(self.rng.range(-1.0, 1.0), 0.0, self.rng.range(-1.0, 1.0)) * (tall * lean);
        let at = move |t: f32| q + lean * (t * t) + UP * (tall * t - 0.2);
        let knots = [0.0f32, 0.06, 0.35, 0.7, 0.97].map(|t| Knot {
            p: at(t) + self.rng.dir() * (0.022 * tall * t),
            r: r * mix(1.45, 0.26, t.sqrt()),
        });
        self.stem(&knots, 10, bark);
        at
    }

    fn bough(&mut self, from: V3, out: V3, long: f32, r: f32, bark: [f32; 3]) -> V3 {
        let end = from + out * long + UP * (long * 0.12);
        let path = [
            Knot { p: from, r },
            Knot {
                p: from + out * (long * 0.55),
                r: r * 0.6,
            },
            Knot {
                p: end,
                r: r * 0.18,
            },
        ];
        self.trunks.tube(&path, 6, 1.6, bark);
        end
    }

    fn crown(&mut self, c: &Crown) {
        for _ in 0..c.count {
            let d = self.rng.dir();
            let deep = mix(self.rng.unit().powf(0.35), 1.0, c.hollow);
            let p = c.middle + v3(d.x * c.wide, d.y * c.high, d.z * c.wide) * deep;
            let lit = smoothstep(-0.5, 0.9, d.y * 0.7 + 0.5 * noise3(p * 0.5, self.seed));
            let tone = mix(0.16, 0.66, lit) * self.rng.range(0.8, 1.2);
            let size = self.rng.range(c.size.0, c.size.1);
            let axis = (d + UP * 0.2 + self.rng.dir() * 0.5).norm();
            let cell = if self.rng.unit() < 0.5 {
                Cell::SprigA
            } else {
                Cell::SprigB
            };
            Card {
                light: Some((d + UP * 0.55).norm()),
                ..Card::new(
                    p - axis * (size * 0.5),
                    axis,
                    size,
                    cell,
                    c.color.map(|v| v * tone),
                )
            }
            .put(self.leaves, &mut self.rng);
        }
    }

    /// เถาห้อยจากพุ่ม
    fn vines(&mut self, middle: V3, wide: f32, high: f32, count: usize) {
        for _ in 0..count {
            let a = self.rng.range(0.0, TAU);
            let side = v3(a.cos(), 0.0, a.sin());
            let mut c = middle + side * (wide * 0.85) - UP * (high * self.rng.range(0.2, 0.7));
            let tone = self.rng.range(0.16, 0.5);
            for _ in 0..2 + (self.rng.unit() * 4.0) as usize {
                let size = self.rng.range(1.0, 1.7);
                let axis = (self.rng.dir() * 0.1 - UP).norm();
                Card {
                    light: Some((UP + side).norm()),
                    ..Card::new(
                        c,
                        axis,
                        size,
                        Cell::Strand,
                        [0.75 * tone, tone, 0.27 * tone],
                    )
                }
                .put(self.leaves, &mut self.rng);
                c += axis * (size * 0.8);
                if c.y < self.at.y + 0.6 {
                    break;
                }
            }
        }
    }

    /// แผ่นใบที่เขียวทั้งปี
    pub fn evergreen(&mut self, card: &Card) {
        let from = self.leaves.uvs.len();
        card.put(self.leaves, &mut self.rng);
        for u in self.leaves.uvs[from..].iter_mut().step_by(2) {
            *u += EVERGREEN;
        }
    }
}

/// ไม้ใบกว้างพุ่มกลม มีเถาห้อย
fn broadleaf(p: &mut Plot) -> f32 {
    let tall = p.rng.range(8.5, 15.0);
    let r = tall * p.rng.range(0.014, 0.026);
    let bark = [0.30, 0.28, 0.20];
    let at = p.trunk(tall, r, 0.07, bark);
    let wide = tall * p.rng.range(0.18, 0.27);
    for i in 0..6 {
        let a = i as f32 * 2.4 + p.rng.unit();
        let out = v3(a.cos(), 0.55, a.sin()).norm();
        p.bough(at(0.42 + 0.08 * i as f32), out, wide, r * 0.42, bark);
    }
    let hue = p.rng.unit();
    let (middle, high) = (at(0.74), tall * 0.31);
    p.crown(&Crown {
        middle,
        wide,
        high,
        count: 115,
        size: (1.2, 2.1),
        color: [mix(0.62, 1.05, hue), 1.0, mix(0.34, 0.2, hue)],
        hollow: 0.0,
    });
    p.vines(middle, wide, high, 9);
    wide
}

/// ไม้ยางสูงชะลูด เปลือกซีด พุ่มเล็กอยู่บนยอด
fn giant(p: &mut Plot) -> f32 {
    let tall = p.rng.range(17.0, 23.0);
    let r = tall * p.rng.range(0.019, 0.026);
    let bark = [0.62, 0.58, 0.48];
    let at = p.trunk(tall, r, 0.03, bark);
    // พูพอนที่โคน
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU + p.rng.unit();
        let out = v3(a.cos(), 0.0, a.sin());
        let knots = [
            Knot {
                p: at(0.075),
                r: r * 0.55,
            },
            Knot {
                p: p.at + out * (r * 1.6) + UP * 0.35,
                r: r * 0.4,
            },
            Knot {
                p: p.at + out * (r * 3.4) - UP * 0.15,
                r: r * 0.16,
            },
        ];
        p.stem(&knots, 7, bark);
    }
    let wide = tall * 0.17;
    for i in 0..7 {
        let a = i as f32 * 2.4 + p.rng.unit();
        let out = v3(a.cos(), 0.7, a.sin()).norm();
        let from = at(0.74 + 0.03 * i as f32);
        let long = wide * p.rng.range(0.8, 1.1);
        let end = p.bough(from, out, long, r * 0.36, bark);
        p.crown(&Crown {
            middle: end,
            wide: wide * 0.52,
            high: tall * 0.055,
            count: 26,
            size: (1.1, 1.9),
            color: [0.66, 0.96, 0.36],
            hollow: 0.2,
        });
    }
    wide
}

/// ไม้เปลือกขาวหลายลำ ใบเล็กโปร่งเขียวอ่อน
fn birch(p: &mut Plot) -> f32 {
    let stems = 2 + (p.rng.unit() * 3.0) as usize;
    let home = p.at;
    for i in 0..stems {
        let a = i as f32 / stems as f32 * TAU + p.rng.unit();
        p.at = home + v3(a.cos(), 0.0, a.sin()) * p.rng.range(0.25, 0.8);
        let tall = p.rng.range(7.5, 12.5);
        let r = tall * 0.0105;
        let bark = [1.55, 1.50, 1.38];
        let at = p.trunk(tall, r, 0.13, bark);
        for j in 0..7 {
            let t = 0.40 + 0.08 * j as f32;
            let b = j as f32 * 2.4 + p.rng.unit();
            let out = v3(b.cos(), 0.9, b.sin()).norm();
            let end = p.bough(at(t), out, tall * mix(0.17, 0.07, t), r * 0.34, bark);
            p.crown(&Crown {
                middle: end,
                wide: tall * 0.10,
                high: tall * 0.085,
                count: 13,
                size: (0.75, 1.25),
                color: [1.10, 1.22, 0.42],
                hollow: 0.0,
            });
        }
    }
    p.at = home;
    2.4
}

/// ไม้แผ่กว้าง พุ่มแบนเป็นชั้นแบบร่ม
fn umbrella(p: &mut Plot) -> f32 {
    let tall = p.rng.range(8.0, 12.0);
    let r = tall * p.rng.range(0.026, 0.034);
    let bark = [0.40, 0.30, 0.22];
    let fork = p.at + UP * (tall * 0.34);
    let base = [
        Knot {
            p: p.at - UP * 0.2,
            r: r * 1.4,
        },
        Knot {
            p: p.at + UP * (tall * 0.17) + p.rng.dir() * 0.2,
            r,
        },
        Knot {
            p: fork,
            r: r * 0.86,
        },
    ];
    p.stem(&base, 11, bark);
    let wide = tall * p.rng.range(0.44, 0.56);
    let arms = 6 + (p.rng.unit() * 3.0) as usize;
    for i in 0..arms {
        let a = (i as f32 + p.rng.unit() * 0.5) / arms as f32 * TAU;
        let out = v3(a.cos(), 0.0, a.sin());
        let reach = wide * p.rng.range(0.45, 0.9);
        let top = tall * p.rng.range(0.80, 1.0);
        let end = p.at + out * reach + UP * top;
        let knots = [
            Knot {
                p: fork - UP * 0.25,
                r: r * 0.62,
            },
            Knot {
                p: p.at + out * (reach * 0.42) + UP * (tall * 0.62),
                r: r * 0.42,
            },
            Knot {
                p: end,
                r: r * 0.10,
            },
        ];
        p.stem(&knots, 8, bark);
        p.crown(&Crown {
            middle: end + UP * 0.2,
            wide: wide * 0.42,
            high: tall * 0.065,
            count: 34,
            size: (1.0, 1.7),
            color: [0.72, 1.02, 0.30],
            hollow: 0.0,
        });
    }
    wide * 0.8
}

/// ไม้ดอก พุ่มเตี้ยกลมออกดอกทั้งปี
fn blossom(p: &mut Plot) -> f32 {
    let tall = p.rng.range(5.0, 8.0);
    let r = tall * 0.020;
    let bark = [0.30, 0.20, 0.17];
    let at = p.trunk(tall, r, 0.11, bark);
    let wide = tall * 0.32;
    for i in 0..6 {
        let a = i as f32 * 2.4 + p.rng.unit();
        let out = v3(a.cos(), 0.8, a.sin()).norm();
        p.bough(at(0.34 + 0.07 * i as f32), out, wide * 0.9, r * 0.45, bark);
    }
    // สีดอกคูณกับสีใบบนแผ่นภาพ จึงต้องดันแดงกับน้ำเงินขึ้น
    const HUES: [[f32; 3]; 3] = [[2.6, 0.95, 2.3], [3.0, 1.9, 0.5], [2.7, 0.7, 0.8]];
    let hue = HUES[p.rng.next_u32() as usize % HUES.len()];
    for (color, count) in [([0.66, 1.0, 0.34], 52), (hue, 64)] {
        p.crown(&Crown {
            middle: at(0.76),
            wide,
            high: tall * 0.27,
            count,
            size: (0.8, 1.4),
            color,
            hollow: 0.3,
        });
    }
    wide
}

/// ไม้ยืนตาย เหลือกิ่งแห้ง
fn snag(p: &mut Plot) -> f32 {
    let tall = p.rng.range(6.5, 12.0);
    let r = tall * 0.022;
    let bark = [0.58, 0.55, 0.50];
    let at = p.trunk(tall, r, 0.08, bark);
    for i in 0..9 {
        let t = p.rng.range(0.35, 0.95);
        let a = i as f32 * 2.4 + p.rng.unit();
        let out = v3(a.cos(), p.rng.range(0.1, 0.9), a.sin()).norm();
        let long = tall * mix(0.24, 0.08, t) * p.rng.range(0.5, 1.2);
        let end = p.bough(at(t), out, long, r * 0.36, bark);
        for _ in 0..2 {
            let d = (out + p.rng.dir() * 0.8).norm();
            p.bough(end - out * (long * 0.35), d, long * 0.4, r * 0.10, bark);
        }
    }
    p.vines(at(0.8), tall * 0.10, tall * 0.1, 5);
    tall * 0.16
}
