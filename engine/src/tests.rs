//! ข้อตรวจถาวรของเครื่องปั้นต้นไม้

use crate::math::{noise3, tile_noise, v3};
use crate::skeleton::{PHOTO_W, Shot, limbs};
use crate::{
    FloorParams, Life, Mood, Parts, TreeParams, atlas, bark, build_floor, build_tree, build_woods,
    mesh::Mesh,
};

mod greenery;
mod items;
mod shapes;

fn check_mesh(m: &Mesh) {
    let n = m.positions.len() / 3;
    assert!(n > 0, "ตาข่ายว่าง");
    assert_eq!(m.normals.len(), n * 3);
    assert_eq!(m.uvs.len(), n * 2);
    assert_eq!(m.colors.len(), n * 3);
    assert_eq!(m.indices.len() % 3, 0);
    assert!(m.indices.iter().all(|&i| (i as usize) < n), "ชี้จุดที่ไม่มีอยู่");
    for list in [&m.positions, &m.normals, &m.uvs, &m.colors] {
        assert!(list.iter().all(|v| v.is_finite()), "มีค่าที่คำนวณไม่ได้");
    }
}

#[test]
fn photo_point_goes_out_and_back() {
    let shot = Shot::new();
    for (x, y, z) in [
        (1031.0, 1062.0, 0.0),
        (110.0, 55.0, 2.8),
        (1310.0, 470.0, -5.1),
    ] {
        let (p, _) = shot.place(x, y, z);
        let (bx, by) = shot.project(p);
        assert!(
            (bx - x).abs() < 0.1 && (by - y).abs() < 0.1,
            "{x},{y} กลับมาเป็น {bx},{by}"
        );
    }
}

#[test]
fn trunk_stands_on_the_ground() {
    let (p, _) = Shot::new().place(1031.0, 1062.0, 0.0);
    assert!(p.y.abs() < 0.05, "โคนต้นสูงจากพื้น {}", p.y);
    assert!(p.x.abs() < 0.1, "โคนต้นเยื้อง {}", p.x);
}

type Set<P> = (&'static str, fn(&mut P, f32), f32, f32);

const TREE_ENDS: &[Set<TreeParams>] = &[
    ("thickness", |p, v| p.thickness = v, 0.4, 2.0),
    ("crook", |p, v| p.crook = v, 0.0, 3.0),
    ("lumps", |p, v| p.lumps = v, 0.0, 3.0),
    ("twigs", |p, v| p.twigs = v, 0.0, 2.5),
    ("detail", |p, v| p.detail = v, 0.5, 2.2),
    ("bark_scale", |p, v| p.bark_scale = v, 0.3, 3.0),
    ("moss", |p, v| p.moss = v, 0.0, 1.0),
    ("warmth", |p, v| p.warmth = v, 0.0, 1.0),
    ("leaves", |p, v| p.leaves = v, 0.0, 3.0),
    ("vines", |p, v| p.vines = v, 0.0, 3.0),
    ("leaf_size", |p, v| p.leaf_size = v, 0.4, 2.0),
    ("leaf_tone", |p, v| p.leaf_tone = v, 0.0, 1.0),
    ("tufts", |p, v| p.tufts = v, 0.0, 3.0),
    ("ferns", |p, v| p.ferns = v, 0.0, 3.0),
    ("epiphytes", |p, v| p.epiphytes = v, 0.0, 3.0),
    ("orchids", |p, v| p.orchids = v, 0.0, 3.0),
    ("beard", |p, v| p.beard = v, 0.0, 3.0),
    ("brackets", |p, v| p.brackets = v, 0.0, 3.0),
    ("eggs", |p, v| p.eggs = v, -1.0, 6.0),
];

const FLOOR_ENDS: &[Set<FloorParams>] = &[
    ("relief", |p, v| p.relief = v, 0.0, 2.5),
    ("cover", |p, v| p.cover = v, 0.0, 2.5),
    ("grass", |p, v| p.grass = v, 0.0, 2.5),
    ("weeds", |p, v| p.weeds = v, 0.0, 2.5),
    ("flowers", |p, v| p.flowers = v, 0.0, 2.5),
    ("ferns", |p, v| p.ferns = v, 0.0, 2.5),
    ("saplings", |p, v| p.saplings = v, 0.0, 2.5),
    ("litter", |p, v| p.litter = v, 0.0, 2.5),
    ("stones", |p, v| p.stones = v, 0.0, 2.5),
    ("mushrooms", |p, v| p.mushrooms = v, 0.0, 2.5),
    ("logs", |p, v| p.logs = v, 0.0, 2.5),
    ("forest", |p, v| p.forest = v, 0.0, 2.5),
    ("variety", |p, v| p.variety = v, 0.0, 1.0),
];

/// ก้อนที่ปรับเหลือศูนย์ว่างได้ แต่ถ้ามีต้องไม่เพี้ยน และไม่มีชิ้นไหนกระเด็นออกนอกฉาก
fn check_parts(name: &str, parts: &Parts, reach: f32) {
    for (part, m) in [
        ("ไม้", &parts.wood),
        ("ใบ", &parts.leaves),
        ("ของแข็ง", &parts.solid),
        ("ดิน", &parts.soil),
    ] {
        if m.positions.is_empty() {
            continue;
        }
        check_mesh(m);
        let far = m.positions.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!(far < reach, "{name} ก้อน{part} มีจุดไกลถึง {far} เมตร");
        // ชิ้นที่ยืดผิดปกติคือสามเหลี่ยมที่มีด้านยาวเกินของจริงชิ้นใหญ่ที่สุด
        let at = |i: u32| {
            let i = i as usize * 3;
            v3(m.positions[i], m.positions[i + 1], m.positions[i + 2])
        };
        let long = m
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .fold(0.0f32, |a, t| a.max((at(t[0]) - at(t[1])).len()));
        assert!(long < 4.5, "{name} ก้อน{part} มีแผ่นยืดยาว {long} เมตร");
    }
}

#[test]
fn every_tree_slider_survives_both_ends() {
    std::thread::scope(|s| {
        for &(name, set, lo, hi) in TREE_ENDS {
            s.spawn(move || {
                for v in [lo, hi, f32::NAN, f32::INFINITY] {
                    let mut p = TreeParams {
                        detail: 0.6,
                        ..TreeParams::default()
                    };
                    set(&mut p, v);
                    let t = build_tree(&p);
                    check_parts(&format!("{name}={v}"), &t, 34.0);
                    assert!(!t.wood.positions.is_empty(), "{name}={v} ไม่มีเนื้อไม้");
                }
            });
        }
    });
}

#[test]
fn every_floor_slider_survives_both_ends() {
    for &(name, set, lo, hi) in FLOOR_ENDS {
        for v in [lo, hi, f32::NAN] {
            let mut p = FloorParams::default();
            set(&mut p, v);
            check_parts(&format!("{name}={v}"), &build_floor(&p), 75.0);
            check_parts(&format!("ป่า {name}={v}"), &build_woods(&p), 75.0);
        }
    }
}

/// ปรับทุกแถบสุดพร้อมกัน ทั้งสองข้าง
#[test]
fn all_sliders_at_once() {
    for high in [false, true] {
        let mut t = TreeParams::default();
        for &(_, set, lo, hi) in TREE_ENDS {
            set(&mut t, if high { hi } else { lo });
        }
        check_parts("ต้นไม้ทุกแถบ", &build_tree(&t), 36.0);
        let mut f = FloorParams::default();
        for &(_, set, lo, hi) in FLOOR_ENDS {
            set(&mut f, if high { hi } else { lo });
        }
        check_parts("พื้นทุกแถบ", &build_floor(&f), 75.0);
        check_parts("ป่าทุกแถบ", &build_woods(&f), 75.0);
    }
}

/// รังต้องมีไม้รองข้างใต้ และผิวกิ่งต้องไม่ทะลุขึ้นมาในอ่างรังทับไข่ แม้กิ่งหนาหรือบางสุด
#[test]
fn nest_rests_on_the_branch() {
    for (thickness, crook) in [(0.4, 1.0), (1.0, 1.0), (1.0, 3.0), (1.0, 0.0), (2.0, 1.0)] {
        let p = TreeParams {
            thickness,
            crook,
            detail: 0.6,
            ..TreeParams::default()
        };
        let mut studio = crate::Studio::new();
        studio.build(&p, true);
        let kept = studio.kept.as_ref().expect("ปั้นแล้วต้องมีเนื้อไม้");
        let gap = |x: f32, y: f32, z: f32| kept.field.union(kept.nest + crate::math::v3(x, y, z));
        let floor = gap(0.0, -0.075, 0.0);
        assert!(floor < 0.09, "หนา {thickness} คด {crook} รังลอย {floor}");
        for k in 0..12 {
            let a = k as f32 / 12.0 * std::f32::consts::TAU;
            for (r, y) in [(0.0, -0.04), (0.06, -0.035), (0.1, 0.0), (0.12, 0.06)] {
                let room = gap(a.cos() * r, y, a.sin() * r);
                assert!(room > 0.0, "หนา {thickness} คด {crook} กิ่งทะลุอ่างรัง {room}");
            }
        }
    }
}

#[test]
fn eggs_match_the_count() {
    let count = |eggs: f32| {
        build_tree(&TreeParams {
            eggs,
            brackets: 0.0,
            detail: 0.6,
            ..TreeParams::default()
        })
        .solid
        .indices
        .len()
    };
    let one = count(1.0);
    assert!(one > 0);
    assert_eq!(count(4.0), one * 4);
    assert_eq!(count(0.0), 0);
}

/// ปล่อยแมลงบินห้านาที ทุกตัวต้องยังอยู่ในป่า ไม่มุดดิน ไม่หายไปไกล
#[test]
fn critters_stay_in_the_woods() {
    let f = FloorParams {
        relief: 2.5,
        ..FloorParams::default()
    };
    for (night, rain) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)] {
        let mut life = Life::new(&f, &TreeParams::default(), &[]);
        let mood = Mood {
            night,
            rain,
            gust: 3.0,
            relief: 2.5,
            butterflies: 2.0,
            bees: 2.0,
            dragonflies: 2.0,
            fireflies: 2.0,
            birds: 2.0,
            ..Mood::default()
        };
        for _ in 0..6000 {
            life.step(0.05, &mood);
        }
        for w in life.winged().as_chunks::<10>().0 {
            assert!(w.iter().all(|v| v.is_finite()));
            assert!(
                w[0].hypot(w[2]) < 62.0 && w[1] > -3.0 && w[1] < 45.0,
                "{w:?}"
            );
        }
        for d in life.dots().as_chunks::<6>().0 {
            assert!(
                d.iter().all(|v| v.is_finite()) && d[0].hypot(d[2]) < 40.0,
                "{d:?}"
            );
        }
        let shown = |kind: f32| {
            life.dots()
                .as_chunks::<6>()
                .0
                .iter()
                .filter(|d| d[5] == kind && d[3] > 0.005)
                .count()
        };
        // หิ่งห้อยออกเฉพาะกลางคืนที่ฝนไม่ตก ผึ้งออกเฉพาะกลางวันที่ฝนไม่ตก
        assert_eq!(shown(2.0) > 0, night > 0.5 && rain < 0.5);
        assert_eq!(shown(0.0) > 0, night < 0.5 && rain < 0.5);
    }
}

/// ดินราบที่จุดยืนของกล้องแรก และผิวดินหันหน้าขึ้นฟ้า
#[test]
fn soil_faces_the_sky() {
    let m = build_floor(&FloorParams {
        relief: 2.5,
        ..FloorParams::default()
    })
    .soil;
    assert!(m.normals.as_chunks::<3>().0.iter().all(|n| n[1] > 0.3));
    let at = |i: u32| {
        v3(
            m.positions[i as usize * 3],
            m.positions[i as usize * 3 + 1],
            m.positions[i as usize * 3 + 2],
        )
    };
    let up = m
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).y >= 0.0)
        .count();
    assert!(
        up * 100 > m.indices.len() / 3 * 99,
        "หันขึ้น {up} จาก {}",
        m.indices.len() / 3
    );
    assert!(crate::ground_height(-0.4, 21.0, 2.5).abs() < 0.12);
}

/// ตัวหยาบต้องได้ทรงเดียวกับตัวละเอียด ไม่ใช่ต้นคนละต้น
#[test]
fn rough_build_keeps_the_shape() {
    let p = TreeParams {
        twigs: 0.0,
        ..TreeParams::default()
    };
    let reach = |rough: bool| {
        let m = crate::Studio::new().build(&p, rough).wood;
        check_mesh(&m);
        m.positions
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)))
    };
    let (a, b) = (reach(true), reach(false));
    assert!(
        (a.0 - b.0).abs() < 0.1 && (a.1 - b.1).abs() < 0.1,
        "{a:?} กับ {b:?}"
    );
}

#[test]
fn same_seed_same_tree() {
    let p = TreeParams::default();
    assert_eq!(build_tree(&p).wood.positions, build_tree(&p).wood.positions);
}

#[test]
fn limbs_follow_the_photo() {
    let p = TreeParams {
        crook: 0.0,
        ..TreeParams::default()
    };
    let shot = Shot::new();
    let all = limbs(&shot, &p);
    // ปลายกิ่งขวาล่างต้องพาดผ่านขอบขวาของแนวที่เห็นในภาพ
    let hit = all.iter().flat_map(|l| &l.path).any(|k| {
        let (x, y) = shot.project(k.p);
        (x - 1400.0).abs() < 12.0 && (y - 709.0).abs() < 12.0
    });
    assert!(hit, "ไม่มีกิ่งที่ตำแหน่งกิ่งขวาล่างในภาพ (กว้าง {PHOTO_W})");
}

#[test]
fn bark_tiles_without_a_seam() {
    let size = 128;
    let maps = bark::paint(size, 0, size, &TreeParams::default());
    assert_eq!(maps.color.len(), size * size * 4);
    let luma = |x: usize, y: usize| {
        let i = (y * size + x) * 4;
        maps.color[i..i + 3]
            .iter()
            .map(|&c| i32::from(c))
            .sum::<i32>()
    };
    let step = |a: usize, b: usize| {
        (0..size)
            .map(|y| (luma(a, y) - luma(b, y)).abs())
            .sum::<i32>()
    };
    let seam = step(size - 1, 0);
    let inside = (1..size).map(|x| step(x - 1, x)).max().unwrap();
    assert!(seam <= inside, "รอยต่อ {seam} แรงกว่ากลางลาย {inside}");
}

/// หลายเธรดแบ่งกันวาด ต่อแล้วต้องได้ภาพเดียวกับวาดรวดเดียว
#[test]
fn bark_in_slices_matches_the_whole() {
    let p = TreeParams::default();
    let whole = bark::paint(96, 0, 96, &p);
    let (top, rest) = (bark::paint(96, 0, 37, &p), bark::paint(96, 37, 96, &p));
    assert_eq!(whole.color, [top.color, rest.color].concat());
    assert_eq!(whole.normal, [top.normal, rest.normal].concat());
}

#[test]
fn noise_repeats_at_its_period() {
    for i in 0..40 {
        let (x, y) = (i as f32 * 0.31, i as f32 * 0.17);
        assert!((tile_noise(x, y, 5, 4, 9) - tile_noise(x + 5.0, y + 4.0, 5, 4, 9)).abs() < 1e-3);
        assert!(noise3(v3(x, y, 0.4), 3).abs() <= 1.3);
    }
}

#[test]
fn leaf_sheet_has_both_leaf_and_gap() {
    let px = atlas::paint(7);
    let solid = px.as_chunks::<4>().0.iter().filter(|p| p[3] > 128).count();
    let share = solid as f32 / (atlas::WIDE * atlas::TALL) as f32;
    assert!((0.2..0.8).contains(&share), "ใบเต็มแผ่น {share}");
}

/// ผิวไม้ต้องหันหน้าออก กลับด้านแล้วจะเห็นผนังด้านในของฝั่งตรงข้ามแทน
#[test]
fn wood_faces_point_outward() {
    let m = build_tree(&TreeParams {
        twigs: 0.0,
        ..TreeParams::default()
    })
    .wood;
    let at = |list: &[f32], i: u32| {
        let i = i as usize * 3;
        v3(list[i], list[i + 1], list[i + 2])
    };
    let (mut good, mut bad) = (0, 0);
    for t in m.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| at(&m.positions, i));
        let face = (b - a).cross(c - a);
        let lit = t.map(|i| at(&m.normals, i));
        if face.dot(lit[0] + lit[1] + lit[2]) >= 0.0 {
            good += 1
        } else {
            bad += 1
        }
    }
    assert!(good > bad * 30, "หันออก {good} หันเข้า {bad}");
}

/// เปลือกไม้ต้องด้านทุกจุด ไม่ว่าจะปรับไลเคน มอส หรือร่องลึกแค่ไหน
#[test]
fn bark_is_matte() {
    for (depth, lichen) in [(0.0, 0.0), (1.0, 0.4), (3.0, 1.0)] {
        let p = TreeParams {
            bark_depth: depth,
            lichen,
            ..TreeParams::default()
        };
        let mut maps = crate::paint_bark(128, 0, 128, &p);
        for px in maps.surface().as_chunks::<4>().0 {
            assert!(px[1] >= 240, "ผิวเงาเกินไป ความด้าน {} จาก 255", px[1]);
            assert_eq!(px[2], 0, "เปลือกไม้ไม่ใช่โลหะ");
        }
    }
}

/// ตั้งแถบเป็นศูนย์ต้องไม่เหลือสักตัว ทั้งกลางวันและกลางคืน
#[test]
fn zero_means_none() {
    let f = FloorParams::default();
    for night in [0.0, 1.0] {
        let mut life = Life::new(&f, &TreeParams::default(), &[]);
        let mood = Mood {
            night,
            relief: 1.0,
            ..Mood::default()
        };
        for _ in 0..400 {
            life.step(0.05, &mood);
        }
        assert!(
            life.winged()
                .as_chunks::<10>()
                .0
                .iter()
                .all(|w| w[6] == 0.0)
        );
        assert!(life.dots().as_chunks::<6>().0.iter().all(|d| d[3] == 0.0));
        assert!(life.shades().as_chunks::<4>().0.iter().all(|q| q[3] == 0.0));
        for kind in 0..5 {
            let big = life
                .animals(kind)
                .as_chunks::<16>()
                .0
                .iter()
                .map(|m| m[8].hypot(m[9]).hypot(m[10]))
                .fold(0.0, f32::max);
            assert!(big < 0.01, "ชนิด {kind} ยังเหลือตัวขนาด {big}");
        }
    }
}
