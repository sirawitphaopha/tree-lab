//! นกที่บินไปมาระหว่างกิ่ง และนกคู่ที่ผลัดกันกกไข่ในรัง

use super::bird;
use super::climb::Routes;
use super::rig::{Pose, Turn};
use crate::Mood;
use crate::math::{Rng, UP, V3, mix, noise3, smoothstep, v3};
use crate::skeleton::Limb;
use crate::terrain;
use crate::traced::Kind;

/// คู่พ่อแม่คือสองตัวแรกของฝูง
const PAIR: usize = 2;
/// ตอนกกไข่ท้องแผ่ออกกี่เท่า
const WIDE: f32 = 1.38;

enum Act {
    Perch,
    /// กำลังบิน จุดคุมเส้นโค้งสี่จุด ความคืบหน้า และเวลาทั้งหมด
    Fly {
        line: [V3; 4],
        t: f32,
        long: f32,
    },
    Brood,
}

pub struct Bird {
    act: Act,
    p: V3,
    ahead: V3,
    left: f32,
    fold: f32,
    beat: f32,
    salt: f32,
    size: f32,
    rank: f32,
    seen: f32,
    /// บินไปรัง ถึงแล้วกกไข่
    homing: bool,
}

/// ฝูงนกกับที่เกาะทั้งหมดบนต้น
pub struct Flock {
    pub list: Vec<Bird>,
    perches: Vec<V3>,
    nest: Option<V3>,
    /// ใครกกอยู่ กับเวลาก่อนผลัดเวร
    sitter: usize,
    shift: f32,
}

impl Flock {
    pub fn new(count: usize, rng: &mut Rng) -> Self {
        let list = (0..count)
            .map(|i| Bird {
                act: Act::Perch,
                p: v3(0.0, 6.0, 0.0),
                ahead: v3(0.0, 0.0, 1.0),
                left: rng.range(0.0, 4.0),
                fold: 1.0,
                beat: rng.unit(),
                salt: rng.range(0.0, 90.0),
                size: if i < PAIR { 1.7 } else { rng.range(1.15, 1.6) },
                rank: if i < PAIR {
                    0.012
                } else {
                    (i as f32 + 0.5) / count as f32
                },
                seen: 0.0,
                homing: false,
            })
            .collect();
        Flock {
            list,
            perches: Vec::new(),
            nest: None,
            sitter: 0,
            shift: 12.0,
        }
    }

    /// ต้นเปลี่ยนทรง หาที่เกาะใหม่ทั้งต้น
    pub fn plant(&mut self, limbs: &[Limb], routes: &Routes, nest: Option<V3>, rng: &mut Rng) {
        self.perches.clear();
        for l in limbs.iter().filter(|l| l.kind != Kind::Root) {
            for i in (3..l.path.len().saturating_sub(1)).step_by(5) {
                let k = l.path[i];
                let axis = (l.path[i + 1].p - k.p).norm();
                if axis.y.abs() > 0.72 || !(2.6..12.5).contains(&k.p.y) || k.r < 0.02 {
                    continue;
                }
                let q = routes.skin(k, (UP - axis * axis.y).norm());
                if routes.field().union(q + UP * 0.13) > 0.08 {
                    self.perches.push(q);
                }
            }
        }
        if self.perches.is_empty() {
            self.perches.push(v3(3.0, 0.0, 3.0));
        }
        self.nest = nest;
        for b in &mut self.list {
            b.act = Act::Perch;
            b.homing = false;
            b.p = self.perches[rng.next_u32() as usize % self.perches.len()];
            let a = rng.range(0.0, std::f32::consts::TAU);
            b.ahead = v3(a.cos(), 0.0, a.sin());
        }
        if let Some(n) = nest {
            self.sitter = 0;
            self.shift = rng.range(10.0, 16.0);
            self.list[0].act = Act::Brood;
            self.list[0].p = seat(n);
        }
    }

    pub fn step(&mut self, dt: f32, clock: f32, m: &Mood, rng: &mut Rng) {
        let calm = m.night < 0.6 && m.rain < 0.55;
        self.take_turns(dt, calm, rng);
        for i in 0..self.list.len() {
            let there = smoothstep(self.list[i].rank, self.list[i].rank + 0.02, 0.5 * m.birds);
            let b = &mut self.list[i];
            b.seen += (there - b.seen) * (dt * 2.5).min(1.0);
            if b.seen < 0.004 {
                // หายไปจริง ๆ ไม่เหลือเงาเท่าปลายเข็มค้างบนพื้น
                b.seen = 0.0;
                continue;
            }
            b.left -= dt;
            if matches!(b.act, Act::Perch) && b.left < 0.0 {
                if calm {
                    let to = self.choose(i, m, rng);
                    self.list[i].depart(to, rng);
                } else {
                    b.left = rng.range(3.0, 9.0);
                }
            }
            self.list[i].step(dt, clock, rng);
        }
    }

    /// ตัวที่กกออกไปหากินก่อน เว้นช่วงให้เห็นไข่ แล้วอีกตัวบินมากกแทน
    fn take_turns(&mut self, dt: f32, calm: bool, rng: &mut Rng) {
        let Some(nest) = self.nest else {
            return;
        };
        // นกซ่อนอยู่เพราะเลื่อนแถบเป็นศูนย์ หยุดนาฬิกาผลัดเวรไว้ ไม่งั้นกลับมาแล้วนั่งซ้อนกัน
        if self.list[..PAIR].iter().any(|b| b.seen < 0.5) {
            return;
        }
        self.shift -= dt;
        if self.shift > 0.0 || !calm {
            return;
        }
        if matches!(self.list[self.sitter].act, Act::Brood) {
            let to = self.far_perch(self.list[self.sitter].p, rng);
            self.list[self.sitter].depart(to, rng);
            self.shift = rng.range(6.0, 11.0);
        } else {
            // อีกตัวยังบินเข้ารังอยู่ รอก่อน
            if self.list[self.sitter].homing {
                return;
            }
            self.sitter = (self.sitter + 1) % PAIR;
            let b = &mut self.list[self.sitter];
            b.depart(seat(nest), rng);
            b.homing = true;
            self.shift = rng.range(20.0, 34.0);
        }
    }

    fn far_perch(&self, from: V3, rng: &mut Rng) -> V3 {
        let mut best = self.perches[rng.next_u32() as usize % self.perches.len()];
        for _ in 0..5 {
            let q = self.perches[rng.next_u32() as usize % self.perches.len()];
            if (q - from).len() > (best - from).len() {
                best = q;
            }
        }
        best
    }

    fn choose(&self, i: usize, m: &Mood, rng: &mut Rng) -> V3 {
        // บางทีลงมาหากินบนพื้น
        if rng.unit() < 0.28 {
            let (a, r) = (rng.range(0.0, std::f32::consts::TAU), rng.range(3.0, 12.0));
            let (x, z) = (a.cos() * r, a.sin() * r);
            return v3(x, terrain::ground(x, z, m.relief, m.deep), z);
        }
        let mut q = self.far_perch(self.list[i].p, rng);
        // ไม่เกาะซ้อนตัวอื่น
        for _ in 0..6 {
            if self.list.iter().all(|b| (b.p - q).len() > 0.45) {
                break;
            }
            q = self.perches[rng.next_u32() as usize % self.perches.len()];
        }
        q
    }
}

/// จุดนั่งกกในอ่างรัง
fn seat(nest: V3) -> V3 {
    nest - UP * 0.066
}

impl Bird {
    fn depart(&mut self, to: V3, rng: &mut Rng) {
        let from = self.p;
        let gap = (to - from).len();
        let out = |q: V3| v3(q.x, 0.0, q.z).norm();
        // บินอ้อมออกนอกพุ่ม ไม่ทะลุกิ่ง
        let wide = 0.6 + 0.28 * gap;
        let sway = v3(
            rng.range(-1.0, 1.0),
            rng.range(-0.2, 0.8),
            rng.range(-1.0, 1.0),
        ) * (0.16 * gap);
        let line = [
            from,
            from + out(from) * wide + UP * (0.35 + 0.05 * gap) + sway,
            to + out(to) * wide + UP * (0.7 + 0.08 * gap),
            to,
        ];
        self.act = Act::Fly {
            line,
            t: 0.0,
            long: 0.7 + gap / 4.6,
        };
        self.homing = false;
    }

    fn step(&mut self, dt: f32, clock: f32, rng: &mut Rng) {
        self.beat = (self.beat + dt * 7.5).fract();
        let folded = !matches!(self.act, Act::Fly { .. });
        self.fold += (f32::from(u8::from(folded)) - self.fold) * (dt * 9.0).min(1.0);
        match &mut self.act {
            Act::Fly { line, t, long } => {
                *t += dt / *long;
                let s = t.min(1.0);
                // ออกตัวแล้วเร่ง ใกล้ถึงแล้วชะลอ
                let e = s * s * (3.0 - 2.0 * s) * 0.6 + s * 0.4;
                let at = |e: f32| {
                    let u = 1.0 - e;
                    line[0] * (u * u * u)
                        + line[1] * (3.0 * u * u * e)
                        + line[2] * (3.0 * u * e * e)
                        + line[3] * (e * e * e)
                };
                self.p = at(e);
                let ahead = (at((e + 0.03).min(1.0)) - at((e - 0.03).max(0.0))).norm();
                self.ahead = self.ahead.lerp(ahead, (dt * 8.0).min(1.0)).norm();
                if s >= 1.0 {
                    self.act = if self.homing { Act::Brood } else { Act::Perch };
                    self.homing = false;
                    self.left = rng.range(2.5, 11.0);
                }
            }
            Act::Perch | Act::Brood => {
                let level = v3(self.ahead.x, 0.0, self.ahead.z).norm();
                let turn = 0.9 * noise3(v3(clock * 0.2, self.salt, 4.0), 151) * dt;
                let level = (level + v3(level.z, 0.0, -level.x) * turn).norm();
                self.ahead = self.ahead.lerp(level, (dt * 6.0).min(1.0)).norm();
            }
        }
    }

    /// ตัวเดียวบนแท่น เกาะนิ่ง กระพือปีกอยู่กับที่ หรือหมอบกกไข่
    pub fn model(act: super::Act, clock: f32) -> Self {
        let flying = matches!(act, super::Act::Walk | super::Act::Run);
        Bird {
            act: match act {
                super::Act::Rest => Act::Perch,
                super::Act::Settle => Act::Brood,
                super::Act::Walk | super::Act::Run => Act::Fly {
                    line: [V3::default(); 4],
                    t: 0.15,
                    long: 1.0,
                },
            },
            p: V3::default(),
            ahead: v3(0.0, 0.0, 1.0),
            left: 0.0,
            fold: if flying { 0.0 } else { 1.0 },
            beat: (clock * 7.5).fract(),
            salt: 0.0,
            size: 1.35,
            rank: 0.0,
            seen: 1.0,
            homing: false,
        }
    }

    /// บนพื้นมีเงาใต้ตัว บนกิ่งไม่มี
    pub fn shade(&self, m: &Mood) -> [f32; 4] {
        let y = terrain::ground(self.p.x, self.p.z, m.relief, m.deep);
        let near = smoothstep(0.5, 0.0, self.p.y - y);
        [self.p.x, y, self.p.z, 0.11 * self.size * self.seen * near]
    }

    pub fn pose(&self, clock: f32) -> (Pose, Vec<Turn>) {
        let t = clock + self.salt;
        let brood = matches!(self.act, Act::Brood);
        let landing = match self.act {
            Act::Fly { t, .. } => smoothstep(0.82, 0.97, t),
            _ => 0.0,
        };
        // กระพือเป็นชุดสลับร่อน ตอนขึ้นกับลงกระพือตลอด
        let glide = match self.act {
            Act::Fly { t, .. } if t > 0.2 && t < 0.8 => {
                smoothstep(-0.05, 0.2, noise3(v3(clock * 1.1, self.salt, 0.0), 152))
            }
            _ => 0.0,
        };
        let peck = if brood || self.fold < 0.9 {
            0.0
        } else {
            smoothstep(0.22, 0.4, noise3(v3(t * 0.35, self.salt, 8.0), 153))
                * (0.5 + 0.5 * (t * 8.0).sin())
        };
        let rise = 0.75 * landing * (1.0 - self.fold)
            + 0.12 * self.fold * f32::from(u8::from(!brood))
            - 0.5 * peck;
        let level = self.ahead;
        let up = if level.y.abs() > 0.95 {
            v3(0.0, 0.0, 1.0)
        } else {
            UP
        };
        let side = up.cross(level).norm();
        let top = level.cross(side);
        let nose = level * rise.cos() + top * rise.sin();
        let puff = if brood {
            1.12 + 0.012 * (t * 2.2).sin()
        } else {
            1.0
        };
        let mut root = Pose::facing(self.p, nose, top, self.size * puff * self.seen.max(0.0001));
        if brood {
            // ฟูขนแผ่ท้องคลุมไข่
            root.x = root.x * WIDE;
        }
        let flap = mix(
            0.95 * (self.beat * std::f32::consts::TAU).sin() + 0.12,
            0.16,
            glide,
        );
        let wing = |s: f32| Turn {
            roll: s * mix(flap, if brood { 0.02 } else { -0.06 }, self.fold),
            pitch: self.fold * if brood { 0.24 } else { 0.40 },
            yaw: s * self.fold * 1.5,
            size: [mix(1.0, 0.70, self.fold), 1.0, mix(1.0, 0.46, self.fold)],
        };
        let mut turns = vec![Turn::default(); 5];
        // นกหันหัวเป็นจังหวะ ไม่หมุนเรื่อย ๆ
        let look = noise3(v3((t * 0.9).floor() * 3.7, self.salt, 0.0), 154);
        turns[bird::HEAD] = Turn {
            pitch: 0.10 * self.fold + 0.5 * peck,
            yaw: 1.6 * look * self.fold,
            // ตัวแผ่กว้างแต่หัวคงเดิม
            size: if brood {
                [1.0 / WIDE, 1.0, 1.0]
            } else {
                [1.0; 3]
            },
            ..Turn::default()
        };
        turns[bird::WING] = wing(1.0);
        turns[bird::WING + 1] = wing(-1.0);
        turns[bird::LEGS] = if brood {
            Turn::gone()
        } else {
            Turn::nod(1.35 * (1.0 - self.fold) * (1.0 - landing))
        };
        (root, turns)
    }

    #[cfg(test)]
    pub fn at(&self) -> V3 {
        self.p
    }

    #[cfg(test)]
    pub fn brooding(&self) -> bool {
        matches!(self.act, Act::Brood)
    }
}
