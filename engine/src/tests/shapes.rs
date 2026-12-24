//! ข้อตรวจประจำไฟล์ของส่วนที่ปั้นทรงต้นไม้

use super::{FLOOR_ENDS, TREE_ENDS, check_mesh};
use crate::atlas::Cell;
use crate::cards::Card;
use crate::field::Field;
use crate::leaves::{canopy, hides_trunk};
use crate::math::{Rng, UP, V3, smoothstep, tile_cells, v3};
use crate::mesh::{Mesh, Turned};
use crate::nets::Region;
use crate::skeleton::{Knot, Limb, Shot, limbs, smooth};
use crate::traced::Kind;
use crate::twigs::{Anchor, grow};
use crate::wood::{self, Crowd, tint};
use crate::{FloorParams, Studio, TreeParams, leaf_sheet_width, paint_bark, photo_camera};

fn at(list: &[f32], i: u32) -> V3 {
    let i = i as usize * 3;
    v3(list[i], list[i + 1], list[i + 2])
}

/// ปริมาตรข้างใน ค่าบวกคือผิวหันออก
fn volume(m: &Mesh) -> f32 {
    m.indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| at(&m.positions, i));
            a.dot(b.cross(c)) / 6.0
        })
        .sum()
}

fn straight(from: V3, to: V3, r: f32) -> Limb {
    let path = (0..=40)
        .map(|i| Knot {
            p: from.lerp(to, i as f32 / 40.0),
            r,
        })
        .collect();
    Limb {
        kind: Kind::Limb,
        path,
    }
}

fn close(a: f32, b: f32, most: f32) -> bool {
    (a - b).abs() < most
}

// ตรวจไฟล์: math.rs
#[test]
fn vectors_and_dice_are_right() {
    let (x, y) = (v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0));
    assert_eq!(x.cross(y), v3(0.0, 0.0, 1.0));
    assert_eq!(v3(0.0, 0.0, 0.0).norm(), UP);
    assert_eq!(x.lerp(y, 0.5), v3(0.5, 0.5, 0.0));
    assert_eq!(
        [smoothstep(0.0, 2.0, -1.0), smoothstep(0.0, 2.0, 1.0)],
        [0.0, 0.5]
    );
    let mut rng = Rng::new(3);
    let (mut sum, mut drift) = (0.0, V3::default());
    for _ in 0..4000 {
        let u = rng.unit();
        assert!((0.0..1.0).contains(&u));
        sum += u;
        let d = rng.dir();
        drift += d;
        assert!(close(d.len(), 1.0, 1e-4));
        let side = d.any_side();
        assert!(close(side.len(), 1.0, 1e-4) && side.dot(d).abs() < 1e-4);
    }
    assert!(close(sum / 4000.0, 0.5, 0.03), "ตัวสุ่มเอียง {}", sum / 4000.0);
    assert!(drift.len() / 4000.0 < 0.05, "ทิศสุ่มเอียงไปทาง {drift:?}");
    let (a, b) = (tile_cells(0.3, 1.7, 5, 4, 9), tile_cells(5.3, 5.7, 5, 4, 9));
    assert!(a.id == b.id && close(a.edge, b.edge, 1e-3) && a.edge >= 0.0);
}

// ตรวจไฟล์: mesh.rs
#[test]
fn tubes_logs_and_eggs_are_solid() {
    let path = straight(V3::default(), UP * 2.0, 0.2).path;
    let mut tube = Mesh::default();
    tube.tube(&path, 32, 1.0, [1.0; 3]);
    check_mesh(&tube);
    let v = volume(&tube);
    assert!((0.24..0.27).contains(&v), "ท่อปริมาตร {v}");
    let mut log = Mesh::default();
    log.log(&path, 32, 1.0, [1.0; 3]);
    check_mesh(&log);
    let ends = log.normals.as_chunks::<3>().0.iter();
    assert!(ends.filter(|n| n[1] < -0.99).count() > 32, "ขอนไม้ไม่ปิดโคน");
    let mut ball = Mesh::default();
    let profile: Vec<[f32; 2]> = (0..=16)
        .map(|i| (i as f32 / 16.0 * std::f32::consts::PI).sin_cos())
        .map(|(s, c)| [s, -c])
        .collect();
    ball.turned(
        &Turned {
            base: V3::default(),
            axis: UP,
            profile: &profile,
            sides: 32,
        },
        |_, _| [1.0; 3],
    );
    assert!(close(volume(&ball), 4.19, 0.12), "ลูกกลม {}", volume(&ball));
    let (n, k) = (tube.vertex_count(), tube.indices.len());
    tube.absorb(ball);
    check_mesh(&tube);
    assert!(
        tube.indices[k..].iter().all(|&i| i >= n),
        "รวมก้อนแล้วชี้จุดผิดก้อน"
    );
}

// ตรวจไฟล์: cards.rs
#[test]
fn a_leaf_card_has_its_size_and_picture() {
    let mut m = Mesh::default();
    let card = Card {
        side: Some(v3(1.0, 0.0, 0.0)),
        droop: 0.3,
        ..Card::new(V3::default(), v3(0.0, 0.0, 1.0), 2.0, Cell::Moss, [0.5; 3])
    };
    card.put(&mut m, &mut Rng::new(1));
    check_mesh(&m);
    assert_eq!((m.vertex_count(), m.indices.len()), (6, 12));
    assert!(close(
        (at(&m.positions, 1) - at(&m.positions, 0)).len(),
        2.0,
        1e-4
    ));
    let tip = at(&m.positions, 4).lerp(at(&m.positions, 5), 0.5);
    assert!((tip - v3(0.0, -0.3, 2.0)).len() < 1e-4, "ปลายใบอยู่ {tip:?}");
    let [u0, v0, u1, v1] = Cell::Moss.rect();
    for uv in m.uvs.as_chunks::<2>().0 {
        assert!((u0..=u1).contains(&uv[0]) && (v0..=v1).contains(&uv[1]));
    }
}

// ตรวจไฟล์: field.rs
#[test]
fn distance_to_a_limb_is_true() {
    let two = [
        straight(V3::default(), UP * 4.0, 0.3),
        straight(v3(1.0, 0.0, 0.0), v3(1.0, 4.0, 0.0), 0.2),
    ];
    let f = Field::new(&two[..1], 0.0, 1);
    assert!(close(f.union(v3(0.5, 2.0, 0.0)), 0.2, 1e-3));
    assert!(close(f.union(v3(0.0, 2.0, 0.0)), -0.3, 1e-3));
    assert!(f.slope(v3(0.0, 2.0, 0.3), 0.02).dot(v3(0.0, 0.0, 1.0)) > 0.999);
    assert!(f.openness(v3(0.3, 2.0, 0.0), v3(1.0, 0.0, 0.0)) > 0.95);
    assert!(f.others(UP * 2.0, 0).0 > 5.0, "กิ่งเดียวไม่ควรเห็นกิ่งอื่น");
    let f = Field::new(&two, 0.0, 1);
    let (gap, r) = f.others(v3(0.5, 2.0, 0.0), 0);
    assert!(close(gap, 0.3, 1e-3) && close(r, 0.2, 1e-3));
    let nook = f.openness(v3(0.3, 2.0, 0.0), v3(1.0, 0.0, 0.0));
    assert!(nook < 0.85, "ซอกระหว่างกิ่งต้องมืดกว่าที่โล่ง {nook}");
    let owner = f.owner(v3(0.9, 2.0, 0.0), |_| 0.0).map(|(n, _)| n.limb);
    assert_eq!(owner, Some(1));
}

// ตรวจไฟล์: nets.rs
#[test]
fn forks_become_one_skin() {
    let fork = [
        straight(V3::default(), UP * 5.0, 0.3),
        straight(UP * 2.5, v3(3.0, 4.5, 0.0), 0.25),
    ];
    let p = TreeParams {
        lumps: 0.0,
        ..TreeParams::default()
    };
    let (m, field) = wood::build(&fork, &p, true);
    check_mesh(&m);
    let region = Region::find(&field, &fork, p.detail, true);
    assert!(region.holds(v3(0.3, 2.9, 0.0)), "ง่ามไม่อยู่ในบริเวณที่ปั้น");
    assert!(!region.holds(v3(0.0, 0.3, 0.0)), "โคนกิ่งไม่ใช่ง่าม");
    let mut near = 0;
    for i in 0..m.vertex_count() {
        let q = at(&m.positions, i);
        if (q - v3(0.2, 2.8, 0.0)).len() < 0.5 {
            near += 1;
            assert!(field.union(q).abs() < 0.03, "จุดหลุดจากผิว {q:?}");
        }
    }
    assert!(near > 60, "ผิวตรงง่ามบางไป {near} จุด");
}

// ตรวจไฟล์: wood.rs
#[test]
fn a_lone_limb_is_a_closed_pipe() {
    let one = [straight(V3::default(), UP * 3.0, 0.3)];
    let p = TreeParams {
        lumps: 0.0,
        ..TreeParams::default()
    };
    let (m, field) = wood::build(&one, &p, false);
    check_mesh(&m);
    let v = volume(&m);
    assert!((0.82..0.95).contains(&v), "ปริมาตรกิ่ง {v}");
    let (crowd, _) = Crowd::around(&field, &one[0].path[20], 0);
    assert!(matches!(crowd, Crowd::Alone));
    let side = v3(1.0, 0.0, 0.0);
    let shade = |open: f32| tint(UP, side, open, Kind::Limb, &p).iter().sum::<f32>();
    assert!(shade(0.0) < shade(1.0) * 0.9, "ซอกไม่เข้มกว่าที่โล่ง");
}

// ตรวจไฟล์: skeleton.rs
#[test]
fn curves_pass_through_their_knots() {
    let knots = [(0.0, 0.0, 0.3), (1.0, 2.0, 0.2), (0.5, 4.0, 0.1)].map(|(x, y, r)| Knot {
        p: v3(x, y, 0.0),
        r,
    });
    let path = smooth(&knots, 0.5, 0.05, 0.15);
    for k in &knots {
        assert!(
            path.iter()
                .any(|q| (q.p - k.p).len() < 1e-3 && close(q.r, k.r, 1e-3))
        );
    }
    assert!(path.windows(2).all(|w| (w[1].p - w[0].p).len() < 0.3));
    let [_, height, z, _, fov] = photo_camera()[..] else {
        panic!("กล้องต้องมีห้าค่า");
    };
    assert!(height > 1.0 && z > 15.0 && (30.0..60.0).contains(&fov));
}

fn anchors(p: &TreeParams) -> (Mesh, Vec<Anchor>) {
    let shot = Shot::new();
    let mut m = Mesh::default();
    let list = grow(&mut m, &limbs(&shot, p), &shot, p);
    (m, list)
}

// ตรวจไฟล์: twigs.rs
#[test]
fn more_twigs_give_more_leaf_spots() {
    let with = |twigs: f32| {
        anchors(&TreeParams {
            twigs,
            ..TreeParams::default()
        })
    };
    let ((_, few), (m, many)) = (with(0.3), with(2.0));
    check_mesh(&m);
    assert!(
        many.len() > few.len() * 2,
        "{} กับ {}",
        few.len(),
        many.len()
    );
    for a in &many {
        assert!(close(a.dir.len(), 1.0, 1e-3) && a.p.y > 2.0 && a.p.len() < 34.0);
    }
}

// ตรวจไฟล์: leaves.rs
#[test]
fn leaves_grow_but_never_hide_the_trunk() {
    let shot = Shot::new();
    let with = |leaves: f32, vines: f32| {
        let p = TreeParams {
            leaves,
            vines,
            ..TreeParams::default()
        };
        canopy(&anchors(&p).1, &shot, &p)
    };
    assert_eq!(with(0.0, 0.0).vertex_count(), 0);
    let (thin, full) = (with(0.5, 0.0), with(2.0, 0.0));
    check_mesh(&full);
    assert!(full.vertex_count() > thin.vertex_count() * 2);
    assert!(with(0.0, 1.0).vertex_count() > 1000, "ไม่มีเถาห้อย");
    // แผ่นใบละหกจุด โคนใบอยู่กลางสองจุดแรก
    for i in (0..full.vertex_count()).step_by(6) {
        let base = at(&full.positions, i).lerp(at(&full.positions, i + 1), 0.5);
        assert!(
            !hides_trunk(&shot, base + v3(0.0, 0.0, -1e-3)),
            "ใบบังลำต้นที่ {base:?}"
        );
    }
    assert!(hides_trunk(&shot, v3(0.0, 3.0, 2.0)) && !hides_trunk(&shot, v3(0.0, 3.0, -2.0)));
}

// ตรวจไฟล์: params.rs
#[test]
fn wild_values_are_brought_back() {
    let text = |p: TreeParams| format!("{p:?}");
    let floor = |p: FloorParams| format!("{p:?}");
    let all = |v: Option<f32>, high: bool| {
        let (mut t, mut f) = (TreeParams::default(), FloorParams::default());
        for &(_, set, lo, hi) in TREE_ENDS {
            set(&mut t, v.unwrap_or(if high { hi } else { lo }));
        }
        for &(_, set, lo, hi) in FLOOR_ENDS {
            set(&mut f, v.unwrap_or(if high { hi } else { lo }));
        }
        t.bark_depth = v.unwrap_or(if high { 3.0 } else { 0.0 });
        t.lichen = v.unwrap_or(if high { 1.0 } else { 0.0 });
        (t, f)
    };
    let (t, f) = all(Some(f32::NAN), false);
    assert_eq!(text(t.safe()), text(TreeParams::new()));
    assert_eq!(floor(f.safe()), floor(FloorParams::new()));
    for (wild, high) in [(1e9, true), (-1e9, false)] {
        let ((t, f), (t2, f2)) = (all(Some(wild), high), all(None, high));
        assert_eq!(text(t.safe()), text(t2));
        assert_eq!(floor(f.safe()), floor(f2));
    }
}

// ตรวจไฟล์: lib.rs
#[test]
fn the_studio_remembers_its_wood() {
    let p = TreeParams::default();
    let mut s = Studio::new();
    assert!(s.nest().is_empty());
    let mut fine = s.build(&p, false);
    assert_eq!(s.nest().len(), 3);
    // มีตัวละเอียดอยู่แล้ว ขอตัวหยาบต้องได้ตัวเดิม และปรับแค่ใบต้องไม่ปั้นไม้ใหม่
    let bare = TreeParams { leaves: 0.0, ..p };
    let again = s.build(&bare, true);
    assert_eq!(again.wood.positions, fine.wood.positions);
    assert!(again.leaves.vertex_count() < fine.leaves.vertex_count());
    let mut out = fine.wood();
    let n = out.positions().len();
    assert!(n > 0 && out.positions().is_empty(), "อ่านครั้งที่สองต้องว่าง");
    assert_eq!([out.normals().len(), out.colors().len()], [n, n]);
    assert!(out.uvs().len() * 3 == n * 2 && !out.indices().is_empty());
    let mut bark = paint_bark(1, 0, 9999, &p);
    assert_eq!(bark.color().len(), 64 * 64 * 4);
    assert_eq!((bark.normal().len(), bark.color().len()), (64 * 64 * 4, 0));
    assert_eq!(leaf_sheet_width(), 2048);
}
