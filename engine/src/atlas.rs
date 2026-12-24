//! แผ่นภาพพืชและปีกแมลงพื้นโปร่งใส สิบหกแบบในแผ่นเดียว วาดเองทั้งหมด

mod undergrowth;
mod wildflowers;
mod wings;

use crate::math::{Rng, mix, mix3, smoothstep};

/// แผ่นกว้างสี่ช่อง สูงสี่ช่อง ช่องละ 512
pub const WIDE: usize = CELL * 4;
pub const TALL: usize = CELL * ROWS;
pub const ROWS: usize = 4;
const CELL: usize = 512;
const H: f32 = CELL as f32;

#[derive(Clone, Copy)]
pub enum Cell {
    SprigA,
    SprigB,
    /// เถาห้อย ต่อปลายกันได้
    Strand,
    /// ไม้คลุมดินใบรูปหัวใจ
    Ground,
    /// ใบเฟิร์นก้านเดียว
    Fern,
    /// ใบยาวของเฟิร์นข้าหลวง
    Strap,
    /// ก้อนมอสฟู
    Moss,
    /// ใบไม้แห้งบนพื้น
    Litter,
    Grass,
    /// วัชพืชใบกว้างแผ่ติดดิน
    Weed,
    /// ดอกขาวไส้เหลือง
    Daisy,
    /// ดอกม่วงเล็ก
    Violet,
    /// กล้วยไม้เกาะกิ่ง
    Orchid,
    /// ฝอยลมห้อยใต้กิ่ง
    Beard,
    /// ปีกผีเสื้อข้างเดียว โคนปีกอยู่ขอบซ้าย
    Wing,
    /// ปีกนกข้างเดียว โคนปีกอยู่ขอบซ้าย
    Feather,
}

impl Cell {
    fn corner(self) -> (usize, usize) {
        let i = self as usize;
        ((i % 4) * CELL, (i / 4) * CELL)
    }

    /// [ซ้าย บน ขวา ล่าง] บนแผ่นภาพ 0 ถึง 1 เว้นขอบหนึ่งจุดกันสีช่องข้าง ๆ ซึม
    pub fn rect(self) -> [f32; 4] {
        let (x, y) = self.corner();
        let (w, t) = (WIDE as f32, TALL as f32);
        let (x, y) = (x as f32, y as f32);
        [
            (x + 1.0) / w,
            (y + 1.0) / t,
            (x + H - 1.0) / w,
            (y + H - 1.0) / t,
        ]
    }
}

struct Leaf {
    x: f32,
    y: f32,
    /// ทิศปลายใบ เรเดียน 0 คือชี้ขึ้น
    turn: f32,
    long: f32,
    wide: f32,
    heart: bool,
    color: [f32; 3],
}

struct Sheet {
    rgb: Vec<[f32; 3]>,
    alpha: Vec<f32>,
}

/// ภาพ WIDE x TALL จุดละสี่ไบต์
pub fn paint(seed: u32) -> Vec<u8> {
    let mut sheet = Sheet {
        rgb: vec![[0.17, 0.23, 0.07]; WIDE * TALL],
        alpha: vec![0.0; WIDE * TALL],
    };
    let mut rng = Rng::new(seed ^ 0xA7);
    sprig(&mut sheet, &mut rng, Cell::SprigA, 5);
    sprig(&mut sheet, &mut rng, Cell::SprigB, 7);
    strand(&mut sheet, &mut rng);
    carpet(&mut sheet, &mut rng);
    undergrowth::fern(&mut sheet, &mut rng);
    undergrowth::strap(&mut sheet, &mut rng);
    undergrowth::moss(&mut sheet, &mut rng);
    undergrowth::litter(&mut sheet, &mut rng);
    wildflowers::paint(&mut sheet, &mut rng);
    wings::paint(&mut sheet);
    let mut out = Vec::with_capacity(WIDE * TALL * 4);
    for (c, a) in sheet.rgb.iter().zip(&sheet.alpha) {
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        out.extend_from_slice(&[b(c[0]), b(c[1]), b(c[2]), b(*a)]);
    }
    out
}

fn green(rng: &mut Rng) -> [f32; 3] {
    const DEEP: [f32; 3] = [0.20, 0.31, 0.09];
    const FRESH: [f32; 3] = [0.50, 0.62, 0.20];
    let c = mix3(DEEP, FRESH, rng.unit().powf(1.3));
    let dry = if rng.unit() < 0.04 { 0.5 } else { 0.0 };
    mix3(c, [0.62, 0.52, 0.22], dry)
}

/// ช่อใบงอกจากกลางขอบล่าง แตกแขนงเล็กสองข้าง
fn sprig(sheet: &mut Sheet, rng: &mut Rng, cell: Cell, arms: usize) {
    let h = H;
    let mut leaves = Vec::new();
    for arm in 0..=arms {
        let t = arm as f32 / arms as f32;
        let lean = if arm % 2 == 0 { 1.0 } else { -1.0 };
        let (x0, y0) = (h * 0.5, h * mix(0.97, 0.45, t));
        let mut turn = lean * mix(1.05, 0.25, t) + rng.range(-0.15, 0.15);
        let mut p = (x0, y0);
        let steps = 9;
        let step = h * mix(0.047, 0.05, t);
        for i in 0..steps {
            let q = (p.0 + turn.sin() * step, p.1 - turn.cos() * step);
            sheet.stem(cell, p, q, 1.6);
            p = q;
            turn += rng.range(-0.16, 0.16) - 0.03 * lean;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let spread = if i + 1 == steps {
                0.0
            } else {
                side * rng.range(0.7, 1.25)
            };
            let long = h * rng.range(0.10, 0.145);
            leaves.push(Leaf {
                x: p.0,
                y: p.1,
                turn: turn + spread,
                long,
                wide: long * rng.range(0.42, 0.54),
                heart: false,
                color: green(rng),
            });
        }
        sheet.stem(cell, (h * 0.5, h), (x0, y0), 2.4);
    }
    shuffle(rng, &mut leaves);
    for l in &leaves {
        sheet.leaf(cell, l);
    }
}

fn strand(sheet: &mut Sheet, rng: &mut Rng) {
    let h = H;
    // ลำเถากลับมาที่กลางขอบทั้งบนและล่าง แผ่นที่ต่อกันจึงสนิท
    let stem = |y: f32| h * 0.5 + 9.0 * (y / h * std::f32::consts::TAU).sin();
    let mut leaves = Vec::new();
    let rows = 26;
    for i in 0..rows {
        let y = h * (i as f32 + 0.5) / rows as f32;
        let from = h * i as f32 / rows as f32;
        let to = h * (i as f32 + 1.0) / rows as f32;
        sheet.stem(Cell::Strand, (stem(from), from), (stem(to), to), 2.0);
        for side in [-1.0f32, 1.0] {
            let out = side * h * rng.range(0.0, 0.17);
            let long = h * rng.range(0.10, 0.15);
            // เถาห้อยหัวลง ปลายใบชี้ไปทางปลายเถาซึ่งอยู่ด้านบนของภาพ
            let turn = side * rng.range(0.25, 1.35);
            leaves.push(Leaf {
                x: stem(y) + out,
                y: y + rng.range(-6.0, 6.0),
                turn,
                long,
                wide: long * rng.range(0.44, 0.56),
                heart: false,
                color: green(rng),
            });
        }
    }
    shuffle(rng, &mut leaves);
    for l in &leaves {
        sheet.leaf(Cell::Strand, l);
    }
}

fn carpet(sheet: &mut Sheet, rng: &mut Rng) {
    let h = H;
    for i in 0..13 {
        let t = i as f32 / 12.0;
        let turn = rng.range(-1.05, 1.05);
        let reach = h * mix(0.44, 0.10, t);
        let (x, y) = (h * 0.5 + turn.sin() * reach, h * 0.96 - turn.cos() * reach);
        sheet.stem(Cell::Ground, (h * 0.5, h), (x, y), 2.6);
        let long = h * rng.range(0.2, 0.3);
        let color = mix3([0.19, 0.32, 0.12], [0.42, 0.55, 0.22], rng.unit());
        let turn = turn + rng.range(-0.3, 0.3);
        sheet.leaf(
            Cell::Ground,
            &Leaf {
                x,
                y,
                turn,
                long,
                wide: long * 0.74,
                heart: true,
                color,
            },
        );
    }
}

fn shuffle(rng: &mut Rng, v: &mut [Leaf]) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.next_u32() as usize % (i + 1));
    }
}

impl Sheet {
    /// ทาทุกจุดในกรอบ โดยไม่ล้ำออกนอกช่องของแผ่นภาพ
    fn each(
        &mut self,
        cell: Cell,
        lo: (f32, f32),
        hi: (f32, f32),
        mut f: impl FnMut(f32, f32, &mut [f32; 3], &mut f32),
    ) {
        let (cx, cy) = cell.corner();
        let clip = |v: f32| (v.max(0.0) as usize).min(CELL);
        for y in clip(lo.1)..clip(hi.1 + 1.0) {
            for x in clip(lo.0)..clip(hi.0 + 1.0) {
                let i = (cy + y) * WIDE + cx + x;
                f(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    &mut self.rgb[i],
                    &mut self.alpha[i],
                );
            }
        }
    }

    fn stem(&mut self, cell: Cell, a: (f32, f32), b: (f32, f32), w: f32) {
        self.stroke(cell, a, b, w, [0.27, 0.22, 0.12]);
    }

    fn stroke(&mut self, cell: Cell, a: (f32, f32), b: (f32, f32), w: f32, color: [f32; 3]) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let inv = 1.0 / (dx * dx + dy * dy).max(1e-6);
        let lo = (a.0.min(b.0) - w - 1.0, a.1.min(b.1) - w - 1.0);
        let hi = (a.0.max(b.0) + w + 1.0, a.1.max(b.1) + w + 1.0);
        self.each(cell, lo, hi, |x, y, rgb, alpha| {
            let t = (((x - a.0) * dx + (y - a.1) * dy) * inv).clamp(0.0, 1.0);
            let d = ((x - a.0 - dx * t).powi(2) + (y - a.1 - dy * t).powi(2)).sqrt();
            let k = (w * 0.5 + 0.6 - d).clamp(0.0, 1.0);
            *rgb = mix3(*rgb, color, k);
            *alpha = alpha.max(k);
        });
    }

    fn leaf(&mut self, cell: Cell, l: &Leaf) {
        let (s, c) = (l.turn.sin(), l.turn.cos());
        let mid = (l.x + s * l.long * 0.5, l.y - c * l.long * 0.5);
        let reach = l.long * 0.5 + l.wide * 0.5 + 5.0;
        let lo = (mid.0 - reach, mid.1 - reach);
        let hi = (mid.0 + reach, mid.1 + reach);
        // ความกว้างครึ่งใบที่ระยะ t จากโคนถึงปลาย
        let outline = |t: f32| {
            if !(0.0..=1.0).contains(&t) {
                return -4.0;
            }
            let bend = if l.heart { t.powf(0.52) } else { t.powf(0.82) };
            0.5 * l.wide * (bend * std::f32::consts::PI).sin().max(0.0).powf(0.85)
        };
        self.each(cell, lo, hi, |x, y, rgb, alpha| {
            let at = |x: f32, y: f32| {
                let (px, py) = (x - l.x, l.y - y);
                ((px * s + py * c) / l.long, px * c - py * s)
            };
            let (t, across) = at(x, y);
            // จุดส่วนใหญ่ในกรอบอยู่นอกใบเรียว ข้ามก่อนถึงส่วนที่คิดหนัก
            if across.abs() > l.wide * 0.5 + 9.0 {
                return;
            }
            // เงาที่ใบนี้ทอดลงบนใบข้างใต้
            let (st, sa) = at(x - 2.5, y - 4.5);
            let under = smoothstep(-3.0, 3.0, outline(st) - sa.abs());
            *rgb = rgb.map(|v| v * (1.0 - 0.42 * under));
            let k = (outline(t) - across.abs() + 0.5).clamp(0.0, 1.0);
            if k <= 0.0 {
                return;
            }
            let fold = if across > 0.0 { 1.14 } else { 0.86 };
            let vein = (t * 34.0 - across.abs() / l.wide * 16.0).sin();
            let mut tone = fold * (1.0 + 0.05 * vein) * mix(0.82, 1.12, t);
            tone += 0.3 * smoothstep(1.5, 0.3, across.abs()) * (1.0 - t);
            *rgb = mix3(*rgb, l.color.map(|v| v * tone), k);
            *alpha = alpha.max(k);
        });
    }
}
