//! ข้อต่อของตัวสัตว์ ทุกชิ้นปั้นในท่ายืนตรง แล้วหมุนรอบข้อของมัน

use super::clay::Lump;
use crate::math::{V3, v3};
use crate::mesh::Mesh;

/// ตำแหน่งและท่าหมุน เก็บแกนสามแกนกับจุดวาง
#[derive(Clone, Copy)]
pub struct Pose {
    pub x: V3,
    pub y: V3,
    pub z: V3,
    pub p: V3,
}

impl Pose {
    /// วางบนพื้น หน้าหันไปทาง yaw เงยหัวขึ้น pitch
    pub fn stand(p: V3, yaw: f32, pitch: f32, scale: f32) -> Self {
        let ahead = v3(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        Self::facing(p, ahead, v3(0.0, 1.0, 0.0), scale)
    }

    /// หน้าหันไปทาง ahead หลังหันไปทาง up
    pub fn facing(p: V3, ahead: V3, up: V3, scale: f32) -> Self {
        let z = ahead.norm();
        let x = up.cross(z).norm();
        Pose {
            x: x * scale,
            y: z.cross(x) * scale,
            z: z * scale,
            p,
        }
    }

    pub fn spot(&self, q: V3) -> V3 {
        self.p + self.dir(q)
    }

    pub fn dir(&self, q: V3) -> V3 {
        self.x * q.x + self.y * q.y + self.z * q.z
    }

    /// ชิ้นลูกที่หมุนรอบข้อ pivot
    pub fn bend(&self, pivot: V3, t: Turn) -> Pose {
        let [sx, sy, sz] = t.size;
        let (x, y, z) = (
            t.apply(v3(sx, 0.0, 0.0)),
            t.apply(v3(0.0, sy, 0.0)),
            t.apply(v3(0.0, 0.0, sz)),
        );
        let back = pivot - (x * pivot.x + y * pivot.y + z * pivot.z);
        Pose {
            x: self.dir(x),
            y: self.dir(y),
            z: self.dir(z),
            p: self.spot(back),
        }
    }

    pub fn write(&self, out: &mut Vec<f32>) {
        let (x, y, z, p) = (self.x, self.y, self.z, self.p);
        out.extend_from_slice(&[
            x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, p.x, p.y, p.z, 1.0,
        ]);
    }
}

/// มุมหมุนรอบสามแกน เรเดียน · pitch บวกคือก้มลง
#[derive(Clone, Copy)]
pub struct Turn {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
    pub size: [f32; 3],
}

impl Default for Turn {
    fn default() -> Self {
        Turn {
            pitch: 0.0,
            yaw: 0.0,
            roll: 0.0,
            size: [1.0; 3],
        }
    }
}

impl Turn {
    pub fn nod(pitch: f32) -> Self {
        Turn {
            pitch,
            ..Self::default()
        }
    }

    /// ซ่อนชิ้นนี้
    pub fn gone() -> Self {
        Turn {
            size: [0.0001; 3],
            ..Self::default()
        }
    }

    fn apply(&self, v: V3) -> V3 {
        let (s, c) = self.roll.sin_cos();
        let v = v3(v.x * c - v.y * s, v.x * s + v.y * c, v.z);
        let (s, c) = self.pitch.sin_cos();
        let v = v3(v.x, v.y * c - v.z * s, v.y * s + v.z * c);
        let (s, c) = self.yaw.sin_cos();
        v3(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
    }
}

/// สีผิวของชิ้นหนึ่ง คิดจากตำแหน่งกับทิศผิว
pub type Paint = fn(V3, V3) -> [f32; 3];

/// ชิ้นหนึ่งของตัวสัตว์ ผิวของทุกชิ้นหลอมเป็นผืนเดียว แล้วยืดตามข้อเวลาขยับ
pub struct Bone {
    pub pivot: V3,
    /// ลำดับชิ้นแม่ ต้องมาก่อนเสมอ
    pub parent: Option<usize>,
    pub lumps: Vec<Lump>,
    pub paint: Paint,
    /// ของแข็งที่ติดไปกับชิ้นนี้ทั้งชิ้น เช่น ตา เขา ขนหาง ขนปีก
    pub trim: Option<fn(&mut Mesh)>,
}

impl Bone {
    pub fn new(parent: Option<usize>, pivot: [f32; 3], lumps: &[Lump], paint: Paint) -> Self {
        Bone {
            pivot: v3(pivot[0], pivot[1], pivot[2]),
            parent,
            lumps: lumps.to_vec(),
            paint,
            trim: None,
        }
    }

    pub fn with(mut self, trim: fn(&mut Mesh)) -> Self {
        self.trim = Some(trim);
        self
    }
}
