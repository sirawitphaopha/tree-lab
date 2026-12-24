//! สัตว์ทั้งหมดในป่า รูปร่าง นิสัย และท่าทาง หน้าเว็บวาดตามท่าที่คิดให้ตรงนี้

mod bird;
mod clay;
mod climb;
mod deer;
mod flock;
mod herd;
mod hide;
mod rig;
mod small;

use climb::{Routes, Squirrel};
use flock::Flock;
use herd::{Beast, Block};
use hide::Hide;
use rig::{Bone, Pose, Turn};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::field::Field;
use crate::math::{Rng, V3, v3};
use crate::mesh::Mesh;
use crate::{FloorParams, MeshOut, Mood, TreeParams, props, skeleton};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Species {
    Deer,
    Rabbit,
    Hedgehog,
    Squirrel,
    Bird,
}

/// ลำดับนี้คือเลขชนิดที่หน้าเว็บใช้
pub const ALL: [Species; 5] = [
    Species::Deer,
    Species::Rabbit,
    Species::Hedgehog,
    Species::Squirrel,
    Species::Bird,
];

/// ข้อต่อทั้งตัว กับความละเอียดของหนัง
fn build(kind: Species) -> (Vec<Bone>, &'static Hide) {
    match kind {
        Species::Deer => (deer::bones(), &deer::HIDE),
        Species::Rabbit => (small::rabbit(), &small::RABBIT),
        Species::Hedgehog => (small::hedgehog(), &small::HEDGEHOG),
        Species::Squirrel => (small::squirrel(), &small::SQUIRREL),
        Species::Bird => (bird::bones(), &bird::HIDE),
    }
}

/// เผื่อแถบปรับถึงสองเท่า จำนวนตั้งต้นคือครึ่งหนึ่งของนี้
fn crew(kind: Species) -> usize {
    match kind {
        Species::Deer => 8,
        Species::Rabbit => 22,
        Species::Hedgehog => 12,
        Species::Squirrel => 14,
        Species::Bird => 26,
    }
}

/// รูปร่างของสัตว์ชนิดหนึ่ง ผิวผืนเดียว พิกัดภาพเก็บว่าแต่ละจุดขยับตามข้อไหน
///
/// kind คือเลขชนิด 0 กวาง 1 กระต่าย 2 เม่น 3 กระรอก 4 นก
#[wasm_bindgen]
#[must_use]
pub fn build_animal(kind: usize) -> MeshOut {
    MeshOut(ALL.get(kind).map_or_else(Mesh::default, |&k| {
        let (bones, hide) = build(k);
        hide::sew(&bones, hide)
    }))
}

/// จำนวนข้อต่อของชนิดหนึ่ง
#[wasm_bindgen]
#[must_use]
pub fn animal_joints(kind: usize) -> usize {
    ALL.get(kind).map_or(0, |&k| build(k).0.len())
}

/// ข้อต่อของชนิดหนึ่ง เก็บแค่ที่ใช้คิดท่า
struct Joints(Vec<(Option<usize>, V3)>);

pub struct Fauna {
    beasts: Vec<Beast>,
    squirrels: Vec<Squirrel>,
    flock: Flock,
    routes: Routes,
    blocks: Vec<Block>,
    joints: [Joints; 5],
    rng: Rng,
}

impl Fauna {
    pub fn new(floor: &FloorParams, tree: &TreeParams, nest: Option<V3>) -> Self {
        let mut rng = Rng::new(floor.seed ^ 0xFA0A);
        let blocks = blocks(floor);
        let mut beasts = Vec::new();
        for kind in [Species::Deer, Species::Rabbit, Species::Hedgehog] {
            let n = crew(kind);
            beasts.extend((0..n).map(|i| Beast::new(kind, i, n, &mut rng, &blocks)));
        }
        let n = crew(Species::Squirrel);
        let squirrels = (0..n).map(|i| Squirrel::new(i, n, &mut rng)).collect();
        let mut flock = Flock::new(crew(Species::Bird), &mut rng);
        let (limbs, routes) = map_tree(tree);
        flock.plant(&limbs, &routes, nest, &mut rng);
        Fauna {
            beasts,
            squirrels,
            flock,
            routes,
            blocks,
            joints: ALL.map(|k| Joints(build(k).0.iter().map(|b| (b.parent, b.pivot)).collect())),
            rng,
        }
    }

    /// ต้นไม้ถูกปั้นใหม่ กระรอกกับนกย้ายไปอยู่บนทรงใหม่
    pub fn plant(&mut self, tree: &TreeParams, nest: Option<V3>) {
        let (limbs, routes) = map_tree(tree);
        self.flock.plant(&limbs, &routes, nest, &mut self.rng);
        self.routes = routes;
        for s in &mut self.squirrels {
            s.reset();
        }
    }

    pub fn step(&mut self, dt: f32, clock: f32, m: &Mood) {
        let spots: Vec<(V3, f32)> = self.beasts.iter().map(|b| (b.p, b.girth())).collect();
        for b in &mut self.beasts {
            b.step(dt, m, &self.blocks, &spots, &mut self.rng);
        }
        for s in &mut self.squirrels {
            s.step(dt, clock, m, &self.routes, &mut self.rng);
        }
        self.flock.step(dt, clock, m, &mut self.rng);
    }

    /// เมทริกซ์ 4x4 เรียงทีละตัว ในตัวหนึ่งเรียงตามข้อต่อ
    pub fn poses(&self, kind: usize, clock: f32) -> Vec<f32> {
        let Some(&species) = ALL.get(kind) else {
            return Vec::new();
        };
        let list: Vec<(Pose, Vec<Turn>)> = match species {
            Species::Squirrel => self.squirrels.iter().map(|s| s.pose(clock)).collect(),
            Species::Bird => self.flock.list.iter().map(|b| b.pose(clock)).collect(),
            _ => self
                .beasts
                .iter()
                .filter(|b| b.kind == species)
                .map(|b| b.pose(clock))
                .collect(),
        };
        let joints = &self.joints[kind].0;
        let mut out = Vec::with_capacity(joints.len() * list.len() * 16);
        let mut chain: Vec<Pose> = Vec::with_capacity(joints.len());
        for (root, turns) in &list {
            chain.clear();
            for (i, &(parent, pivot)) in joints.iter().enumerate() {
                let base = parent.map_or(*root, |p| chain[p]);
                let turn = turns.get(i).copied().unwrap_or_default();
                let pose = base.bend(pivot, turn);
                pose.write(&mut out);
                chain.push(pose);
            }
        }
        out
    }

    /// เงาจางใต้ตัวสัตว์ สี่ค่าต่อตัว ตำแหน่งกับรัศมี
    pub fn shades(&self, m: &Mood) -> Vec<f32> {
        let ground = self.beasts.iter().map(Beast::shade);
        let birds = self.flock.list.iter().map(|b| b.shade(m));
        ground.chain(birds).flatten().collect()
    }
}

fn map_tree(tree: &TreeParams) -> (Vec<skeleton::Limb>, Routes) {
    let p = tree.safe();
    let limbs = skeleton::limbs(&skeleton::Shot::new(), &p);
    let field = Field::new(&limbs, p.lumps, p.seed);
    let routes = Routes::new(&limbs, field);
    (limbs, routes)
}

/// ลำต้นกับพูพอน ขอนไม้ และหินก้อนใหญ่
fn blocks(floor: &FloorParams) -> Vec<Block> {
    let mut out = vec![Block {
        a: V3::default(),
        b: v3(0.01, 0.0, 0.0),
        r: 1.75,
    }];
    out.extend(props::log_lines(floor).map(|(a, b, r)| Block { a, b, r }));
    out.extend(props::boulders(floor).map(|(q, r)| Block { a: q, b: q, r }));
    out
}

#[cfg(test)]
mod tests;
