//! สัตว์ที่เดินบนพื้น กวาง กระต่าย เม่น เดินหากิน หยุดพัก หลบต้นไม้ ขอนไม้ และหินก้อนใหญ่

use super::rig::{Pose, Turn};
use super::{Act, Species, deer};
use crate::Mood;
use crate::math::{Rng, V3, mix, noise3, smoothstep, v3};
use crate::terrain;

const TAU: f32 = std::f32::consts::TAU;

/// สิ่งกีดขวางบนพื้น แกนยาวกับรัศมี
#[derive(Clone, Copy)]
pub struct Block {
    pub a: V3,
    pub b: V3,
    pub r: f32,
}

impl Block {
    /// ทิศออกจากสิ่งกีดขวางในแนวราบ กับระยะถึงผิว
    fn away(&self, p: V3) -> (V3, f32) {
        let flat = |q: V3| v3(q.x, 0.0, q.z);
        let (a, b, p) = (flat(self.a), flat(self.b), flat(p));
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.dot(ab).max(1e-6)).clamp(0.0, 1.0);
        let e = p - a - ab * t;
        let far = e.len();
        let out = if far > 1e-4 {
            e * (1.0 / far)
        } else {
            v3(1.0, 0.0, 0.0)
        };
        (out, far - self.r)
    }
}

struct Habit {
    walk: f32,
    run: f32,
    /// ก้าวครบรอบยาวกี่เมตร
    stride: f32,
    /// ระยะที่ไปแต่ละครั้ง
    trip: (f32, f32),
    rest: (f32, f32),
    home: (f32, f32),
    girth: f32,
    turn: f32,
    /// โอกาสวิ่งแทนเดิน
    dash: f32,
}

fn habit(kind: Species) -> Habit {
    match kind {
        Species::Deer => Habit {
            walk: 0.75,
            run: 4.2,
            stride: 1.15,
            trip: (3.0, 9.0),
            rest: (6.0, 16.0),
            home: (5.0, 17.5),
            girth: 0.55,
            turn: 1.1,
            dash: 0.08,
        },
        Species::Rabbit => Habit {
            walk: 0.8,
            run: 3.6,
            stride: 0.5,
            trip: (0.8, 4.0),
            rest: (1.6, 6.5),
            home: (2.6, 17.0),
            girth: 0.16,
            turn: 4.5,
            dash: 0.22,
        },
        _ => Habit {
            walk: 0.16,
            run: 0.34,
            stride: 0.11,
            trip: (0.6, 2.6),
            rest: (1.0, 4.0),
            home: (2.4, 15.0),
            girth: 0.12,
            turn: 2.2,
            dash: 0.3,
        },
    }
}

pub struct Beast {
    pub kind: Species,
    pub p: V3,
    yaw: f32,
    pace: f32,
    goal: V3,
    moving: bool,
    running: bool,
    left: f32,
    phase: f32,
    /// ก้มกินหญ้าแค่ไหน 0 ถึง 1
    graze: f32,
    hungry: bool,
    tilt: f32,
    size: f32,
    male: bool,
    salt: f32,
    rank: f32,
    seen: f32,
}

impl Beast {
    pub fn new(kind: Species, i: usize, count: usize, rng: &mut Rng, blocks: &[Block]) -> Self {
        let p = free_spot(kind, None, rng, blocks);
        Beast {
            kind,
            p,
            yaw: rng.range(0.0, TAU),
            pace: 0.0,
            goal: p,
            moving: false,
            running: false,
            left: rng.range(0.0, 5.0),
            phase: rng.unit(),
            graze: 0.0,
            hungry: rng.unit() < 0.6,
            tilt: 0.0,
            size: match kind {
                Species::Deer => rng.range(0.86, 1.08),
                Species::Rabbit => rng.range(0.95, 1.25),
                _ => rng.range(1.1, 1.4),
            },
            male: i.is_multiple_of(2),
            salt: rng.range(0.0, 90.0),
            rank: (i as f32 + 0.5) / count as f32,
            seen: 0.0,
        }
    }

    /// ตัวเดียวบนแท่น ก้าวขาตามเวลาแต่ไม่ไปไหน ขนาดกลาง ๆ ของชนิดนั้น
    pub fn model(kind: Species, act: Act, male: bool, clock: f32) -> Self {
        let h = habit(kind);
        let pace = match act {
            Act::Walk => h.walk,
            Act::Run => h.run,
            Act::Rest | Act::Settle => 0.0,
        };
        let stride = h.stride * mix(1.0, 1.9, smoothstep(h.walk, h.run, pace));
        Beast {
            kind,
            p: V3::default(),
            yaw: 0.0,
            pace,
            goal: V3::default(),
            moving: pace > 0.0,
            running: act == Act::Run,
            left: 0.0,
            phase: (clock * pace / stride).fract(),
            graze: f32::from(u8::from(act == Act::Settle)),
            hungry: act == Act::Settle,
            tilt: 0.0,
            size: match kind {
                Species::Deer => 0.97,
                Species::Rabbit => 1.1,
                _ => 1.25,
            },
            male,
            salt: 0.0,
            rank: 0.0,
            seen: 1.0,
        }
    }

    pub fn step(
        &mut self,
        dt: f32,
        m: &Mood,
        blocks: &[Block],
        others: &[(V3, f32)],
        rng: &mut Rng,
    ) {
        let h = habit(self.kind);
        let much = match self.kind {
            Species::Deer => m.deer,
            Species::Rabbit => m.rabbits,
            _ => m.hedgehogs,
        };
        let there = smoothstep(self.rank, self.rank + 0.02, 0.5 * much);
        self.seen += (there - self.seen) * (dt * 2.5).min(1.0);
        if self.seen < 0.004 {
            // หายไปจริง ๆ ไม่เหลือเงาเท่าปลายเข็มค้างบนพื้น
            self.seen = 0.0;
            return;
        }
        self.left -= dt;
        let gap = v3(self.goal.x - self.p.x, 0.0, self.goal.z - self.p.z);
        if self.moving && (gap.len() < 0.3 * h.girth + 0.12 || self.left < 0.0) {
            self.moving = false;
            self.left = rng.range(h.rest.0, h.rest.1);
            self.hungry = rng.unit() < 0.7;
        } else if !self.moving && self.left < 0.0 {
            // ฝนหนักหลบนิ่ง ๆ ไม่ค่อยออกเดิน
            if rng.unit() < 0.75 * m.rain * m.rain {
                self.left = rng.range(h.rest.0, h.rest.1);
            } else {
                self.goal = free_spot(self.kind, Some(self.p), rng, blocks);
                self.moving = true;
                self.running = rng.unit() < h.dash;
                self.left = 16.0;
            }
        }
        self.walk(dt, &h, gap, blocks, others);
        let eat = f32::from(u8::from(!self.moving && self.hungry && self.pace < 0.1));
        self.graze += (eat - self.graze) * (dt * 1.6).min(1.0);
        let ground = |k: f32| {
            let half = h.girth * 0.8;
            let (x, z) = (
                self.p.x + self.yaw.sin() * half * k,
                self.p.z + self.yaw.cos() * half * k,
            );
            terrain::ground(x, z, m.relief, m.deep)
        };
        let (fore, back) = (ground(1.0), ground(-1.0));
        let want = ((fore - back) / (1.6 * h.girth)).atan().clamp(-0.6, 0.6);
        self.tilt += (want - self.tilt) * (dt * 6.0).min(1.0);
        self.p.y = 0.5 * (fore + back);
    }

    fn walk(&mut self, dt: f32, h: &Habit, gap: V3, blocks: &[Block], others: &[(V3, f32)]) {
        let mut want = if self.moving {
            gap.norm()
        } else {
            v3(0.0, 0.0, 0.0)
        };
        let mut dodge = |out: V3, d: f32| {
            let near = 1.0 - (d - h.girth) / (0.9 + h.girth);
            if near > 0.0 && self.moving {
                // ชนตรง ๆ ให้เลี้ยวอ้อมข้าง ไม่ดันถอยหลัง
                let side = v3(out.z, 0.0, -out.x);
                let turn = if side.dot(want) < 0.0 { -1.0 } else { 1.0 };
                let k = near.min(1.0);
                want = (want + out * (1.6 * k * k) + side * (turn * 1.1 * k)).norm();
            }
        };
        for b in blocks {
            let (out, d) = b.away(self.p);
            dodge(out, d);
        }
        for &(q, r) in others {
            let e = v3(self.p.x - q.x, 0.0, self.p.z - q.z);
            let far = e.len();
            if far > 1e-3 && far < 2.5 {
                dodge(e * (1.0 / far), far - r);
            }
        }
        let mut facing = 1.0;
        if self.moving {
            let mut off = want.x.atan2(want.z) - self.yaw;
            off -= (off / TAU).round() * TAU;
            let most = h.turn * dt * if self.running { 1.8 } else { 1.0 };
            self.yaw += off.clamp(-most, most);
            facing = off.cos().max(0.12);
        }
        let top = if !self.moving {
            0.0
        } else if self.running {
            h.run
        } else {
            h.walk
        };
        let quick = if self.kind == Species::Deer { 2.2 } else { 6.0 };
        self.pace += (top * facing - self.pace) * (dt * quick).min(1.0);
        let stride = h.stride * self.size * mix(1.0, 1.9, smoothstep(h.walk, h.run, self.pace));
        self.phase = (self.phase + self.pace * dt / stride).fract();
        // กระต่ายเคลื่อนที่ตอนลอยตัว เท้าแตะพื้นแล้วชะงัก
        let burst = if self.kind == Species::Rabbit {
            0.35 + 1.3 * (self.phase * std::f32::consts::PI).sin().powi(2)
        } else {
            1.0
        };
        let go = v3(self.yaw.sin(), 0.0, self.yaw.cos()) * (self.pace * burst * dt);
        self.p += go;
        for b in blocks {
            let (out, d) = b.away(self.p);
            if d < h.girth {
                self.p += out * (h.girth - d);
            }
        }
    }

    pub fn girth(&self) -> f32 {
        habit(self.kind).girth
    }

    /// เงาจาง ๆ ใต้ตัว ตำแหน่งกับรัศมี
    pub fn shade(&self) -> [f32; 4] {
        let r = match self.kind {
            Species::Deer => 0.62,
            Species::Rabbit => 0.24,
            _ => 0.17,
        };
        [self.p.x, self.p.y, self.p.z, r * self.size * self.seen]
    }

    pub fn pose(&self, clock: f32) -> (Pose, Vec<Turn>) {
        let scale = self.size * self.seen.max(0.0001);
        match self.kind {
            Species::Deer => self.pose_deer(clock, scale),
            Species::Rabbit => self.pose_rabbit(clock, scale),
            _ => self.pose_hedgehog(scale),
        }
    }

    fn pose_deer(&self, clock: f32, scale: f32) -> (Pose, Vec<Turn>) {
        let h = habit(self.kind);
        let go = smoothstep(0.03, h.walk * 0.8, self.pace);
        let fast = smoothstep(h.walk * 1.3, h.run * 0.8, self.pace);
        let t = clock + self.salt;
        let bob =
            0.012 * go * (self.phase * 2.0 * TAU).cos() + 0.05 * fast * (self.phase * TAU).sin();
        let mut root = Pose::stand(
            self.p + v3(0.0, bob * scale - 0.01, 0.0),
            self.yaw,
            self.tilt - 0.07 * self.graze,
            scale,
        );
        root.p.y += 0.004 * (t * 1.9).sin();
        let mut turns = vec![Turn::default(); 13];
        // เงยมองรอบ ๆ สลับก้มเล็มหญ้า
        let look = 0.75 * noise3(v3(t * 0.16, self.salt, 0.0), 131) * (1.0 - self.graze);
        let stretch = mix(1.0, 1.22, self.graze);
        let nod = 0.05 * go * (self.phase * 2.0 * TAU).sin() - 0.18 * fast;
        turns[deer::NECK] = Turn {
            pitch: 1.75 * self.graze + nod,
            yaw: look * 0.8 + 0.12 * self.graze * (t * 0.7).sin(),
            roll: 0.0,
            size: [1.0, stretch, stretch],
        };
        // ก้มกินหญ้าแล้วปากชี้ลงดิน ไม่พับเข้าหาอก
        turns[deer::HEAD] = Turn {
            pitch: -0.55 * self.graze + 0.07 * self.graze * (t * 6.5).sin() + 0.10 * fast,
            yaw: look * 0.7,
            ..Turn::default()
        };
        if !self.male {
            turns[deer::ANTLERS] = Turn::gone();
        }
        let flick =
            smoothstep(0.35, 0.6, noise3(v3(t * 0.8, 5.0, self.salt), 132)) * (t * 17.0).sin();
        turns[deer::TAIL] = Turn {
            pitch: -0.9 * fast,
            roll: 0.5 * flick,
            ..Turn::default()
        };
        for leg in 0..4 {
            let walk = [0.0f32, 0.5, 0.75, 0.25][leg];
            let trot = [0.0f32, 0.12, 0.55, 0.67][leg];
            let a = (self.phase + mix(walk, trot, fast)) * TAU;
            let swing = mix(0.34, 0.72, fast) * go;
            let fore = leg < 2;
            turns[deer::THIGH + leg] =
                Turn::nod(swing * a.sin() - if fore { 0.0 } else { 0.05 * go });
            let lift = (-a.cos()).max(0.0) * go;
            turns[deer::SHIN + leg] =
                Turn::nod(lift * mix(0.62, 1.35, fast) * if fore { 1.0 } else { 0.8 });
        }
        (root, turns)
    }

    fn pose_rabbit(&self, clock: f32, scale: f32) -> (Pose, Vec<Turn>) {
        let h = habit(self.kind);
        let go = smoothstep(0.05, h.walk * 0.6, self.pace);
        let fast = smoothstep(h.walk * 1.3, h.run * 0.8, self.pace);
        let t = clock + self.salt;
        let half = self.phase * std::f32::consts::PI;
        let hop = half.sin() * go * mix(0.075, 0.15, fast);
        let root = Pose::stand(
            self.p + v3(0.0, hop * scale - 0.004, 0.0),
            self.yaw,
            self.tilt + go * mix(0.30, 0.42, fast) * half.cos(),
            scale,
        );
        let kick = (self.phase * TAU).sin();
        let twitch = smoothstep(0.25, 0.5, noise3(v3(t * 0.9, 7.0, self.salt), 133));
        let turns = vec![
            Turn::default(),
            Turn {
                pitch: 0.62 * self.graze + 0.06 * self.graze * (t * 9.0).sin() - 0.10 * go,
                yaw: 0.6 * noise3(v3(t * 0.3, self.salt, 2.0), 134) * (1.0 - go),
                ..Turn::default()
            },
            Turn {
                pitch: -0.95 * fast - 0.25 * go - 0.35 * self.graze
                    + 0.12 * twitch * (t * 14.0).sin(),
                roll: 0.10 * twitch * (t * 11.0).sin(),
                ..Turn::default()
            },
            Turn::nod(-0.95 * kick * go),
            Turn::nod(-0.95 * kick * go - 0.12 * go),
            Turn::nod(1.05 * kick * go),
            Turn::nod(1.05 * kick * go),
        ];
        (root, turns)
    }

    fn pose_hedgehog(&self, scale: f32) -> (Pose, Vec<Turn>) {
        let go = smoothstep(0.01, 0.08, self.pace);
        let a = self.phase * TAU;
        let mut root = Pose::stand(self.p, self.yaw + 0.10 * go * a.sin(), self.tilt, scale);
        root.p.y += (0.005 * go * (2.0 * a).sin() - 0.014 * self.graze) * scale;
        let leg = |off: f32| Turn::nod(0.65 * go * (a + off).sin());
        let half = std::f32::consts::PI;
        (
            root,
            vec![Turn::default(), leg(0.0), leg(half), leg(half), leg(0.0)],
        )
    }
}

/// ที่ว่างสำหรับไปยืน ไม่ทับสิ่งกีดขวาง from คือที่ยืนตอนนี้
fn free_spot(kind: Species, from: Option<V3>, rng: &mut Rng, blocks: &[Block]) -> V3 {
    let h = habit(kind);
    let mut last = from.unwrap_or(v3(h.home.0 + 1.0, 0.0, 0.0));
    for _ in 0..24 {
        let a = rng.range(0.0, TAU);
        let q = match from {
            Some(p) => p + v3(a.cos(), 0.0, a.sin()) * rng.range(h.trip.0, h.trip.1),
            None => v3(a.cos(), 0.0, a.sin()) * mix(h.home.0, h.home.1, rng.unit().sqrt()),
        };
        let r = q.x.hypot(q.z);
        if r < h.home.0 || r > h.home.1 {
            continue;
        }
        last = q;
        if blocks.iter().all(|b| b.away(q).1 > h.girth + 0.25) {
            return q;
        }
    }
    last
}
