//! แผ่นใบหนึ่งแผ่น ใช้กับทุกอย่างที่เป็นใบ

use crate::atlas::Cell;
use crate::math::{Rng, UP, V3, mix, v3};
use crate::mesh::Mesh;

/// กลางทรงพุ่ม ใช้หันแสงของใบให้ดูเป็นก้อนเดียว
pub const CROWN: V3 = v3(0.0, 10.5, 0.0);

pub struct Card {
    pub base: V3,
    pub axis: V3,
    pub wide: f32,
    pub tall: f32,
    /// ปลายแผ่นโน้มลงกี่เมตร
    pub droop: f32,
    pub cell: Cell,
    pub color: [f32; 3],
    /// แนวขวางของแผ่น ไม่ระบุคือสุ่ม
    pub side: Option<V3>,
    /// ทิศรับแสง ไม่ระบุคือคิดจากทรงพุ่ม
    pub light: Option<V3>,
    /// จำนวนท่อนตามยาว มากขึ้นโค้งสวยขึ้น
    pub parts: usize,
}

impl Card {
    pub fn new(base: V3, axis: V3, size: f32, cell: Cell, color: [f32; 3]) -> Self {
        Card {
            base,
            axis,
            wide: size,
            tall: size,
            droop: 0.0,
            cell,
            color,
            side: None,
            light: None,
            parts: 2,
        }
    }

    pub fn put(&self, mesh: &mut Mesh, rng: &mut Rng) {
        let mut side = self
            .side
            .unwrap_or_else(|| self.axis.cross(rng.dir()).norm());
        if self.side.is_none() && rng.unit() < 0.5 {
            side = -side;
        }
        let normal = self.light.unwrap_or_else(|| self.crown_light(side));
        let [u0, v0, u1, v1] = self.cell.rect();
        let mut last = None;
        for i in 0..=self.parts {
            let t = i as f32 / self.parts as f32;
            let q = self.base + self.axis * (self.tall * t) - UP * (self.droop * t * t);
            let v = mix(v1, v0, t);
            let half = side * (self.wide * 0.5);
            let row = mesh.push(q - half, normal, [u0, v], self.color);
            mesh.push(q + half, normal, [u1, v], self.color);
            if let Some(from) = last {
                mesh.tri(from, from + 1, row);
                mesh.tri(from + 1, row + 1, row);
            }
            last = Some(row);
        }
    }

    fn crown_light(&self, side: V3) -> V3 {
        let face = side.cross(self.axis).norm();
        let mid = self.base + self.axis * (self.tall * 0.5);
        let out = (mid - CROWN).norm();
        let face = if face.dot(out + UP) < 0.0 {
            -face
        } else {
            face
        };
        (out * 0.55 + UP * 0.45 + face * 0.6).norm()
    }
}
