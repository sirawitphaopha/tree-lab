use super::*;
use crate::Studio;

mod parts;

const SECONDS: usize = 240;

fn mood(over: impl Fn(&mut Mood)) -> Mood {
    let mut m = Mood {
        gust: 1.0,
        relief: 1.0,
        birds: 2.0,
        rabbits: 2.0,
        hedgehogs: 2.0,
        deer: 2.0,
        squirrels: 2.0,
        ..Mood::default()
    };
    over(&mut m);
    m
}

fn nest_of(t: &TreeParams) -> Option<V3> {
    let mut s = Studio::new();
    s.build(t, true);
    match s.nest()[..] {
        [x, y, z] => Some(v3(x, y, z)),
        _ => None,
    }
}

/// ผิวผืนเดียวครบทั้งตัว หันออก และทุกจุดผูกกับข้อที่มีจริง
#[test]
fn bodies_are_whole() {
    for kind in ALL {
        let (bones, hide) = build(kind);
        assert_eq!(bones.len(), build_count(kind));
        assert!(
            bones
                .iter()
                .enumerate()
                .all(|(i, b)| b.parent.is_none_or(|p| p < i))
        );
        let m = hide::sew(&bones, hide);
        assert!(
            m.positions
                .iter()
                .chain(&m.normals)
                .chain(&m.uvs)
                .all(|v| v.is_finite())
        );
        let n = m.vertex_count();
        assert!(m.indices.iter().all(|&k| k < n));
        assert_eq!(m.uvs.len(), n as usize * 2);
        let mut used = vec![false; bones.len()];
        for uv in m.uvs.as_chunks::<2>().0 {
            let code = uv[0] as usize;
            let (main, side) = (code % 64, code / 64);
            assert!(main < bones.len() && side < bones.len() && (0.0..=0.5).contains(&uv[1]));
            used[main] = true;
        }
        assert!(used.iter().all(|&u| u), "{kind:?} มีข้อที่ไม่มีผิว {used:?}");
        let at = |k: u32| {
            let k = k as usize * 3;
            v3(m.positions[k], m.positions[k + 1], m.positions[k + 2])
        };
        let mut inside = 0.0f64;
        for t in m.indices.as_chunks::<3>().0 {
            inside += f64::from(at(t[0]).dot(at(t[1]).cross(at(t[2]))));
        }
        assert!(inside > 0.0, "{kind:?} ผิวกลับด้าน ปริมาตร {inside}");
    }
}

/// เดินนาน ๆ แล้วไม่มีตัวไหนลอย จม ทะลุสิ่งกีดขวาง หรือออกนอกป่า
#[test]
fn beasts_keep_to_the_ground() {
    let floor = FloorParams::default();
    let mut f = Fauna::new(&floor, &TreeParams::default(), None);
    for m in [mood(|_| ()), mood(|m| m.deep = 0.9), mood(|m| m.rain = 1.0)] {
        for i in 0..SECONDS * 20 {
            f.step(0.05, i as f32 * 0.05, &m);
            if i % 10 != 0 {
                continue;
            }
            for b in &f.beasts {
                let r = b.p.x.hypot(b.p.z);
                assert!((1.6..22.0).contains(&r), "{:?} หลุดไปที่ {r}", b.kind);
                let y = crate::terrain::ground(b.p.x, b.p.z, m.relief, m.deep);
                // กวางตัวยาว ยืนคร่อมเนินได้
                let most = if b.kind == Species::Deer { 0.22 } else { 0.08 };
                assert!(
                    (b.p.y - y).abs() < most,
                    "{:?} ลอยหรือจม {}",
                    b.kind,
                    b.p.y - y
                );
            }
        }
        let walked = f.beasts.iter().filter(|b| b.p.len() > 0.0).count();
        assert_eq!(walked, 42);
    }
}

/// กระรอกต้องอยู่บนผิวไม้ตลอด และไปครบทั้งลำต้นกับกิ่ง
#[test]
fn squirrels_stay_on_bark() {
    for (thickness, crook) in [(1.0, 1.0), (0.4, 0.0), (2.0, 3.0)] {
        let tree = TreeParams {
            thickness,
            crook,
            ..TreeParams::default()
        };
        let mut f = Fauna::new(&FloorParams::default(), &tree, None);
        let m = mood(|_| ());
        let (mut high, mut low, mut far, mut worst) = (0.0f32, 99.0f32, 0.0f32, 0.0f32);
        let mut loose = 0;
        let mut all = 0;
        for i in 0..SECONDS * 20 {
            f.step(0.05, i as f32 * 0.05, &m);
            if i < 100 {
                continue;
            }
            for s in &f.squirrels {
                let gap = f.routes.field().union(s.at());
                all += 1;
                loose += usize::from(gap.abs() > 0.09);
                worst = worst.max(gap.abs());
                high = high.max(s.at().y);
                low = low.min(s.at().y);
                far = far.max(s.at().x.hypot(s.at().z));
            }
        }
        assert!(
            high > 6.0 && low < 2.5 && far > 2.5,
            "ไปไม่ทั่วต้น สูง {high} ต่ำ {low} ไกล {far}"
        );
        // ข้ามกิ่งก็ต้องวิ่งตามผิวไม้
        assert!(
            loose * 1000 < all,
            "หนา {thickness} หลุดจากผิวไม้ {loose} จาก {all} ไกลสุด {worst}"
        );
    }
}

/// นกคู่ผลัดกันกก มีช่วงที่ไข่เปิดให้เห็น กลางคืนต้องมีตัวกกตลอด
#[test]
fn parents_take_turns_on_the_nest() {
    let tree = TreeParams::default();
    let nest = nest_of(&tree).expect("ต้นตั้งต้นต้องมีรัง");
    let mut f = Fauna::new(&FloorParams::default(), &tree, Some(nest));
    let day = mood(|_| ());
    let (mut sat, mut open, mut who) = (0, 0, [false; 2]);
    for i in 0..SECONDS * 20 {
        f.step(0.05, i as f32 * 0.05, &day);
        let on: Vec<usize> = (0..2).filter(|&k| f.flock.list[k].brooding()).collect();
        assert!(on.len() < 2, "กกพร้อมกันสองตัว");
        for &k in &on {
            who[k] = true;
            assert!((f.flock.list[k].at() - nest).len() < 0.08);
        }
        if on.is_empty() {
            open += 1
        } else {
            sat += 1
        }
        for b in &f.flock.list {
            let p = b.at();
            assert!(p.len() < 26.0 && p.y > -2.0, "นกหลุดไปที่ {p:?}");
        }
    }
    assert!(who == [true; 2], "ไม่ได้ผลัดกันกก");
    assert!(sat > open && open > 200, "กก {sat} ว่าง {open}");
    let night = mood(|m| m.night = 1.0);
    for i in 0..60 * 20 {
        f.step(0.05, i as f32 * 0.05, &night);
    }
    let before = f.flock.list.iter().take(2).filter(|b| b.brooding()).count();
    for i in 0..60 * 20 {
        f.step(0.05, i as f32 * 0.05, &night);
        assert_eq!(
            f.flock.list.iter().take(2).filter(|b| b.brooding()).count(),
            before
        );
    }
}

/// ท่าของทุกชิ้นเป็นตัวเลขปกติ จำนวนตรงกับที่หน้าเว็บจองไว้
#[test]
fn poses_are_sane() {
    let mut f = Fauna::new(&FloorParams::default(), &TreeParams::default(), None);
    let m = mood(|m| m.deep = 0.5);
    for i in 0..600 {
        f.step(0.05, i as f32 * 0.05, &m);
        for (k, kind) in ALL.into_iter().enumerate() {
            let p = f.poses(k, i as f32 * 0.05);
            assert_eq!(p.len(), build_count(kind) * crew(kind) * 16);
            assert!(
                p.iter().all(|v| v.is_finite() && v.abs() < 60.0),
                "{kind:?}"
            );
        }
    }
    assert_eq!(f.shades(&m).len(), 4 * (8 + 22 + 12 + 26));
}

fn build_count(kind: Species) -> usize {
    match kind {
        Species::Deer => 13,
        Species::Rabbit => 7,
        Species::Hedgehog => 5,
        Species::Squirrel => 8,
        Species::Bird => 5,
    }
}

/// เลื่อนแถบนกเป็นศูนย์นาน ๆ แล้วเลื่อนกลับ ต้องไม่มีสองตัวนั่งซ้อนกันในรัง
#[test]
fn hiding_the_birds_keeps_one_on_the_nest() {
    let tree = TreeParams::default();
    let nest = nest_of(&tree).expect("ต้นตั้งต้นต้องมีรัง");
    let mut f = Fauna::new(&FloorParams::default(), &tree, Some(nest));
    let (shown, hidden) = (mood(|_| ()), mood(|m| m.birds = 0.0));
    for (m, seconds) in [
        (&shown, 20),
        (&hidden, 95),
        (&shown, 60),
        (&hidden, 31),
        (&shown, 90),
    ] {
        for i in 0..seconds * 20 {
            f.step(0.05, i as f32 * 0.05, m);
            let close = |b: &&flock::Bird| (b.at() - nest).len() < 0.12;
            let together = f.flock.list.iter().take(2).filter(close).count();
            assert!(together < 2, "นกคู่ซ้อนกันในรัง");
        }
    }
}
