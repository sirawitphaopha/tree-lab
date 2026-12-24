//! ค่าปรับทั้งหมด ค่าตั้งต้นและช่วงที่ปลอดภัยอยู่ที่นี่ที่เดียว หน้าเว็บถามไปใช้

use wasm_bindgen::prelude::wasm_bindgen;

/// ค่านี้คำนวณไม่ได้ให้ใช้ค่าตั้งต้น เกินช่วงให้หยุดที่ขอบ
fn fit(v: f32, or: f32, lo: f32, hi: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { or }
}

/// ค่าปรับของต้นไม้
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct TreeParams {
    pub thickness: f32,
    pub crook: f32,
    pub lumps: f32,
    pub twigs: f32,
    /// ความละเอียดของผิวไม้ มากขึ้นโพลีกอนมากขึ้น
    pub detail: f32,
    pub seed: u32,
    pub bark_scale: f32,
    pub bark_depth: f32,
    pub lichen: f32,
    pub moss: f32,
    pub warmth: f32,
    pub leaves: f32,
    pub vines: f32,
    pub leaf_size: f32,
    pub leaf_tone: f32,
    pub tufts: f32,
    pub ferns: f32,
    pub epiphytes: f32,
    pub orchids: f32,
    pub beard: f32,
    pub brackets: f32,
    /// จำนวนไข่ในรัง ติดลบคือไม่มีรัง
    pub eggs: f32,
}

impl Default for TreeParams {
    fn default() -> Self {
        TreeParams {
            thickness: 1.0,
            crook: 0.3,
            lumps: 1.0,
            twigs: 1.0,
            detail: 1.3,
            seed: 7,
            bark_scale: 1.0,
            bark_depth: 1.0,
            lichen: 0.6,
            moss: 0.6,
            warmth: 0.6,
            leaves: 1.0,
            vines: 1.0,
            leaf_size: 1.0,
            leaf_tone: 0.45,
            tufts: 1.0,
            ferns: 1.0,
            epiphytes: 1.0,
            orchids: 1.0,
            beard: 1.0,
            brackets: 1.0,
            eggs: 4.0,
        }
    }
}

#[wasm_bindgen]
impl TreeParams {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn safe(self) -> Self {
        let b = Self::default();
        TreeParams {
            thickness: fit(self.thickness, b.thickness, 0.4, 2.0),
            crook: fit(self.crook, b.crook, 0.0, 3.0),
            lumps: fit(self.lumps, b.lumps, 0.0, 3.0),
            twigs: fit(self.twigs, b.twigs, 0.0, 2.5),
            detail: fit(self.detail, b.detail, 0.5, 2.2),
            seed: self.seed,
            bark_scale: fit(self.bark_scale, b.bark_scale, 0.3, 3.0),
            bark_depth: fit(self.bark_depth, b.bark_depth, 0.0, 3.0),
            lichen: fit(self.lichen, b.lichen, 0.0, 1.0),
            moss: fit(self.moss, b.moss, 0.0, 1.0),
            warmth: fit(self.warmth, b.warmth, 0.0, 1.0),
            leaves: fit(self.leaves, b.leaves, 0.0, 3.0),
            vines: fit(self.vines, b.vines, 0.0, 3.0),
            leaf_size: fit(self.leaf_size, b.leaf_size, 0.4, 2.0),
            leaf_tone: fit(self.leaf_tone, b.leaf_tone, 0.0, 1.0),
            tufts: fit(self.tufts, b.tufts, 0.0, 3.0),
            ferns: fit(self.ferns, b.ferns, 0.0, 3.0),
            epiphytes: fit(self.epiphytes, b.epiphytes, 0.0, 3.0),
            orchids: fit(self.orchids, b.orchids, 0.0, 3.0),
            beard: fit(self.beard, b.beard, 0.0, 3.0),
            brackets: fit(self.brackets, b.brackets, 0.0, 3.0),
            eggs: fit(self.eggs, b.eggs, -1.0, 6.0),
        }
    }
}

/// ค่าปรับของพื้นป่าและป่ารอบลาน
#[wasm_bindgen]
#[derive(Clone, Copy, Debug)]
pub struct FloorParams {
    pub seed: u32,
    pub relief: f32,
    pub cover: f32,
    pub grass: f32,
    pub weeds: f32,
    pub flowers: f32,
    pub ferns: f32,
    pub saplings: f32,
    pub litter: f32,
    pub stones: f32,
    pub mushrooms: f32,
    pub logs: f32,
    pub forest: f32,
    /// ป่ารอบลานมีกี่ชนิดปนกัน 0 คือชนิดเดียว
    pub variety: f32,
}

impl Default for FloorParams {
    fn default() -> Self {
        FloorParams {
            seed: 7,
            relief: 1.0,
            cover: 1.0,
            grass: 1.0,
            weeds: 1.0,
            flowers: 1.0,
            ferns: 1.0,
            saplings: 1.0,
            litter: 1.0,
            stones: 1.0,
            mushrooms: 1.0,
            logs: 1.0,
            forest: 1.0,
            variety: 1.0,
        }
    }
}

#[wasm_bindgen]
impl FloorParams {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn safe(self) -> Self {
        let much = |v: f32| fit(v, 1.0, 0.0, 2.5);
        FloorParams {
            seed: self.seed,
            relief: much(self.relief),
            cover: much(self.cover),
            grass: much(self.grass),
            weeds: much(self.weeds),
            flowers: much(self.flowers),
            ferns: much(self.ferns),
            saplings: much(self.saplings),
            litter: much(self.litter),
            stones: much(self.stones),
            mushrooms: much(self.mushrooms),
            logs: much(self.logs),
            forest: much(self.forest),
            variety: fit(self.variety, 1.0, 0.0, 1.0),
        }
    }
}
