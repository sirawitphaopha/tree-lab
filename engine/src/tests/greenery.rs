//! ข้อตรวจประจำไฟล์ของภาพใบ พืช พื้นป่า และของที่ขึ้นบนต้น

use std::sync::LazyLock;

use super::check_mesh;
use crate::atlas::{self, Cell, TALL, WIDE};
use crate::math::v3;
use crate::mesh::Mesh;
use crate::skeleton::{Shot, limbs};
use crate::{FloorParams, TreeParams, build_woods, decor, floor, props, terrain, wood, woods};

/// วิธีปลูกของหนึ่งอย่างลงตาข่าย กับวิธีเปิดแถบหนึ่งแถบ
type Grow<'a> = (&'static str, &'a dyn Fn(&mut Mesh, &TreeParams));
type Only = (&'static str, fn(&mut FloorParams));

static SHEET: LazyLock<Vec<u8>> = LazyLock::new(|| atlas::paint(7));

/// จุดภาพที่ทึบในช่องหนึ่ง สี กับตำแหน่ง 0 ถึง 1 ในช่อง
fn solid(cell: Cell) -> Vec<([f32; 3], f32, f32)> {
    let [x0, y0, x1, y1] = cell.rect();
    let px = |v: f32, n: usize| (v * n as f32).round() as usize;
    let (x0, x1, y0, y1) = (px(x0, WIDE), px(x1, WIDE), px(y0, TALL), px(y1, TALL));
    let mut out = Vec::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let p = &SHEET[(y * WIDE + x) * 4..][..4];
            if p[3] > 128 {
                out.push((
                    [p[0], p[1], p[2]].map(|c| f32::from(c) / 255.0),
                    (x - x0) as f32 / (x1 - x0) as f32,
                    (y - y0) as f32 / (y1 - y0) as f32,
                ));
            }
        }
    }
    out
}

fn has_picture(cells: &[Cell]) {
    for &c in cells {
        let share = solid(c).len() as f32 / (510.0 * 510.0);
        assert!(
            (0.03..0.97).contains(&share),
            "ช่อง {} ทึบ {share}",
            c as usize
        );
    }
}

fn many(cell: Cell, want: impl Fn([f32; 3]) -> bool) -> usize {
    solid(cell).iter().filter(|p| want(p.0)).count()
}

// ตรวจไฟล์: atlas.rs
#[test]
fn canopy_pictures_are_painted_in_their_own_cells() {
    has_picture(&[Cell::SprigA, Cell::SprigB, Cell::Strand, Cell::Ground]);
    for c in [Cell::SprigA, Cell::SprigB] {
        let green = many(c, |[r, g, b]| g > r && g > b);
        assert!(green * 2 > solid(c).len(), "ช่อใบไม่เขียว");
    }
    let (a, b) = (Cell::SprigA.rect(), Cell::SprigB.rect());
    assert!(a[2] < b[0], "ช่องภาพทับกัน");
}

// ตรวจไฟล์: atlas/undergrowth.rs
#[test]
fn undergrowth_pictures_are_painted() {
    has_picture(&[Cell::Fern, Cell::Strap, Cell::Moss, Cell::Litter]);
    let brown = many(Cell::Litter, |[r, g, b]| r > g && g > b);
    assert!(brown * 2 > solid(Cell::Litter).len(), "ใบไม้แห้งไม่น้ำตาล");
}

// ตรวจไฟล์: atlas/wildflowers.rs
#[test]
fn flower_pictures_have_their_colours() {
    has_picture(&[
        Cell::Grass,
        Cell::Weed,
        Cell::Daisy,
        Cell::Violet,
        Cell::Orchid,
        Cell::Beard,
    ]);
    assert!(
        many(Cell::Daisy, |c| c.iter().all(|&v| v > 0.7)) > 400,
        "ดอกขาวไม่ขาว"
    );
    assert!(
        many(Cell::Violet, |[r, g, b]| b > g * 1.3 && r > g) > 200,
        "ดอกม่วงไม่ม่วง"
    );
}

// ตรวจไฟล์: atlas/wings.rs
#[test]
fn wings_grow_from_the_left_edge() {
    has_picture(&[Cell::Wing, Cell::Feather]);
    for c in [Cell::Wing, Cell::Feather] {
        let left = solid(c).iter().filter(|p| p.1 < 0.12).count();
        assert!(left > 300, "โคนปีกไม่ถึงขอบซ้าย {left}");
    }
}

// ตรวจไฟล์: decor.rs
#[test]
fn growth_follows_its_sliders() {
    let p = TreeParams::default();
    let zero = TreeParams {
        ferns: 0.0,
        epiphytes: 0.0,
        orchids: 0.0,
        beard: 0.0,
        brackets: 0.0,
        tufts: 0.0,
        ..p
    };
    let all = limbs(&Shot::new(), &p);
    let (bark, field) = wood::build(&all, &p, true);
    let spots = decor::perches(&all);
    assert!(spots.len() > 100);
    let grow: [Grow; 6] = [
        ("เฟิร์น", &|m, p| decor::ferns(m, &spots, p)),
        ("พืชเล็ก", &|m, p| {
            decor::epiphytes(m, &spots, p)
        }),
        ("กล้วยไม้", &|m, p| {
            decor::orchids(m, &spots, p)
        }),
        ("ฝอยลม", &|m, p| decor::beards(m, &spots, p)),
        ("เห็ดหิ้ง", &|m, p| {
            decor::brackets(m, &field, p)
        }),
        ("มอส", &|m, p| decor::moss(m, &bark, p)),
    ];
    for (name, f) in grow {
        let (mut none, mut some) = (Mesh::default(), Mesh::default());
        f(&mut none, &zero);
        assert_eq!(none.vertex_count(), 0, "{name} ตั้งศูนย์แล้วยังมี");
        f(&mut some, &p);
        check_mesh(&some);
        // ทุกอย่างต้องเกาะต้น ไม่ลอยอยู่กลางอากาศ
        let far = some.positions.as_chunks::<3>().0.iter();
        let far = far.fold(0.0f32, |a, q| a.max(field.union(v3(q[0], q[1], q[2]))));
        assert!(
            far < 1.6 || far > 8.9 && name != "เห็ดหิ้ง",
            "{name} ลอยห่าง {far}"
        );
    }
}

const NOTHING: FloorParams = FloorParams {
    seed: 7,
    relief: 1.0,
    cover: 0.0,
    grass: 0.0,
    weeds: 0.0,
    flowers: 0.0,
    ferns: 0.0,
    saplings: 0.0,
    litter: 0.0,
    stones: 0.0,
    mushrooms: 0.0,
    logs: 0.0,
    forest: 0.0,
    variety: 1.0,
};

// ตรวจไฟล์: floor.rs
#[test]
fn each_floor_plant_has_its_own_slider() {
    let (leaves, stems) = floor::grow(&NOTHING);
    assert_eq!(leaves.vertex_count() + stems.vertex_count(), 0);
    let only: [Only; 7] = [
        ("ไม้คลุมดิน", |p| p.cover = 1.0),
        ("หญ้า", |p| p.grass = 1.0),
        ("วัชพืช", |p| p.weeds = 1.0),
        ("ดอกไม้", |p| p.flowers = 1.0),
        ("เฟิร์น", |p| p.ferns = 1.0),
        ("กล้าไม้", |p| p.saplings = 1.0),
        ("ใบแห้ง", |p| p.litter = 1.0),
    ];
    for (name, set) in only {
        let mut p = NOTHING;
        set(&mut p);
        let (m, _) = floor::grow(&p);
        assert!(m.vertex_count() > 0, "{name} เปิดแล้วไม่ขึ้น");
        check_mesh(&m);
    }
    let spots = floor::flower_spots(&FloorParams::default());
    assert!(spots.len() > 100);
    for (q, _, _) in spots {
        assert!(terrain::trail(q.x, q.z) < 0.5, "ดอกไม้ขึ้นกลางทางเดิน");
        assert!((q.y - terrain::height(q.x, q.z, 1.0)).abs() < 1e-3);
    }
}

// ตรวจไฟล์: props.rs
#[test]
fn stones_mushrooms_and_logs_sit_on_the_ground() {
    let p = FloorParams::default();
    let make: [fn(&mut Mesh, &FloorParams); 2] = [props::stones, props::mushrooms];
    for f in make {
        let (mut none, mut some) = (Mesh::default(), Mesh::default());
        f(&mut none, &NOTHING);
        assert_eq!(none.vertex_count(), 0);
        f(&mut some, &p);
        check_mesh(&some);
        for q in some.positions.as_chunks::<3>().0 {
            let up = q[1] - terrain::height(q[0], q[2], p.relief);
            assert!((-1.0..1.2).contains(&up), "ลอยหรือจม {up}");
        }
    }
    assert_eq!(
        (
            props::log_lines(&NOTHING).count(),
            props::log_lines(&p).count()
        ),
        (0, 7)
    );
    assert!(props::log_lines(&p).all(|(a, b, r)| (b - a).len() > 2.0 && r > 0.1));
    assert!(props::boulders(&p).count() > 3 && props::boulders(&p).all(|(_, r)| r > 0.2));
    let mut m = [Mesh::default(), Mesh::default(), Mesh::default()];
    let [wood, solid, leaves] = &mut m;
    props::logs(wood, solid, leaves, &p);
    check_mesh(wood);
}

// ตรวจไฟล์: terrain.rs
#[test]
fn snow_and_slopes_follow_the_ground() {
    for i in 0..400 {
        let a = i as f32 * 0.7;
        let r = i as f32 * 0.06;
        let (x, z) = (a.cos() * r, a.sin() * r);
        assert!((0.0..=1.0).contains(&terrain::trail(x, z)));
        let bare = terrain::height(x, z, 1.0);
        let snow = terrain::ground(x, z, 1.0, 0.5) - bare;
        assert!((snow - 0.5 * terrain::drift(x, z)).abs() < 1e-3 && snow > 0.05);
        let n = terrain::slope(x, z, 1.0);
        assert!((n.len() - 1.0).abs() < 1e-3 && n.y > 0.5);
    }
    assert!(
        terrain::drift(0.0, 0.0) < 0.5 * terrain::drift(9.0, 0.0),
        "โคนต้นหิมะต้องบางกว่า"
    );
}

// ตรวจไฟล์: woods.rs
#[test]
fn the_ring_stays_out_of_the_clearing() {
    let (leaves, trunks) = woods::ring(&FloorParams::default());
    for m in [&leaves, &trunks] {
        check_mesh(m);
        let near = m.positions.as_chunks::<3>().0.iter();
        let near = near.fold(f32::MAX, |a, q| a.min(q[0].hypot(q[2])));
        assert!(near > 14.0, "ป่ารุกเข้าลานเหลือ {near} เมตร");
    }
    let none = build_woods(&NOTHING);
    assert_eq!(none.wood.vertex_count() + none.leaves.vertex_count(), 0);
    // ปิดความหลากหลายเหลือไม้ใบกว้างชนิดเดียว ไม่มีไม้เขียวทั้งปี
    let evergreen = |variety: f32| {
        let p = FloorParams {
            variety,
            ..FloorParams::default()
        };
        woods::ring(&p).0.uvs.iter().step_by(2).any(|&u| u >= 2.0)
    };
    assert!(evergreen(1.0) && !evergreen(0.0));
}
