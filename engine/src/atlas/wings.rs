//! ภาพปีกผีเสื้อกับปีกนก ปีกข้างเดียว หน้าเว็บกลับด้านเป็นอีกข้าง

use super::{Cell, H, Sheet};
use crate::math::{mix3, smoothstep};

pub fn paint(sheet: &mut Sheet) {
    butterfly(sheet);
    bird(sheet);
}

/// ระยะจากขอบแผ่นปีกรูปหยดน้ำที่งอกจากโคน ค่าบวกคืออยู่ในปีก หน่วยเป็นส่วนของความยาวปีก
fn lobe(x: f32, y: f32, turn: f32, long: f32, fat: f32) -> (f32, f32) {
    let (s, c) = turn.sin_cos();
    let (along, across) = ((x * c + y * s) / long, (-x * s + y * c) / long);
    if !(0.0..=1.0).contains(&along) {
        return (-1.0, along);
    }
    let half = fat
        * (along.powf(0.75) * std::f32::consts::PI)
            .sin()
            .max(0.0)
            .powf(0.62);
    (half - across.abs(), along)
}

/// พื้นปีกขาวนวลไว้ให้หน้าเว็บย้อมสี ขอบดำ เส้นปีกดำ จุดขาวตามขอบ
fn butterfly(sheet: &mut Sheet) {
    sheet.each(Cell::Wing, (0.0, 0.0), (H, H), |px, py, rgb, alpha| {
        let (x, y) = (px / H, 0.52 - py / H);
        let (fore, fa) = lobe(x, y, 0.60, 0.93, 0.27);
        let (hind, ha) = lobe(x, y, -0.52, 0.76, 0.34);
        let (edge, along, turn) = if fore > hind {
            (fore, fa, 0.60)
        } else {
            (hind, ha, -0.52)
        };
        let k = smoothstep(0.0, 0.006, edge);
        if k <= 0.0 {
            return;
        }
        let border = smoothstep(0.075, 0.045, edge).max(smoothstep(0.80, 0.90, along));
        let angle = y.atan2(x) - turn;
        let vein = smoothstep(0.93, 0.99, (angle * 17.0).cos()) * smoothstep(0.12, 0.3, along);
        let dot = smoothstep(0.55, 0.8, (angle * 24.0).cos())
            * smoothstep(0.035, 0.022, (edge - 0.03).abs() + 0.012);
        let glow = 1.0 - 0.35 * along;
        let mut c = [glow, glow, glow];
        c = mix3(c, [0.06, 0.05, 0.05], border.max(vein * 0.7));
        c = mix3(c, [0.95, 0.93, 0.86], dot);
        *rgb = c;
        *alpha = alpha.max(k);
    });
}

/// ปีกนกกาง ปลายปีกเป็นแฉกขน
fn bird(sheet: &mut Sheet) {
    sheet.each(Cell::Feather, (0.0, 0.0), (H, H), |px, py, rgb, alpha| {
        let (x, y) = (px / H, 0.5 - py / H);
        let front = 0.13 * (x * 2.6).sin() - 0.16 * x * x;
        let slots = 0.05 * smoothstep(0.45, 0.95, x) * (x * 62.0).sin();
        let back = front - 0.30 * (1.0 - x).max(0.0).powf(0.42) - 0.05 + slots;
        let k = smoothstep(0.0, 0.008, (front - y).min(y - back)) * smoothstep(1.0, 0.985, x);
        if k <= 0.0 {
            return;
        }
        let row = 0.82 + 0.18 * ((y - front) * 70.0 + x * 9.0).sin();
        *rgb = [row, row, row];
        *alpha = alpha.max(k);
    });
}
