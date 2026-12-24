//! ภาพหญ้า วัชพืช ดอกไม้ป่า และพืชที่ห้อยตามกิ่ง

use super::{Cell, H, Leaf, Sheet, green};
use crate::math::{Rng, mix, mix3};

type Rgb = [f32; 3];

pub fn paint(sheet: &mut Sheet, rng: &mut Rng) {
    grass(sheet, rng);
    weed(sheet, rng);
    daisy(sheet, rng);
    violet(sheet, rng);
    orchid(sheet, rng);
    beard(sheet, rng);
}

/// ใบเรียวโค้งหนึ่งใบ เริ่มจากโคน ปลายแหลม
struct Blade {
    from: (f32, f32),
    turn: f32,
    bend: f32,
    long: f32,
    wide: f32,
    color: Rgb,
}

fn blade(sheet: &mut Sheet, cell: Cell, b: &Blade) -> (f32, f32) {
    let parts = 14;
    let mut p = b.from;
    for i in 0..parts {
        let t = i as f32 / parts as f32;
        let turn = b.turn + b.bend * t * t;
        let step = b.long / parts as f32;
        let q = (p.0 + turn.sin() * step, p.1 - turn.cos() * step);
        let w = b.wide * (1.0 - t).powf(0.7) * mix(0.75, 1.0, (t * 4.0).min(1.0));
        sheet.stroke(cell, p, q, w, b.color.map(|c| c * mix(0.62, 1.12, t)));
        p = q;
    }
    p
}

fn grass(sheet: &mut Sheet, rng: &mut Rng) {
    for i in 0..58 {
        let near = i as f32 / 58.0;
        let lean = rng.range(-0.62, 0.62);
        let color = mix3(
            [0.20, 0.31, 0.10],
            [0.52, 0.62, 0.24],
            rng.unit() * mix(0.6, 1.0, near),
        );
        let dry = if rng.unit() < 0.12 { 0.75 } else { 0.0 };
        let b = Blade {
            from: (H * (0.5 + lean * 0.22 + rng.range(-0.05, 0.05)), H * 0.995),
            turn: lean * 0.55,
            bend: lean * rng.range(0.6, 1.9),
            long: H * rng.range(0.45, 0.98) * mix(1.0, 0.75, near),
            wide: H * rng.range(0.011, 0.021),
            color: mix3(color, [0.66, 0.56, 0.30], dry),
        };
        let tip = blade(sheet, Cell::Grass, &b);
        // บางก้านออกรวง
        if i % 9 == 4 {
            for k in 0..9 {
                let y = tip.1 + k as f32 * 7.0;
                let side = if k % 2 == 0 { 0.5 } else { -0.5 };
                let l = Leaf {
                    x: tip.0,
                    y,
                    turn: side,
                    long: 17.0,
                    wide: 6.5,
                    heart: false,
                    color: [0.62, 0.55, 0.32],
                };
                sheet.leaf(Cell::Grass, &l);
            }
        }
    }
}

fn weed(sheet: &mut Sheet, rng: &mut Rng) {
    for i in 0..19 {
        let t = i as f32 / 18.0;
        let turn = rng.range(-1.35, 1.35);
        let long = H * mix(0.52, 0.24, t) * rng.range(0.85, 1.1);
        let color = mix3(
            [0.18, 0.31, 0.10],
            [0.45, 0.58, 0.21],
            rng.unit() * 0.6 + 0.4 * t,
        );
        sheet.leaf(
            Cell::Weed,
            &Leaf {
                x: H * 0.5,
                y: H * 0.985,
                turn,
                long,
                wide: long * 0.33,
                heart: false,
                color,
            },
        );
    }
    // ก้านช่อดอกเล็กของวัชพืช
    for _ in 0..4 {
        let turn = rng.range(-0.45, 0.45);
        let stem = Blade {
            from: (H * 0.5, H * 0.99),
            turn,
            bend: turn,
            long: H * rng.range(0.62, 0.9),
            wide: 5.0,
            color: [0.36, 0.42, 0.18],
        };
        let tip = blade(sheet, Cell::Weed, &stem);
        for _ in 0..16 {
            let at = (tip.0 + rng.range(-9.0, 9.0), tip.1 + rng.range(-6.0, 44.0));
            sheet.stroke(Cell::Weed, at, at, rng.range(5.0, 9.0), [0.72, 0.66, 0.46]);
        }
    }
}

/// ดอกกลีบรอบวง มองเฉียงจากด้านบน
fn bloom(
    sheet: &mut Sheet,
    cell: Cell,
    at: (f32, f32),
    size: f32,
    petals: usize,
    color: Rgb,
    heart: Rgb,
) {
    for i in 0..petals {
        let turn = i as f32 / petals as f32 * std::f32::consts::TAU;
        // กลีบด้านหลังสั้นกว่าตามมุมมอง
        let long = size * mix(0.68, 1.0, 0.5 - 0.5 * turn.cos());
        let shade = mix(0.82, 1.06, 0.5 + 0.5 * turn.cos());
        let l = Leaf {
            x: at.0,
            y: at.1,
            turn,
            long,
            wide: size * 2.9 / petals as f32,
            heart: false,
            color: color.map(|c| c * shade),
        };
        sheet.leaf(cell, &l);
    }
    sheet.stroke(cell, at, at, size * 0.55, heart.map(|c| c * 0.8));
    sheet.stroke(
        cell,
        (at.0 - 1.5, at.1 - 2.0),
        (at.0 - 1.5, at.1 - 2.0),
        size * 0.36,
        heart,
    );
}

fn stalks(
    sheet: &mut Sheet,
    rng: &mut Rng,
    cell: Cell,
    count: usize,
    leafy: bool,
) -> Vec<(f32, f32)> {
    for _ in 0..if leafy { 16 } else { 9 } {
        let turn = rng.range(-1.3, 1.3);
        let long = H * rng.range(0.14, 0.3);
        sheet.leaf(
            cell,
            &Leaf {
                x: H * 0.5,
                y: H * 0.985,
                turn,
                long,
                wide: long * 0.36,
                heart: leafy,
                color: green(rng),
            },
        );
    }
    (0..count)
        .map(|i| {
            let side = (i as f32 + 0.5) / count as f32 * 2.0 - 1.0;
            let turn = side * 0.5 + rng.range(-0.08, 0.08);
            let long = H * rng.range(0.52, 0.8);
            blade(
                sheet,
                cell,
                &Blade {
                    from: (H * 0.5, H * 0.99),
                    turn,
                    bend: side * 0.25,
                    long,
                    wide: 6.0,
                    color: [0.36, 0.48, 0.18],
                },
            )
        })
        .collect()
}

fn daisy(sheet: &mut Sheet, rng: &mut Rng) {
    for at in stalks(sheet, rng, Cell::Daisy, 6, false) {
        let size = rng.range(36.0, 52.0);
        bloom(
            sheet,
            Cell::Daisy,
            (at.0, at.1.max(60.0)),
            size,
            13,
            [0.96, 0.95, 0.90],
            [0.93, 0.72, 0.16],
        );
    }
}

fn violet(sheet: &mut Sheet, rng: &mut Rng) {
    for at in stalks(sheet, rng, Cell::Violet, 7, true) {
        let tone = mix3([0.50, 0.36, 0.78], [0.72, 0.52, 0.90], rng.unit());
        let size = rng.range(28.0, 40.0);
        bloom(
            sheet,
            Cell::Violet,
            (at.0, at.1.max(50.0)),
            size,
            5,
            tone,
            [0.95, 0.86, 0.42],
        );
    }
}

/// กล้วยไม้ ใบหนาที่โคน ก้านดอกโค้งห้อยลงข้างหนึ่ง
fn orchid(sheet: &mut Sheet, rng: &mut Rng) {
    for turn in [-0.95f32, -0.5, -0.12, 0.35, 0.8, 1.15] {
        let color = mix3([0.22, 0.36, 0.13], [0.40, 0.53, 0.20], rng.unit());
        let b = Blade {
            from: (H * 0.5, H * 0.99),
            turn,
            bend: turn * 0.8,
            long: H * rng.range(0.36, 0.5),
            wide: H * 0.05,
            color,
        };
        blade(sheet, Cell::Orchid, &b);
    }
    for side in [-1.0f32, 0.75] {
        let mut p = (H * 0.5, H * 0.96);
        let mut turn = side * 0.12;
        for i in 0..22 {
            let q = (p.0 + turn.sin() * 21.0, p.1 - turn.cos() * 21.0);
            sheet.stroke(Cell::Orchid, p, q, 4.2, [0.40, 0.44, 0.20]);
            p = q;
            turn += side * 0.085;
            if i > 8 && i % 2 == 0 {
                let size = rng.range(23.0, 33.0) * mix(1.0, 0.6, i as f32 / 22.0);
                let tone = mix3([0.93, 0.74, 0.88], [0.98, 0.93, 0.95], rng.unit());
                bloom(sheet, Cell::Orchid, p, size, 5, tone, [0.78, 0.22, 0.52]);
            }
        }
    }
}

/// ฝอยลมกับไลเคนหนวดฤาษี เส้นบางห้อยหัวลง โคนอยู่ขอบล่างของภาพ
fn beard(sheet: &mut Sheet, rng: &mut Rng) {
    for i in 0..150 {
        let near = i as f32 / 150.0;
        let x = H * (0.5 + rng.range(-0.3, 0.3) * rng.range(0.4, 1.0));
        let edge = 1.0 - ((x / H - 0.5).abs() * 2.4).powi(2);
        let color = mix3(
            [0.40, 0.45, 0.30],
            [0.72, 0.76, 0.56],
            rng.unit() * mix(0.6, 1.0, near),
        );
        let b = Blade {
            from: (x, H * 0.995),
            turn: rng.range(-0.1, 0.1),
            bend: rng.range(-0.5, 0.5),
            long: H * rng.range(0.35, 0.98) * edge.max(0.25),
            wide: rng.range(2.6, 5.2),
            color,
        };
        blade(sheet, Cell::Beard, &b);
    }
}
