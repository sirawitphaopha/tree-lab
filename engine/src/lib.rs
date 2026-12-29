//! เครื่องปั้นต้นไม้และป่า หน้าเว็บส่งค่าปรับมา ได้ตาข่ายสามมิติกับภาพลายกลับไป

mod atlas;
mod bark;
mod cards;
mod decor;
mod fauna;
mod field;
mod floor;
mod items;
mod leaves;
mod life;
mod math;
mod mesh;
mod nest;
mod nets;
mod params;
mod props;
mod skeleton;
mod terrain;
mod traced;
mod twigs;
mod wood;
mod woods;

#[cfg(test)]
mod tests;

pub use fauna::{animal_joints, animal_pose, animal_rig, build_animal};
pub use items::{build_item, item_names};
pub use life::{Life, Mood, bug_model};
pub use params::{FloorParams, TreeParams};

use field::Field;
use mesh::Mesh;
use wasm_bindgen::prelude::wasm_bindgen;

/// ตาข่ายหนึ่งก้อน อ่านได้ครั้งเดียว อ่านแล้วข้อมูลย้ายไปฝั่งหน้าเว็บ
#[wasm_bindgen]
pub struct MeshOut(Mesh);

#[wasm_bindgen]
impl MeshOut {
    pub fn positions(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.0.positions)
    }
    pub fn normals(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.0.normals)
    }
    pub fn uvs(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.0.uvs)
    }
    pub fn colors(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.0.colors)
    }
    pub fn indices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.0.indices)
    }
}

/// ก้อนต่าง ๆ แยกตามวัสดุ
#[wasm_bindgen]
#[derive(Default)]
pub struct Parts {
    wood: Mesh,
    leaves: Mesh,
    solid: Mesh,
    soil: Mesh,
}

#[wasm_bindgen]
impl Parts {
    /// ลายเปลือกไม้
    pub fn wood(&mut self) -> MeshOut {
        MeshOut(std::mem::take(&mut self.wood))
    }
    /// แผ่นใบโปร่งใส
    pub fn leaves(&mut self) -> MeshOut {
        MeshOut(std::mem::take(&mut self.leaves))
    }
    /// สีเรียบจากจุด หิน เห็ด ไข่
    pub fn solid(&mut self) -> MeshOut {
        MeshOut(std::mem::take(&mut self.solid))
    }
    pub fn soil(&mut self) -> MeshOut {
        MeshOut(std::mem::take(&mut self.soil))
    }
}

/// ค่าที่เปลี่ยนแล้วต้องปั้นเนื้อไม้ใหม่
#[derive(Clone, Copy, PartialEq)]
struct WoodKey {
    values: [f32; 7],
    seed: u32,
    rough: bool,
}

struct Kept {
    key: WoodKey,
    wood: Mesh,
    field: Field,
    /// ที่ตั้งรังนก หาครั้งเดียวตอนปั้นเนื้อไม้
    nest: math::V3,
}

/// ห้องปั้นที่จำเนื้อไม้รอบล่าสุดไว้ ปรับแค่ใบจึงไม่ต้องปั้นลำต้นซ้ำ
#[wasm_bindgen]
#[derive(Default)]
pub struct Studio {
    kept: Option<Kept>,
}

#[wasm_bindgen]
impl Studio {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build(&mut self, params: &TreeParams, rough: bool) -> Parts {
        let p = params.safe();
        let key = WoodKey {
            values: [
                p.thickness,
                p.crook,
                p.lumps,
                p.bark_scale,
                p.moss,
                p.warmth,
                p.detail,
            ],
            seed: p.seed,
            rough,
        };
        let shot = skeleton::Shot::new();
        let limbs = skeleton::limbs(&shot, &p);
        // มีตัวละเอียดของค่าชุดนี้อยู่แล้ว ไม่ต้องถอยไปใช้ตัวหยาบ
        let fits = |k: &Kept| {
            k.key == key
                || k.key
                    == WoodKey {
                        rough: false,
                        ..key
                    }
        };
        let kept = match self.kept.take().filter(fits) {
            Some(k) => k,
            None => {
                let (wood, field) = wood::build(&limbs, &p, rough);
                let nest = nest::spot(&shot, &limbs, &field);
                Kept {
                    key,
                    wood,
                    field,
                    nest,
                }
            }
        };
        let mut wood = kept.wood.clone();
        let mut solid = Mesh::default();
        let mut spots = decor::perches(&limbs);
        if p.eggs > -0.5 {
            // เว้นที่รอบรัง ใบกับดอกจะได้ไม่แทงทะลุ
            spots.retain(|s| (s.p - kept.nest).len() > 0.62);
        }
        let mut growth = Mesh::default();
        decor::moss(&mut growth, &wood, &p);
        decor::ferns(&mut growth, &spots, &p);
        decor::epiphytes(&mut growth, &spots, &p);
        decor::orchids(&mut growth, &spots, &p);
        decor::beards(&mut growth, &spots, &p);
        decor::brackets(&mut solid, &kept.field, &p);
        if p.eggs > -0.5 {
            nest::build(&mut wood, &mut solid, kept.nest, &p);
        }
        for rope in skeleton::ropes(&shot, &p) {
            wood.tube(&rope, 9, 0.8, [0.95, 0.86, 0.66]);
        }
        let anchors = twigs::grow(&mut wood, &limbs, &shot, &p);
        let mut leaves = leaves::canopy(&anchors, &shot, &p);
        leaves.absorb(growth);
        self.kept = Some(kept);
        Parts {
            wood,
            leaves,
            solid,
            soil: Mesh::default(),
        }
    }

    /// ตำแหน่งรังนกของต้นล่าสุด [x, y, z] ใช้ตั้งมุมกล้อง
    #[must_use]
    pub fn nest(&self) -> Vec<f32> {
        self.kept
            .as_ref()
            .map_or_else(Vec::new, |k| vec![k.nest.x, k.nest.y, k.nest.z])
    }
}

/// ปั้นครั้งเดียวจบ
#[must_use]
pub fn build_tree(params: &TreeParams) -> Parts {
    Studio::new().build(params, false)
}

/// พื้นป่าใกล้ต้น ดิน พืช หิน เห็ด ขอนไม้
#[wasm_bindgen]
#[must_use]
pub fn build_floor(params: &FloorParams) -> Parts {
    let p = params.safe();
    let (mut leaves, mut wood) = floor::grow(&p);
    let mut solid = Mesh::default();
    props::stones(&mut solid, &p);
    props::mushrooms(&mut solid, &p);
    props::logs(&mut wood, &mut solid, &mut leaves, &p);
    Parts {
        wood,
        leaves,
        solid,
        soil: terrain::soil(p.relief),
    }
}

/// ป่ารอบลาน ไม่ทอดเงา จึงแยกจากพื้นใกล้ต้น
#[wasm_bindgen]
#[must_use]
pub fn build_woods(params: &FloorParams) -> Parts {
    let (leaves, wood) = woods::ring(&params.safe());
    Parts {
        wood,
        leaves,
        ..Parts::default()
    }
}

/// ความสูงของดินที่จุดใดก็ได้ กล้องกับฝนใช้
#[wasm_bindgen]
#[must_use]
pub fn ground_height(x: f32, z: f32, relief: f32) -> f32 {
    terrain::height(x, z, relief)
}

#[wasm_bindgen]
pub struct BarkOut(bark::BarkMaps);

#[wasm_bindgen]
impl BarkOut {
    pub fn color(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0.color)
    }
    pub fn normal(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0.normal)
    }
    pub fn surface(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.0.surface)
    }
}

/// ลายเปลือกแถว from ถึงก่อน to ของภาพจัตุรัสกว้าง size
#[wasm_bindgen]
#[must_use]
pub fn paint_bark(size: u32, from: u32, to: u32, params: &TreeParams) -> BarkOut {
    let size = size.clamp(64, 4096);
    let to = to.min(size);
    BarkOut(bark::paint(
        size as usize,
        from.min(to) as usize,
        to as usize,
        &params.safe(),
    ))
}

#[wasm_bindgen]
#[must_use]
pub fn paint_leaves(seed: u32) -> Vec<u8> {
    atlas::paint(seed)
}

/// ความกว้างของแผ่นภาพใบไม้ ความสูงคิดจากจำนวนไบต์ได้
#[wasm_bindgen]
#[must_use]
pub fn leaf_sheet_width() -> u32 {
    atlas::WIDE as u32
}

/// กล้องของภาพต้นฉบับ [x, y, z, มุมเงย, มุมมองแนวตั้งเป็นองศา]
#[wasm_bindgen]
#[must_use]
pub fn photo_camera() -> Vec<f32> {
    skeleton::Shot::new().describe()
}
