//! กระรอก วิ่งไต่ตามผิวกิ่งจริง ข้ามจากลำต้นไปกิ่ง หยุดนั่งสะบัดหาง แล้ววิ่งต่อ

use super::Act;
use super::rig::{Pose, Turn};
use crate::Mood;
use crate::field::Field;
use crate::math::{Rng, UP, V3, noise3, smoothstep, v3};
use crate::skeleton::{Knot, Limb};
use crate::traced::Kind;

/// กิ่งเล็กกว่านี้กระรอกไม่ไป เมตร
/// วิ่งตามเป้าหลังเปลี่ยนกิ่งได้เร็วสุด เมตรต่อวินาที
const CATCH_UP: f32 = 2.6;
/// ตามแล้วไม่ใกล้เข้าไปนานเท่านี้ เปลี่ยนใจ วินาที
const PATIENCE: f32 = 0.5;
const THIN: f32 = 0.045;

struct Way {
    path: Vec<Knot>,
    /// กิ่งแม่ ลำดับจุดบนกิ่งแม่ และจุดแรกของกิ่งนี้ที่โผล่พ้นกิ่งแม่
    stem: Option<(usize, f32, f32)>,
}

/// แผนที่ทางวิ่งบนต้น
pub struct Routes {
    ways: Vec<Way>,
    field: Field,
}

impl Routes {
    pub fn new(limbs: &[Limb], field: Field) -> Self {
        let paths: Vec<Vec<Knot>> = limbs
            .iter()
            .filter(|l| l.kind != Kind::Root)
            .map(|l| {
                let keep = l
                    .path
                    .iter()
                    .take_while(|k| k.r > THIN && k.p.y < 13.5)
                    .count();
                l.path[..keep].to_vec()
            })
            .collect();
        let ways = paths
            .iter()
            .enumerate()
            .map(|(i, path)| Way {
                path: path.clone(),
                stem: if i == 0 { None } else { joint(&paths, i) },
            })
            .collect();
        Routes { ways, field }
    }

    pub fn field(&self) -> &Field {
        &self.field
    }

    fn knot(&self, way: usize, s: f32) -> (Knot, V3) {
        let path = &self.ways[way].path;
        let i = (s.max(0.0) as usize).min(path.len() - 2);
        let t = (s - i as f32).clamp(0.0, 1.0);
        let (a, b) = (path[i], path[i + 1]);
        (
            Knot {
                p: a.p.lerp(b.p, t),
                r: a.r + (b.r - a.r) * t,
            },
            (b.p - a.p).norm(),
        )
    }

    /// จุดบนผิวไม้จากแกนกิ่งออกไปทาง n
    pub fn skin(&self, from: Knot, n: V3) -> V3 {
        let mut far = from.r * 0.3;
        for _ in 0..26 {
            let d = self.field.union(from.p + n * far);
            if d > -0.002 {
                break;
            }
            far += (-d).max(0.004);
        }
        from.p + n * far
    }

    /// กิ่งกับตำแหน่งบนกิ่งที่ผิวอยู่ใกล้จุดนี้ที่สุด ไม่นับโคนที่ยังจมในกิ่งแม่
    fn nearest(&self, p: V3) -> Option<(usize, f32)> {
        let spots = self.ways.iter().enumerate().flat_map(|(i, w)| {
            let from = w.stem.map_or(0, |(_, _, exit)| exit.ceil() as usize + 1);
            let last = w.path.len().saturating_sub(2);
            (from..last).map(move |k| (i, k, (w.path[k].p - p).len() - w.path[k].r))
        });
        spots
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(i, k, _)| (i, k as f32))
    }

    /// ก้าวหนึ่งก้าวบนผิวไม้ ก้าวที่จะตกลงซอกลึกหรือพุ่งไปไกลผิดปกติ ไม่ก้าว
    fn tread(&self, from: V3, step: V3) -> V3 {
        let to = self.onto_bark(from + step);
        let far = (to - from).len() > 3.0 * step.len() + 0.06;
        let sunk = self.field.union(to) < -0.03;
        if (far || sunk) && self.field.union(from).abs() < 0.09 {
            from
        } else {
            to
        }
    }

    /// ดันจุดกลับมาบนผิวไม้ที่ใกล้ที่สุด ตอนข้ามกิ่งจะได้วิ่งอ้อมผิว ไม่ตัดผ่านเนื้อไม้
    fn onto_bark(&self, mut p: V3) -> V3 {
        for _ in 0..8 {
            let d = self.field.union(p);
            // ห่างเกินนี้ไม่มีผิวไม้ให้เกาะ ปล่อยให้กระโดดข้ามไป
            if d.abs() < 0.004 || d > 0.6 {
                break;
            }
            p = p - self.field.slope(p, 0.02) * d;
        }
        p
    }
}

/// กิ่งนี้งอกจากกิ่งไหน
fn joint(paths: &[Vec<Knot>], me: usize) -> Option<(usize, f32, f32)> {
    let root = paths[me].first()?.p;
    let mut best: Option<(f32, usize, usize)> = None;
    for (j, other) in paths.iter().enumerate() {
        if j == me || other.len() < 3 {
            continue;
        }
        for (k, q) in other.iter().enumerate() {
            let gap = (q.p - root).len() - q.r;
            // กิ่งที่งอกจากกันเองสองทางจะวนไม่จบ ให้ลูกมีเลขมากกว่าแม่เสมอ
            if j < me && best.is_none_or(|b| gap < b.0) {
                best = Some((gap, j, k));
            }
        }
    }
    let (_, stem, at) = best?;
    let host = &paths[stem];
    let exit = paths[me]
        .iter()
        .position(|k| {
            host.iter()
                .map(|h| (h.p - k.p).len() - h.r * 0.85)
                .fold(f32::MAX, f32::min)
                > 0.0
        })
        .unwrap_or(0);
    Some((stem, at as f32, exit as f32))
}

pub struct Squirrel {
    way: usize,
    s: f32,
    dir: f32,
    /// ด้านของกิ่งที่เกาะอยู่
    n: V3,
    p: V3,
    /// จุดที่ควรอยู่ห่างจากตัวกี่เมตร ข้ามกิ่งแล้วต้องวิ่งตามไปให้ถึงก่อน
    behind: f32,
    /// ตามอยู่แต่ไม่ใกล้เข้าไปเลยมานานกี่วินาที
    late: f32,
    ahead: V3,
    up: V3,
    pace: f32,
    left: f32,
    running: bool,
    phase: f32,
    salt: f32,
    size: f32,
    rank: f32,
    seen: f32,
    sit: f32,
    placed: bool,
}

impl Squirrel {
    pub fn new(i: usize, count: usize, rng: &mut Rng) -> Self {
        Squirrel {
            way: 0,
            s: 4.0 + 3.0 * i as f32,
            dir: 1.0,
            n: v3(rng.range(-1.0, 1.0), 0.0, rng.range(0.1, 1.0)).norm(),
            p: V3::default(),
            behind: 0.0,
            late: 0.0,
            ahead: UP,
            up: v3(0.0, 0.0, 1.0),
            pace: 0.0,
            left: rng.range(0.0, 2.0),
            running: false,
            phase: rng.unit(),
            salt: rng.range(0.0, 90.0),
            size: rng.range(1.25, 1.55),
            rank: (i as f32 + 0.5) / count as f32,
            seen: 0.0,
            sit: 0.0,
            placed: false,
        }
    }

    /// ตัวเดียวบนแท่นราบ นั่งแทะหรือวิ่งอยู่กับที่
    pub fn model(act: Act, clock: f32) -> Self {
        let running = matches!(act, Act::Walk | Act::Run);
        let pace = if running { 1.9 } else { 0.0 };
        Squirrel {
            way: 0,
            s: 0.0,
            dir: 1.0,
            n: UP,
            p: V3::default(),
            behind: 0.0,
            late: 0.0,
            ahead: v3(0.0, 0.0, 1.0),
            up: UP,
            pace,
            left: 0.0,
            running,
            phase: (clock * 4.0).fract(),
            salt: 0.0,
            size: 1.4,
            rank: 0.0,
            seen: 1.0,
            sit: if running { 0.0 } else { 1.0 },
            placed: true,
        }
    }

    /// ต้นเปลี่ยนทรง เริ่มไต่ใหม่จากลำต้น
    pub fn reset(&mut self) {
        self.way = 0;
        self.placed = false;
    }

    pub fn step(&mut self, dt: f32, clock: f32, m: &Mood, routes: &Routes, rng: &mut Rng) {
        // กลางคืนกับฝนหนักกลับโพรง
        let awake =
            (1.0 - smoothstep(0.55, 0.85, m.night)) * (1.0 - smoothstep(0.55, 0.85, m.rain));
        let there = awake * smoothstep(self.rank, self.rank + 0.02, 0.5 * m.squirrels);
        self.seen += (there - self.seen) * (dt * 2.0).min(1.0);
        if self.seen < 0.004 {
            self.seen = 0.0;
        }
        if self.seen == 0.0 || routes.ways.first().is_none_or(|w| w.path.len() < 3) {
            return;
        }
        self.left -= dt;
        let (here, _) = routes.knot(self.way, self.s);
        if self.left < 0.0 {
            self.running = !self.running || here.r < 0.07;
            self.left = if self.running {
                rng.range(1.2, 5.0)
            } else {
                rng.range(0.7, 4.5)
            };
            if self.running && rng.unit() < 0.3 {
                self.dir = -self.dir;
            }
        }
        let top = if self.running { 1.9 } else { 0.0 };
        self.pace += (top - self.pace) * (dt * 9.0).min(1.0);
        let caught = smoothstep(0.35, 0.1, self.behind);
        if self.late > PATIENCE {
            // หาทางอ้อมไปไม่ถึง เปลี่ยนใจวิ่งต่อบนกิ่งที่ยืนอยู่
            self.late = 0.0;
            if let Some((way, s)) = routes.nearest(self.p) {
                (self.way, self.s) = (way, s);
                self.n = (self.p - routes.knot(way, s).0.p).norm();
            }
        }
        self.travel(self.pace * dt * caught, m.deep, routes, rng);
        let (k, axis) = routes.knot(self.way, self.s);
        self.settle(dt, clock, k, axis, routes);
        self.phase = (self.phase + self.pace * dt / (0.34 * self.size)).fract();
        let want = f32::from(u8::from(!self.running && self.pace < 0.2));
        self.sit += (want - self.sit) * (dt * 5.0).min(1.0);
    }

    /// เดินไปตามแกนกิ่ง ข้ามกิ่งเมื่อถึงรอยต่อ
    fn travel(&mut self, go: f32, deep: f32, routes: &Routes, rng: &mut Rng) {
        let path = &routes.ways[self.way].path;
        let i = (self.s.max(0.0) as usize).min(path.len() - 2);
        let long = (path[i + 1].p - path[i].p).len().max(0.01);
        let before = self.s;
        self.s += self.dir * go / long;
        // ผ่านโคนกิ่งไหน อาจเลี้ยวขึ้นกิ่งนั้น
        for (j, w) in routes.ways.iter().enumerate() {
            let Some((stem, at, exit)) = w.stem else {
                continue;
            };
            let passed = (before - at) * (self.s - at) <= 0.0 && before != self.s;
            if stem == self.way && passed && w.path.len() as f32 > exit + 6.0 && rng.unit() < 0.55 {
                (self.way, self.s, self.dir) = (j, exit, 1.0);
                return;
            }
        }
        let end = routes.ways[self.way].path.len() as f32 - 1.5;
        if self.s > end {
            (self.s, self.dir) = (end, -1.0);
        }
        match routes.ways[self.way].stem {
            Some((stem, at, exit)) if self.s < exit => {
                let up = rng.unit() < 0.6;
                (self.way, self.s, self.dir) = (stem, at, if up { 1.0 } else { -1.0 });
            }
            _ => {
                // ลำต้นลงได้ถึงเหนือดินหรือเหนือหิมะ
                let (k, _) = routes.knot(self.way, self.s);
                if self.s < 0.0 || k.p.y < 0.55 + deep {
                    self.dir = 1.0;
                    self.s = self.s.max(0.0) + go / long;
                }
            }
        }
    }

    /// หาจุดเกาะบนผิวไม้ แล้วค่อย ๆ ขยับไป ไม่กระโดดตอนข้ามกิ่ง
    fn settle(&mut self, dt: f32, clock: f32, k: Knot, axis: V3, routes: &Routes) {
        let side = |v: V3| (v - axis * v.dot(axis)).norm();
        let flat = smoothstep(0.85, 0.5, axis.y.abs());
        // บนกิ่งนอนวิ่งหลังกิ่ง บนลำต้นวนรอบไปเรื่อย ๆ
        let spin =
            axis.cross(self.n) * (0.9 * noise3(v3(clock * 0.25, self.salt, 0.0), 141) * self.pace);
        self.n = side(self.n + spin * dt + UP * (flat * dt * 4.0));
        let p = routes.skin(k, self.n);
        let ahead = axis * self.dir;
        if !self.placed {
            (self.p, self.ahead, self.up, self.placed) = (p, ahead, self.n, true);
            return;
        }
        let gap = p - self.p;
        let nearer = (self.behind - gap.len()) / dt.max(1e-4);
        self.behind = gap.len();
        self.late = if self.behind < 0.35 {
            0.0
        } else if nearer < 0.3 * CATCH_UP {
            self.late + dt
        } else {
            (self.late - dt).max(0.0)
        };
        let most = CATCH_UP * dt;
        let soft = (dt * 13.0).min(1.0);
        let (mut face, mut up) = (ahead, self.n);
        if self.behind * soft <= most {
            self.p = routes.tread(self.p, gap * soft);
        } else {
            // เพิ่งเปลี่ยนกิ่ง วิ่งไปตามผิวไม้ เป้าอยู่หลังกิ่งพอดีให้อ้อมข้างใดข้างหนึ่ง
            up = routes.field.slope(self.p, 0.03);
            let along = gap - up * gap.dot(up);
            face = if along.len() > 0.15 * self.behind {
                along.norm()
            } else {
                (self.ahead - up * self.ahead.dot(up)).norm()
            };
            self.p = routes.tread(self.p, face * most);
        }
        self.ahead = self.ahead.lerp(face, (dt * 10.0).min(1.0)).norm();
        self.up = self.up.lerp(up, soft).norm();
    }

    pub fn pose(&self, clock: f32) -> (Pose, Vec<Turn>) {
        let t = clock + self.salt;
        let go = smoothstep(0.1, 1.2, self.pace);
        let a = self.phase * std::f32::consts::TAU;
        // นั่งตัวตั้งเฉพาะบนกิ่งนอน เกาะลำต้นต้องแนบตัวกับเปลือก
        let level = smoothstep(0.45, 0.85, self.up.y);
        let sit = self.sit * level;
        let cling = self.sit * (1.0 - level);
        let rise = 0.62 * sit + 0.16 * go * a.cos();
        // หันกลับตัวแล้วแกนหน้าอาจทับแกนบน เลี่ยงด้วยแกนข้าง
        let side = self.up.cross(self.ahead);
        let ahead = if side.len() < 0.05 {
            self.up.any_side()
        } else {
            self.ahead
        };
        let flat = (ahead - self.up * ahead.dot(self.up)).norm();
        let nose = flat * rise.cos() + self.up * rise.sin();
        let lift = self.up * ((0.018 * go * a.sin().max(0.0) + 0.012 * sit) * self.size);
        let root = Pose::facing(
            self.p + lift,
            nose,
            self.up,
            self.size * self.seen.max(0.0001),
        );
        let nibble = sit
            * (t * 15.0).sin()
            * smoothstep(-0.1, 0.2, noise3(v3(t * 0.4, 3.0, self.salt), 142));
        let flick = self.sit
            * smoothstep(0.1, 0.3, noise3(v3(t * 0.7, 9.0, self.salt), 143))
            * (t * 13.0).sin();
        let turns = vec![
            Turn::default(),
            Turn {
                pitch: -0.10 * sit - 0.45 * cling + 0.05 * nibble,
                yaw: 0.8 * self.sit * noise3(v3(t * 0.6, self.salt, 1.0), 144),
                ..Turn::default()
            },
            Turn::nod(-0.9 * go * a.sin() - 1.15 * sit - 0.30 * cling + 0.12 * nibble),
            Turn::nod(-0.9 * go * (a + 0.4).sin() - 1.15 * sit - 0.30 * cling + 0.12 * nibble),
            Turn::nod(0.9 * go * a.sin() + 0.50 * sit + 0.25 * cling),
            Turn::nod(0.9 * go * (a + 0.3).sin() + 0.50 * sit + 0.25 * cling),
            Turn::nod(
                -0.85 * go + 0.30 * sit - 0.45 * cling + 0.18 * flick + 0.14 * go * (a + 1.0).sin(),
            ),
            Turn::nod(
                -0.75 * go + 0.15 * sit + 0.10 * cling + 0.40 * flick + 0.25 * go * (a + 2.0).sin(),
            ),
        ];
        (root, turns)
    }

    #[cfg(test)]
    pub fn behind(&self) -> f32 {
        self.behind
    }

    #[cfg(test)]
    pub fn at(&self) -> V3 {
        self.p
    }
}
