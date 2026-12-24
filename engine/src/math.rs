//! เวกเตอร์ ตัวสุ่ม และนอยส์ที่ทุกส่วนใช้ร่วมกัน

use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}

pub const UP: V3 = v3(0.0, 1.0, 0.0);

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}

impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    /// ทิศยาวหนึ่งหน่วย เวกเตอร์ศูนย์คืนทิศขึ้นแทนค่าที่คำนวณไม่ได้
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 1e-8 { self * (1.0 / l) } else { UP }
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self + (o - self) * t
    }
    /// ทิศใดก็ได้ที่ตั้งฉากกับตัวเอง
    pub fn any_side(self) -> V3 {
        let a = if self.y.abs() < 0.9 {
            UP
        } else {
            v3(1.0, 0.0, 0.0)
        };
        self.cross(a).norm()
    }
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}

pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// ตัวสุ่มที่ให้ผลเดิมทุกครั้งเมื่อเลขตั้งต้นเดิม
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(scramble(seed ^ 0x9E37_79B9) | 1)
    }
    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        scramble(self.0)
    }
    /// 0 ถึง 1
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn dir(&mut self) -> V3 {
        let y = self.range(-1.0, 1.0);
        let a = self.range(0.0, std::f32::consts::TAU);
        let r = (1.0 - y * y).max(0.0).sqrt();
        v3(r * a.cos(), y, r * a.sin())
    }
}

pub fn scramble(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

fn hash3(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    let a = (x as u32).wrapping_mul(0x8DA6_B343);
    let b = (y as u32).wrapping_mul(0xD816_3841);
    let c = (z as u32).wrapping_mul(0xCB1A_B31F);
    scramble(a ^ b ^ c ^ seed.wrapping_mul(0x9E37_79B9))
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn grad3(h: u32, x: f32, y: f32, z: f32) -> f32 {
    let u = if h & 8 == 0 { x } else { y };
    let v = match h & 15 {
        0..=3 => y,
        12 | 14 => x,
        _ => z,
    };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// นอยส์สามมิติ ราว -1 ถึง 1
pub fn noise3(p: V3, seed: u32) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let (x, y, z) = (p.x - fx, p.y - fy, p.z - fz);
    let (u, v, w) = (fade(x), fade(y), fade(z));
    let g = |dx: i32, dy: i32, dz: i32| {
        grad3(
            hash3(ix + dx, iy + dy, iz + dz, seed),
            x - dx as f32,
            y - dy as f32,
            z - dz as f32,
        )
    };
    let a = mix(
        mix(g(0, 0, 0), g(1, 0, 0), u),
        mix(g(0, 1, 0), g(1, 1, 0), u),
        v,
    );
    let b = mix(
        mix(g(0, 0, 1), g(1, 0, 1), u),
        mix(g(0, 1, 1), g(1, 1, 1), u),
        v,
    );
    mix(a, b, w)
}

/// นอยส์สองมิติที่ต่อขอบได้สนิท ทุก px ช่องแนวนอนและ py ช่องแนวตั้ง
pub fn tile_noise(x: f32, y: f32, px: i32, py: i32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (x, y) = (x - fx, y - fy);
    let (u, v) = (fade(x), fade(y));
    let g = |dx: i32, dy: i32| {
        let h = hash3((ix + dx).rem_euclid(px), (iy + dy).rem_euclid(py), 0, seed);
        let (gx, gy) = GRAD2[(h & 7) as usize];
        gx * (x - dx as f32) + gy * (y - dy as f32)
    };
    1.4 * mix(mix(g(0, 0), g(1, 0), u), mix(g(0, 1), g(1, 1), u), v)
}

const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
const GRAD2: [(f32, f32); 8] = [
    (1.0, 0.0),
    (-1.0, 0.0),
    (0.0, 1.0),
    (0.0, -1.0),
    (D, D),
    (-D, D),
    (D, -D),
    (-D, -D),
];

/// ช่องของลายสะเก็ดที่จุดนี้ตกอยู่
pub struct CellHit {
    /// ระยะจากขอบช่อง 0 คืออยู่บนรอยต่อพอดี
    pub edge: f32,
    /// ตำแหน่งแนวตั้งเทียบใจกลางช่อง
    pub dy: f32,
    pub id: u32,
}

/// ลายสะเก็ดสุ่มบนตารางที่ต่อขอบได้สนิท
pub fn tile_cells(x: f32, y: f32, px: i32, py: i32, seed: u32) -> CellHit {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut f1, mut f2, mut tilt, mut id) = (f32::MAX, f32::MAX, 0.0, 0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = (ix + dx, iy + dy);
            let h = hash3(cx.rem_euclid(px), cy.rem_euclid(py), 7, seed);
            let jx = (h & 0xFFFF) as f32 / 65_536.0;
            let jy = (h >> 16) as f32 / 65_536.0;
            let (ex, ey) = (cx as f32 + jx - x, cy as f32 + jy - y);
            let d = ex * ex + ey * ey;
            if d < f1 {
                (f2, f1, tilt, id) = (f1, d, ey, h);
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    CellHit {
        edge: f2.sqrt() - f1.sqrt(),
        dy: tilt,
        id: scramble(id),
    }
}
