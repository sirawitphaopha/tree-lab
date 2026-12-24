//! ข้อตรวจประจำไฟล์ของไม้แต่ละชนิดในป่ารอบลาน

use super::evergreen::{bamboo, fir, palm};
use super::kinds::{ALL, Plot};
use crate::math::{Rng, V3, v3};
use crate::mesh::Mesh;

fn plant(kind: fn(&mut Plot) -> f32, seed: u32) -> (Mesh, Mesh, f32) {
    let (mut leaves, mut trunks) = (Mesh::default(), Mesh::default());
    let wide = kind(&mut Plot {
        leaves: &mut leaves,
        trunks: &mut trunks,
        rng: Rng::new(seed),
        at: V3::default(),
        seed,
    });
    (leaves, trunks, wide)
}

fn top(m: &Mesh) -> f32 {
    m.positions
        .iter()
        .skip(1)
        .step_by(3)
        .fold(0.0, |a, &y| a.max(y))
}

// ตรวจไฟล์: woods/kinds.rs
#[test]
fn nine_kinds_grow_whole_and_differ() {
    let mut shapes = Vec::new();
    for (i, kind) in ALL.into_iter().enumerate() {
        for seed in 1..6 {
            let (leaves, trunks, wide) = plant(kind, seed);
            let tall = top(&trunks).max(top(&leaves));
            assert!((4.0..30.0).contains(&tall), "ชนิด {i} สูง {tall}");
            assert!((0.3..9.0).contains(&wide), "ชนิด {i} กว้าง {wide}");
            for m in [&leaves, &trunks] {
                assert!(m.positions.iter().all(|v| v.is_finite()));
                assert!(m.indices.iter().all(|&k| k < m.vertex_count()));
            }
            let mut feet = trunks.positions.as_chunks::<3>().0.iter();
            assert!(
                feet.any(|p| v3(p[0], p[1], p[2]).len() < 1.8),
                "ชนิด {i} ไม่มีโคน"
            );
        }
        let (leaves, trunks, _) = plant(kind, 1);
        shapes.push((leaves.vertex_count(), trunks.vertex_count()));
    }
    let mut unique = shapes.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 9, "มีสองชนิดที่ทรงเหมือนกัน {shapes:?}");
}

// ตรวจไฟล์: woods/evergreen.rs
#[test]
fn evergreens_never_turn() {
    for (i, kind) in [fir, palm, bamboo].into_iter().enumerate() {
        let (leaves, trunks, _) = plant(kind, 3);
        assert!(leaves.vertex_count() > 100 && trunks.vertex_count() > 0);
        assert!(
            leaves
                .uvs
                .iter()
                .step_by(2)
                .all(|&u| (2.0..=3.0).contains(&u)),
            "ไม้เขียวทั้งปีชนิด {i} มีใบที่จะเปลี่ยนสี"
        );
    }
    let (leaves, _, _) = plant(ALL[0], 3);
    assert!(
        leaves.uvs.iter().step_by(2).all(|&u| u <= 1.0),
        "ไม้ใบกว้างต้องเปลี่ยนสีได้"
    );
}
