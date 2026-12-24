//! ภาพของที่ขึ้นตามกิ่งและพื้น เฟิร์น มอส ใบไม้แห้ง

use super::{Cell, H, Leaf, Sheet, shuffle};
use crate::math::{Rng, mix, mix3};

/// ก้านโค้งขึ้นจากกลางขอบล่าง ใบย่อยเรียงสองข้างสั้นลงไปหาปลาย
pub fn fern(sheet: &mut Sheet, rng: &mut Rng) {
    let rib = |t: f32| (H * 0.5 + 16.0 * (t * 2.6).sin(), H * mix(0.99, 0.07, t));
    let rows = 34;
    let mut last = rib(0.0);
    for i in 1..=rows {
        let t = i as f32 / rows as f32;
        let at = rib(t);
        sheet.stem(Cell::Fern, last, at, mix(4.0, 1.4, t));
        last = at;
    }
    for i in 3..rows {
        let t = i as f32 / rows as f32;
        let (x, y) = rib(t);
        // ช่วงกลางก้านใบย่อยยาวที่สุด
        let reach = (t * 1.1).min(1.0).powf(0.55) * (1.0 - t).powf(0.85);
        for side in [-1.0f32, 1.0] {
            let long = H * (0.03 + 0.62 * reach) * rng.range(0.93, 1.05);
            let turn = side * mix(1.38, 0.7, t * t) + rng.range(-0.05, 0.05);
            let color = mix3(
                [0.17, 0.33, 0.09],
                [0.42, 0.60, 0.19],
                0.25 + 0.6 * t + rng.range(-0.15, 0.15),
            );
            sheet.leaf(
                Cell::Fern,
                &Leaf {
                    x,
                    y,
                    turn,
                    long,
                    wide: H * mix(0.043, 0.028, t),
                    heart: false,
                    color,
                },
            );
        }
    }
}

/// ใบยาวแผ่นเดียว ขอบคลื่น เส้นกลางใบเข้ม
pub fn strap(sheet: &mut Sheet, _rng: &mut Rng) {
    let leaf = |wide: f32, color| Leaf {
        x: H * 0.5,
        y: H * 0.995,
        turn: 0.0,
        long: H * 0.985,
        wide,
        heart: false,
        color,
    };
    sheet.leaf(Cell::Strap, &leaf(H * 0.60, [0.30, 0.47, 0.13]));
    sheet.leaf(Cell::Strap, &leaf(H * 0.46, [0.36, 0.54, 0.16]));
    sheet.stem(Cell::Strap, (H * 0.5, H), (H * 0.5, H * 0.1), 5.0);
}

/// ใบฝอยเล็กจำนวนมากพุ่งออกจากโคน ดูเป็นก้อนฟู
pub fn moss(sheet: &mut Sheet, rng: &mut Rng) {
    for i in 0..560 {
        let deep = 1.0 - i as f32 / 560.0;
        let turn = rng.range(-1.35, 1.35);
        let far = H * deep * rng.range(0.25, 0.62);
        let (x, y) = (
            H * 0.5 + turn.sin() * far * 1.05,
            H * 0.985 - turn.cos() * far * 0.95,
        );
        let color = mix3(
            [0.20, 0.25, 0.06],
            [0.55, 0.62, 0.20],
            rng.unit() * mix(0.55, 1.0, deep),
        );
        let long = H * rng.range(0.05, 0.12);
        sheet.leaf(
            Cell::Moss,
            &Leaf {
                x,
                y,
                turn: turn + rng.range(-0.5, 0.5),
                long,
                wide: H * 0.017,
                heart: false,
                color,
            },
        );
    }
}

/// ใบแห้งกระจายเต็มช่อง หันคนละทาง
pub fn litter(sheet: &mut Sheet, rng: &mut Rng) {
    const DRY: [[f32; 3]; 5] = [
        [0.50, 0.33, 0.15],
        [0.62, 0.45, 0.22],
        [0.36, 0.22, 0.11],
        [0.70, 0.55, 0.27],
        [0.45, 0.40, 0.16],
    ];
    let mut leaves: Vec<Leaf> = (0..44)
        .map(|_| {
            let long = H * rng.range(0.11, 0.2);
            Leaf {
                x: H * rng.range(0.2, 0.8),
                y: H * rng.range(0.2, 0.8),
                turn: rng.range(0.0, std::f32::consts::TAU),
                long,
                wide: long * rng.range(0.4, 0.56),
                heart: false,
                color: DRY[rng.next_u32() as usize % DRY.len()],
            }
        })
        .collect();
    shuffle(rng, &mut leaves);
    for l in &leaves {
        sheet.leaf(Cell::Litter, l);
    }
}
