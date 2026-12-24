//! เขียนลายเปลือกเป็นข้อมูลดิบ ไว้แปลงเป็นภาพดูตอนปรับลาย

use std::fs;
use tree_engine::{TreeParams, paint_bark, paint_leaves};

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut b = paint_bark(1024, 0, 1024, &TreeParams::new());
    fs::write(format!("{dir}/bark-color.rgba"), b.color())?;
    fs::write(format!("{dir}/bark-normal.rgba"), b.normal())?;
    fs::write(format!("{dir}/leaves.rgba"), paint_leaves(7))
}
