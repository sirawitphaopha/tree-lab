//! ข้อตรวจประจำไฟล์ของรูปร่างสัตว์ ดินปั้น และข้อต่อ

use super::*;
use crate::fauna::clay::{Clay, eye, hair, lump};
use crate::fauna::rig::Turn;
use crate::math::UP;

fn at(m: &Mesh, i: u32) -> V3 {
    let i = i as usize * 3;
    v3(m.positions[i], m.positions[i + 1], m.positions[i + 2])
}

/// กล่องที่ครอบตัว มุมต่ำสุดกับสูงสุด
fn bounds(kind: Species) -> (V3, V3) {
    let (bones, hide) = build(kind);
    let m = hide::sew(&bones, hide);
    (0..m.vertex_count()).map(|i| at(&m, i)).fold(
        (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0)),
        |(lo, hi), p| {
            (
                v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
                v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
            )
        },
    )
}

fn check_body(kind: Species, tall: (f32, f32), long: (f32, f32)) {
    let (lo, hi) = bounds(kind);
    assert!((tall.0..tall.1).contains(&hi.y), "{kind:?} สูง {}", hi.y);
    let l = hi.z - lo.z;
    assert!((long.0..long.1).contains(&l), "{kind:?} ยาว {l}");
    assert!(lo.y.abs() < 0.05, "{kind:?} เท้าอยู่ที่ {}", lo.y);
    assert!(
        (lo.x + hi.x).abs() < 0.12 * (hi.x - lo.x),
        "{kind:?} ซ้ายขวาไม่เท่ากัน"
    );
}

// ตรวจไฟล์: fauna/clay.rs
#[test]
fn clay_balls_come_out_round() {
    let ball = [lump([0.0, 0.0, 0.0, 0.1], [0.0, 0.0, 0.001, 0.1], 0.01)];
    let mut m = Mesh::default();
    Clay { lumps: &ball }.skin(&mut m, 0.012, |_, _| [1.0; 3]);
    assert!(m.vertex_count() > 200);
    for i in 0..m.vertex_count() {
        assert!((at(&m, i).len() - 0.1).abs() < 0.003);
    }
    let pair = [
        ball[0],
        lump([0.16, 0.0, 0.0, 0.1], [0.16, 0.0, 0.001, 0.1], 0.06),
    ];
    let gap = v3(0.08, 0.07, 0.0);
    let merged = Clay { lumps: &pair }.dist(gap);
    assert!(merged < pair[0].dist(gap) - 0.004, "ก้อนไม่หลอมติดกัน");
    let mut m = Mesh::default();
    hair(
        &mut m,
        V3::default(),
        UP * 0.1,
        0.01,
        v3(0.0, 0.0, 1.0),
        [[0.1; 3], [0.9; 3]],
    );
    assert_eq!((m.vertex_count(), m.indices.len()), (3, 6));
    assert!((at(&m, 2) - UP * 0.1).len() < 1e-5 && m.colors[6] > m.colors[0]);
    let mut m = Mesh::default();
    eye(&mut m, V3::default(), v3(1.0, 0.0, 0.0), 0.01);
    let shiny = m
        .colors
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|c| c[0] > 0.5)
        .count();
    assert!(
        shiny > 0 && shiny * 4 < m.vertex_count() as usize,
        "ตาไม่มีประกาย"
    );
}

// ตรวจไฟล์: fauna/rig.rs
#[test]
fn joints_turn_around_their_pivot() {
    let near = |a: V3, b: V3| assert!((a - b).len() < 1e-4, "{a:?} ไม่ใช่ {b:?}");
    let home = v3(3.0, 1.0, 2.0);
    let ahead = v3(0.0, 0.0, 1.0);
    near(
        Pose::stand(home, 0.0, 0.0, 2.0).spot(ahead),
        home + ahead * 2.0,
    );
    let right = std::f32::consts::FRAC_PI_2;
    let pose = Pose::stand(home, right, 0.0, 1.0);
    near(pose.dir(ahead), v3(1.0, 0.0, 0.0));
    near(pose.dir(UP), UP);
    let pivot = v3(0.1, 0.8, 0.4);
    let bent = pose.bend(pivot, Turn::nod(0.6));
    near(bent.spot(pivot), pose.spot(pivot));
    assert!(bent.dir(ahead).y < -0.5, "ก้มหัวแล้วหน้าต้องลง");
    let gone = pose.bend(pivot, Turn::gone());
    assert!((gone.spot(pivot + UP) - pose.spot(pivot)).len() < 0.001);
    let mut out = Vec::new();
    pose.write(&mut out);
    assert_eq!((out.len(), &out[12..]), (16, &[3.0, 1.0, 2.0, 1.0][..]));
}

// ตรวจไฟล์: fauna/deer.rs
#[test]
fn the_deer_is_built_like_a_deer() {
    check_body(Species::Deer, (1.3, 2.2), (1.1, 2.0));
    let bones = deer::bones();
    let parent = |i: usize| bones[i].parent;
    assert_eq!(parent(deer::HEAD), Some(deer::NECK));
    assert_eq!(parent(deer::ANTLERS), Some(deer::HEAD));
    for leg in 0..4 {
        assert_eq!(parent(deer::SHIN + leg), Some(deer::THIGH + leg));
        assert!(bones[deer::SHIN + leg].pivot.y < bones[deer::THIGH + leg].pivot.y);
    }
}

// ตรวจไฟล์: fauna/small.rs
#[test]
fn small_animals_are_small() {
    check_body(Species::Rabbit, (0.22, 0.42), (0.25, 0.55));
    check_body(Species::Hedgehog, (0.12, 0.26), (0.15, 0.36));
    check_body(Species::Squirrel, (0.08, 0.35), (0.15, 0.5));
}

// ตรวจไฟล์: fauna/bird.rs
#[test]
fn the_bird_has_two_even_wings() {
    check_body(Species::Bird, (0.08, 0.2), (0.12, 0.3));
    let bones = bird::bones();
    let (l, r) = (&bones[bird::WING], &bones[bird::WING + 1]);
    assert!((l.pivot.x + r.pivot.x).abs() < 1e-5 && l.pivot.x.abs() > 0.005);
    assert!(l.trim.is_some() && r.trim.is_some(), "ปีกไม่มีขน");
    assert!(bones[bird::LEGS].pivot.y < bones[bird::HEAD].pivot.y);
}

// ตรวจไฟล์: fauna/hide.rs
#[test]
fn skin_stretches_across_every_joint() {
    for kind in ALL {
        let (bones, hide) = build(kind);
        let m = hide::sew(&bones, hide);
        let mut soft = 0;
        for uv in m.uvs.as_chunks::<2>().0.iter().filter(|uv| uv[1] > 0.3) {
            let (main, side) = (uv[0] as usize % 64, uv[0] as usize / 64);
            let joined = bones[main].parent == Some(side) || bones[side].parent == Some(main);
            assert!(joined, "{kind:?} ผิวยืดข้ามชิ้นที่ไม่ได้ต่อกัน {main} กับ {side}");
            soft += 1;
        }
        assert!(soft > 40, "{kind:?} ข้อพับไม่ยืด ตัวจะแตกเป็นรอย {soft}");
    }
}

// ตรวจไฟล์: fauna/mod.rs
#[test]
fn joints_never_come_apart() {
    let mut f = Fauna::new(&FloorParams::default(), &TreeParams::default(), None);
    let m = mood(|_| ());
    for i in 0..400 {
        f.step(0.05, i as f32 * 0.05, &m);
    }
    for (k, kind) in ALL.into_iter().enumerate() {
        let joints = &f.joints[k].0;
        let list = f.poses(k, 20.0);
        for body in list.chunks(joints.len() * 16) {
            // จุดหมุนของข้อ มองจากชิ้นแม่กับชิ้นลูกต้องเป็นที่เดียวกัน
            let place = |i: usize, q: V3| {
                let w = &body[i * 16..][..16];
                let at = |a: usize| w[a] * q.x + w[a + 4] * q.y + w[a + 8] * q.z + w[a + 12];
                v3(at(0), at(1), at(2))
            };
            for (i, &(parent, pivot)) in joints.iter().enumerate() {
                let Some(p) = parent else { continue };
                let gap = (place(i, pivot) - place(p, pivot)).len();
                assert!(gap < 0.002, "{kind:?} ข้อ {i} หลุดจากตัว {gap} เมตร");
            }
        }
    }
}

// ตรวจไฟล์: fauna/herd.rs
#[test]
fn beasts_walk_around_things() {
    let mut f = Fauna::new(&FloorParams::default(), &TreeParams::default(), None);
    let m = mood(|_| ());
    let (mut deep, mut all, mut worst) = (0, 0, 0.0f32);
    for i in 0..SECONDS * 20 {
        f.step(0.05, i as f32 * 0.05, &m);
        for b in &f.beasts {
            for k in &f.blocks {
                let flat = |q: V3| v3(q.x, 0.0, q.z);
                let (p, ab) = (flat(b.p - k.a), flat(k.b - k.a));
                let t = (p.dot(ab) / ab.dot(ab).max(1e-6)).clamp(0.0, 1.0);
                let into = k.r + b.girth() - (p - ab * t).len();
                all += 1;
                deep += usize::from(into > 0.05);
                worst = worst.max(into);
            }
        }
    }
    assert!(
        deep * 2000 < all && worst < 0.5,
        "เดินทะลุของ {deep} จาก {all} ลึก {worst}"
    );
}

// ตรวจไฟล์: fauna/climb.rs
/// ข้ามกิ่งต้องวิ่งอ้อมตามผิวไม้ ไม่ตัดผ่านเนื้อไม้ และต้องไม่ติดค้างอยู่กับที่
#[test]
fn squirrels_never_cut_through_the_wood() {
    std::thread::scope(|s| {
        for (seed, thickness, crook) in [
            (1, 1.0, 0.3),
            (8, 1.0, 1.0),
            (3, 2.0, 3.0),
            (6, 2.0, 3.0),
            (7, 2.0, 3.0),
            (5, 0.4, 0.0),
        ] {
            s.spawn(move || {
                let tree = TreeParams {
                    thickness,
                    crook,
                    ..TreeParams::default()
                };
                let floor = FloorParams {
                    seed,
                    ..FloorParams::default()
                };
                let mut f = Fauna::new(&floor, &tree, None);
                let m = mood(|_| ());
                let (mut deep, mut air, mut all, mut jump) = (0.0f32, 0, 0, 0.0f32);
                let (mut late, mut longest) = ([0; 14], 0);
                // หน้าเว็บเดินราวหกสิบจังหวะต่อวินาที
                let dt = 1.0 / 60.0;
                let mut last: Vec<V3> = Vec::new();
                for i in 0..SECONDS * 60 {
                    f.step(dt, i as f32 * dt, &m);
                    let now: Vec<V3> = f.squirrels.iter().map(|s| s.at()).collect();
                    if i > 300 {
                        for (p, q) in now.iter().zip(&last) {
                            let gap = f.routes.field().union(*p);
                            all += 1;
                            deep = deep.max(-gap);
                            air += usize::from(gap > 0.09);
                            jump = jump.max((*p - *q).len());
                        }
                    }
                    for (k, s) in f.squirrels.iter().enumerate() {
                        late[k] = if s.behind() > 0.35 { late[k] + 1 } else { 0 };
                        longest = longest.max(late[k]);
                    }
                    last = now;
                }
                let name = format!("เลขสุ่ม {seed} หนา {thickness} คด {crook}");
                assert!(deep < 0.05, "{name} จมในเนื้อไม้ {deep} เมตร");
                assert!(air * 1000 < all, "{name} ลอยจากกิ่ง {air} จาก {all}");
                assert!(jump < 0.25, "{name} วาร์บ {jump} เมตรในภาพเดียว");
                let stuck = longest as f32 * dt;
                assert!(stuck < 8.0, "{name} ติดค้าง {stuck} วินาที");
            });
        }
    });
}
