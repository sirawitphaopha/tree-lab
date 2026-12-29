//! ข้อตรวจของตัวปั้นทีละชิ้น และท่าสัตว์ตัวเดียวบนแท่น

use super::check_mesh;
use crate::mesh::Mesh;
use crate::{Parts, animal_joints, animal_pose, animal_rig, bug_model, build_item, item_names};

fn meshes(p: &Parts) -> [&Mesh; 3] {
    [&p.wood, &p.leaves, &p.solid]
}

// ตรวจไฟล์: items.rs
#[test]
fn every_item_stands_alone_near_the_middle() {
    let names = item_names();
    for name in &names {
        for seed in [1, 2, 77] {
            let out = build_item(name, seed);
            let full: Vec<&Mesh> = meshes(&out)
                .into_iter()
                .filter(|m| m.vertex_count() > 0)
                .collect();
            assert!(!full.is_empty(), "{name} ว่างเปล่า");
            for m in full {
                check_mesh(m);
                let far = m
                    .positions
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|p| p[0].hypot(p[2]))
                    .fold(0.0, f32::max);
                assert!(far < 15.0, "{name} เลยออกไป {far} เมตร");
            }
        }
    }
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), names.len(), "มีชื่อซ้ำ");
}

// ตรวจไฟล์: items.rs
#[test]
fn seeds_give_different_pieces_and_strangers_give_nothing() {
    for name in item_names() {
        let [a, b, again] = [1, 2, 1].map(|s| {
            let out = build_item(&name, s);
            meshes(&out).map(|m| m.positions.clone())
        });
        assert_ne!(a, b, "{name} สุ่มแล้วได้ตัวเดิม");
        assert_eq!(a, again, "{name} เลขเดิมต้องได้ตัวเดิม");
    }
    let none = build_item("มังกร", 1);
    assert!(meshes(&none).iter().all(|m| m.vertex_count() == 0));
}

// ตรวจไฟล์: fauna/mod.rs fauna/herd.rs fauna/climb.rs fauna/flock.rs
#[test]
fn model_animals_hold_each_act_in_place() {
    for kind in 0..5 {
        let mut seen: Vec<Vec<f32>> = Vec::new();
        // กระรอกเดินกับวิ่งเป็นท่าเดียวกัน นกก็เช่นกัน จึงเทียบแค่ยืนกับวิ่ง
        for act in [0, 2] {
            for clock in [0.0, 0.13, 7.7] {
                let pose = animal_pose(kind, act, true, clock);
                assert_eq!(pose.len(), animal_joints(kind) * 16);
                assert!(pose.iter().all(|v| v.is_finite()));
                let body = &pose[12..15];
                assert!(
                    body.iter().all(|v| v.abs() < 0.4),
                    "ชนิด {kind} ท่า {act} เดินหนีจากแท่น {body:?}"
                );
            }
            seen.push(animal_pose(kind, act, true, 0.13));
        }
        assert_ne!(seen[0], seen[1], "ชนิด {kind} ยืนกับวิ่งเหมือนกัน");
        let moving = animal_pose(kind, 2, true, 0.2);
        assert_ne!(seen[1], moving, "ชนิด {kind} วิ่งแต่ขาไม่ขยับ");
    }
    assert!(animal_pose(9, 0, true, 0.0).is_empty());
    assert!(animal_pose(0, 9, true, 0.0).is_empty());
    let (buck, doe) = (animal_pose(0, 0, true, 0.0), animal_pose(0, 0, false, 0.0));
    assert_ne!(buck, doe, "กวางตัวเมียต้องไม่มีเขา");
}

// ตรวจไฟล์: fauna/mod.rs
#[test]
fn rigs_hang_from_parents_that_come_first() {
    for kind in 0..5 {
        let rig = animal_rig(kind);
        let bones = rig.as_chunks::<4>().0;
        assert_eq!(bones.len(), animal_joints(kind));
        assert!(bones[0][0] < 0.0, "ข้อแรกต้องเป็นลำตัว");
        for (i, b) in bones.iter().enumerate().skip(1) {
            assert!(
                b[0] >= 0.0 && (b[0] as usize) < i,
                "ชนิด {kind} ข้อ {i} ห้อยผิดที่"
            );
        }
    }
    assert!(animal_rig(9).is_empty());
}

// ตรวจไฟล์: life.rs
#[test]
fn model_bugs_sit_still_and_move_their_wings() {
    for kind in 0..3 {
        let [a, b] = [0.0, 0.5].map(|t| bug_model(kind, 0.3, t, false));
        assert_eq!(a.len(), 10);
        assert_eq!(a[..3], [0.0; 3]);
        assert_ne!(a[5], b[5], "แมลงชนิด {kind} ปีกไม่ขยับ");
        assert!(a[6] > 0.0 && a[7] > 0.0);
        let swing = |flying| {
            let angles = (0..40).map(|i| bug_model(kind, 0.3, i as f32 * 0.02, flying)[5]);
            let (low, high) = angles.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
            high - low
        };
        if kind < 2 {
            assert!(swing(true) > swing(false), "ผีเสื้อบินต้องกระพือกว้างกว่าตอนเกาะ");
        }
    }
    for kind in 3..6 {
        let dot = bug_model(kind, 0.3, 0.2, false);
        assert_eq!(dot.len(), 6);
        assert!(dot[3] > 0.0, "แมลงชนิด {kind} ไม่มีขนาด");
    }
    assert!(bug_model(6, 0.0, 0.0, false).is_empty());
}
