//! ไม้ที่เขียวทั้งปี สนฉัตร ปาล์ม ไผ่

use super::kinds::{Plot, TAU};
use crate::atlas::Cell;
use crate::cards::Card;
use crate::math::{UP, mix, v3};
use crate::skeleton::Knot;

/// สนฉัตร กิ่งเป็นชั้น ปลายห้อย เขียวเข้มทั้งปี
pub fn fir(p: &mut Plot) -> f32 {
    let tall = p.rng.range(9.0, 17.5);
    let r = tall * 0.015;
    let bark = [0.30, 0.21, 0.15];
    let at = p.trunk(tall, r, 0.015, bark);
    let wide = tall * p.rng.range(0.17, 0.24);
    let tiers = (tall * 1.15) as usize;
    let cold = p.rng.unit();
    for i in 0..tiers {
        let t = i as f32 / tiers as f32;
        let from = at(mix(0.12, 0.985, t));
        let reach = wide * (1.0 - t).powf(0.85) + 0.25;
        let arms = 5 + ((1.0 - t) * 5.0) as usize;
        let turn = p.rng.range(0.0, TAU);
        for j in 0..arms {
            let a = turn + (j as f32 + p.rng.unit() * 0.5) / arms as f32 * TAU;
            let out = v3(a.cos(), 0.0, a.sin());
            let long = reach * p.rng.range(0.82, 1.12);
            let tone = p.rng.range(0.20, 0.42) * mix(0.75, 1.25, t);
            for (lift, k) in [(0.10f32, 1.0f32), (-0.12, 0.82)] {
                p.evergreen(&Card {
                    wide: long * 0.62,
                    droop: long * 0.34,
                    side: Some(out.cross(UP)),
                    light: Some((UP * 0.8 + out * 0.7).norm()),
                    parts: 4,
                    ..Card::new(
                        from,
                        (out + UP * lift).norm(),
                        long * k,
                        Cell::Fern,
                        [
                            mix(0.62, 0.40, cold) * tone,
                            tone,
                            mix(0.52, 0.72, cold) * tone,
                        ],
                    )
                });
            }
        }
    }
    wide
}

/// ปาล์มกับเฟิร์นต้น ใบยาวแผ่จากยอด
pub fn palm(p: &mut Plot) -> f32 {
    let tall = p.rng.range(4.5, 9.5);
    let r = tall * 0.014 + 0.05;
    let at = p.trunk(tall, r, 0.16, [0.44, 0.36, 0.26]);
    let top = at(0.97);
    let fronds = 17 + (p.rng.unit() * 7.0) as usize;
    let long = p.rng.range(2.5, 3.6);
    for i in 0..fronds {
        let a = i as f32 * 2.399;
        let t = i as f32 / fronds as f32;
        let out = v3(a.cos(), 0.0, a.sin());
        let rise = mix(1.5, -0.25, t);
        let tone = p.rng.range(0.32, 0.72) * mix(1.15, 0.72, t);
        let reach = long * p.rng.range(0.85, 1.1);
        p.evergreen(&Card {
            wide: long * 0.42,
            droop: long * mix(0.55, 0.42, t),
            side: Some(out.cross(UP)),
            light: Some((UP + out * 0.45).norm()),
            parts: 7,
            ..Card::new(
                top,
                (out + UP * rise).norm(),
                reach,
                Cell::Fern,
                [0.72 * tone, tone, 0.42 * tone],
            )
        });
    }
    long * 0.8
}

/// กอไผ่ ลำเขียวโค้งออก
pub fn bamboo(p: &mut Plot) -> f32 {
    let canes = 16 + (p.rng.unit() * 12.0) as usize;
    for _ in 0..canes {
        let a = p.rng.range(0.0, TAU);
        let out = v3(a.cos(), 0.0, a.sin());
        let foot = p.at + out * p.rng.range(0.05, 0.95);
        let tall = p.rng.range(6.0, 11.0);
        let bend = tall * p.rng.range(0.10, 0.34);
        let at =
            |t: f32| foot + out * (bend * t.powf(2.4)) + UP * (tall * (t - 0.12 * t.powi(4)) - 0.1);
        let knots = [0.0f32, 0.3, 0.6, 0.85, 1.0].map(|t| Knot {
            p: at(t),
            r: mix(0.052, 0.010, t),
        });
        let green = p.rng.range(0.75, 1.15);
        p.stem(&knots, 7, [0.62 * green, 0.86 * green, 0.26 * green]);
        for _ in 0..24 {
            let t = p.rng.range(0.34, 1.0);
            let d = (out * 0.7 + p.rng.dir() - UP * 0.35).norm();
            let size = p.rng.range(0.42, 0.82);
            let tone = p.rng.range(0.22, 0.58);
            p.evergreen(&Card {
                wide: size * 0.85,
                droop: size * 0.30,
                light: Some((UP + d * 0.5).norm()),
                ..Card::new(
                    at(t),
                    d,
                    size,
                    Cell::Strap,
                    [0.86 * tone, 1.05 * tone, 0.36 * tone],
                )
            });
        }
    }
    1.9
}
