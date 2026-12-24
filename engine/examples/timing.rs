//! จับเวลาการปั้นหนึ่งรอบบนเครื่องจริง

use std::time::Instant;
use tree_engine::{
    FloorParams, Studio, TreeParams, build_floor, build_woods, paint_bark, paint_leaves,
};

fn main() {
    let p = TreeParams::new();
    let clock = |name: &str, f: &mut dyn FnMut() -> usize| {
        let t = Instant::now();
        let n = f();
        println!("{name:<12} {:>6} ms  {n}", t.elapsed().as_millis());
    };
    let mut studio = Studio::new();
    for (name, rough) in [("tree rough", true), ("tree", false), ("tree again", false)] {
        clock(name, &mut || {
            let mut t = studio.build(&p, rough);
            let (wood, leaves) = (t.wood().indices().len() / 3, t.leaves().indices().len() / 3);
            println!("  wood {wood} leaves {leaves}");
            wood + leaves
        });
    }
    clock("bark 2048", &mut || {
        paint_bark(2048, 0, 2048, &p).color().len()
    });
    clock("sheet", &mut || paint_leaves(7).len());
    let f = FloorParams::new();
    clock("floor", &mut || {
        let mut t = build_floor(&f);
        [t.wood(), t.leaves(), t.solid(), t.soil()]
            .iter_mut()
            .map(|m| m.indices().len() / 3)
            .sum()
    });
    clock("woods", &mut || {
        let mut t = build_woods(&f);
        [t.wood(), t.leaves()]
            .iter_mut()
            .map(|m| m.indices().len() / 3)
            .sum()
    });
}
