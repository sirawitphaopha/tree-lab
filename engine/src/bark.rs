//! ลายเปลือกไม้ที่ต่อขอบได้สนิททุกด้าน สีดูดจากภาพต้นฉบับ

use crate::TreeParams;
use crate::math::{mix, mix3, smoothstep, tile_cells, tile_noise};

/// ภาพลายสามแผ่น ขนาดเท่ากัน จุดละสี่ไบต์
pub struct BarkMaps {
    pub color: Vec<u8>,
    pub normal: Vec<u8>,
    /// แดงคือเงาในร่อง เขียวคือความด้าน น้ำเงินคือความเป็นโลหะ (ศูนย์)
    pub surface: Vec<u8>,
}

struct Texel {
    height: f32,
    /// ความลึกของร่อง 0 คือก้นร่อง
    open: f32,
    lichen: f32,
    /// สีประจำสะเก็ดแต่ละแผ่น 0 ถึง 1
    flake: f32,
    tone: f32,
    green: f32,
}

/// วาดเฉพาะแถว from ถึงก่อน to หลายเธรดจึงแบ่งกันวาดคนละช่วงแล้วต่อกันได้พอดี
pub fn paint(size: usize, from: usize, to: usize, p: &TreeParams) -> BarkMaps {
    let rows = to - from;
    // เผื่อขอบบนล่างอีกข้างละแถว ใช้คิดความชัน
    let texels: Vec<Texel> = (0..rows + 2)
        .flat_map(|i| {
            let v = ((from + size + i - 1) % size) as f32 / size as f32;
            (0..size).map(move |x| texel(x as f32 / size as f32, v, p.seed, p.lichen))
        })
        .collect();
    let bytes = rows * size * 4;
    let mut maps = BarkMaps {
        color: Vec::with_capacity(bytes),
        normal: Vec::with_capacity(bytes),
        surface: Vec::with_capacity(bytes),
    };
    let rise = p.bark_depth * size as f32 * 0.0095;
    for y in 1..=rows {
        for x in 0..size {
            let (left, right) = ((x + size - 1) % size, (x + 1) % size);
            let t = &texels[y * size + x];
            let h = |x: usize, y: usize| texels[y * size + x].height;
            let dx = (h(left, y) - h(right, y)) * rise;
            // แกนเขียวของแผ่นผิวนูนชี้ขึ้นด้านบนภาพ ตามข้อตกลงของไฟล์ glTF
            let dy = (h(x, y + 1) - h(x, y - 1)) * rise;
            let inv = 1.0 / (dx * dx + dy * dy + 1.0).sqrt();
            push(
                &mut maps.normal,
                [dx * inv, dy * inv, inv].map(|c| c * 0.5 + 0.5),
            );
            push(&mut maps.color, shade(t));
            // เปลือกไม้ด้านทั้งแผ่น สันเปลือกกับไลเคนก็ไม่เงา
            let rough = mix(1.0, 0.95, t.height);
            push(&mut maps.surface, [mix(0.35, 1.0, t.open), rough, 0.0]);
        }
    }
    maps
}

fn push(out: &mut Vec<u8>, c: [f32; 3]) {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    out.extend_from_slice(&[b(c[0]), b(c[1]), b(c[2]), 255]);
}

// แยกเป็นฟังก์ชันจริง เบราว์เซอร์จะสลับไปใช้ตัวที่แปลแบบเร็วได้ตั้งแต่กลางงาน
#[inline(never)]
fn texel(u: f32, v: f32, seed: u32, lichen: f32) -> Texel {
    let noise = |x: i32, y: i32, wu: f32, wv: f32, salt: u32| {
        tile_noise(wu * x as f32, wv * y as f32, x, y, seed ^ salt)
    };
    // บิดพิกัดก่อน แนวสะเก็ดจึงคดตามธรรมชาติ
    let sway = noise(3, 4, u, v, 41);
    let wobble = noise(13, 9, u, v, 42);
    let (wu, wv) = (u + sway * 0.05 + wobble * 0.012, v + wobble * 0.02);

    // เนื้อเปลือกยืดตามแนวกิ่ง หลายขนาดซ้อนกัน
    let broad = noise(19, 5, wu, wv, 43);
    let middle = noise(47, 14, wu, wv, 44);
    let fine = noise(104, 30, wu, wv, 46);
    let fuzz = noise(240, 96, u, v, 47);
    let swell = noise(5, 4, u, v, 48);

    // สะเก็ดใหญ่กับสะเก็ดเล็ก หนาไม่เท่ากัน ปลายข้างหนึ่งเผยอ ขอบหยักด้วยเนื้อเปลือก
    let id = |h: u32| (h & 0xFFFF) as f32 / 65_535.0;
    let (ju, jv) = (0.32 * middle + 0.16 * fine, 0.3 * middle + 0.12 * fine);
    let big = tile_cells(wu * 25.0 + ju, wv * 8.0 + jv, 25, 8, seed ^ 53);
    let small = tile_cells(wu * 62.0 + ju, wv * 20.0 + jv, 62, 20, seed ^ 54);
    // รอยแตกเข้มเป็นช่วง ๆ แล้วจางหาย ไม่ต่อกันเป็นตาข่ายทั้งผืน
    let deep = smoothstep(-0.35, 0.3, noise(9, 6, u, v, 45) + 0.5 * broad);
    let shallow = smoothstep(-0.3, 0.4, noise(15, 10, u, v, 55) - 0.3 * broad);
    let crack = mix(1.0, smoothstep(0.0, 0.26, big.edge), 0.25 + 0.75 * deep);
    let nick = mix(1.0, smoothstep(0.0, 0.34, small.edge), 0.2 + 0.7 * shallow);
    let pit = smoothstep(-0.62, -0.2, broad + 0.5 * middle + 0.25 * fine);
    let open = crack * (0.45 + 0.55 * nick) * (0.4 + 0.6 * pit);

    let plate = 0.55 * id(big.id) + 0.45 * (0.5 + 0.75 * big.dy).clamp(0.0, 1.0);
    let chip = 0.55 * id(small.id) + 0.45 * (0.5 + 0.75 * small.dy).clamp(0.0, 1.0);
    let body = 0.5 + 0.3 * broad + 0.3 * middle + 0.2 * fine;
    let mut height = mix(0.1, 1.0, open) * (0.3 * plate + 0.24 * chip + 0.4 * body)
        + 0.05 * fine
        + 0.04 * fuzz
        + 0.07 * swell;

    // ไลเคนสีครีมเป็นคราบเล็กรูปร่างไม่แน่นอน ขึ้นเป็นหย่อม
    let spot = noise(52, 24, wu, wv, 49) + 0.45 * noise(110, 60, u, v, 52) + 0.2 * fuzz;
    let area = noise(4, 3, u, v, 50) + 0.35 * swell;
    let need = mix(1.05, 0.3, lichen) + 0.55 * smoothstep(0.35, -0.25, area);
    let on = smoothstep(need, need + 0.09, spot) * smoothstep(0.0, 0.05, lichen);
    height += 0.07 * on;

    Texel {
        height: height.clamp(0.0, 1.0),
        open,
        lichen: on * mix(0.6, 1.0, nick),
        flake: 0.55 * id(big.id >> 4) + 0.45 * id(small.id >> 4),
        tone: 0.45 * swell + 0.45 * fine + 0.35 * fuzz + 0.3 * middle,
        green: smoothstep(-0.05, 0.55, noise(6, 5, u, v, 51) + 0.25 * fine),
    }
}

/// สีจากภาพต้นฉบับ (ค่าสีจอ 0 ถึง 1) เรียงจากก้นร่องถึงยอดสะเก็ด
fn shade(t: &Texel) -> [f32; 3] {
    const PIT: [f32; 3] = [0.21, 0.155, 0.10];
    const DARK: [f32; 3] = [0.36, 0.285, 0.185];
    const MID: [f32; 3] = [0.545, 0.44, 0.30];
    const PALE: [f32; 3] = [0.75, 0.635, 0.46];
    const RUST: [f32; 3] = [0.56, 0.385, 0.215];
    const OLIVE: [f32; 3] = [0.42, 0.405, 0.205];
    const LICHEN: [f32; 3] = [0.86, 0.81, 0.60];

    let lit = (t.height + 0.12 * t.tone).clamp(0.0, 1.0);
    let mut c = mix3(DARK, MID, smoothstep(0.18, 0.55, lit));
    c = mix3(c, PALE, smoothstep(0.5, 0.92, lit) * 0.85);
    c = mix3(c, RUST, 0.4 * smoothstep(0.6, 0.95, t.flake));
    c = mix3(c, OLIVE, 0.45 * t.green * smoothstep(0.2, 0.6, t.open));
    c = mix3(PIT, c, smoothstep(0.02, 0.6, t.open));
    c = mix3(c, LICHEN, t.lichen);
    let tone = 1.0 + 0.3 * t.tone;
    c.map(|x| x * tone)
}
