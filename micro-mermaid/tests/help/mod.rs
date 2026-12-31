// What the tests share. Each letter is 8 wide and 17 high here: no font is needed.
#![allow(dead_code)] // each test uses its part of it
use micro_mermaid::{Drawing, Point, Role, Shape, Step, draw};

pub fn place(source: &str) -> Drawing {
    draw(source, 700.0, &|t, _| (t.chars().count() as f64 * 8.0, 17.0)).unwrap_or_else(|e| panic!("{e}\n{source}"))
}

pub fn error(source: &str) -> String {
    draw(source, 700.0, &|_, _| (8.0, 17.0)).expect_err(source).to_string()
}

/// The boxes, each with its corners.
pub fn boxes(d: &Drawing) -> Vec<(Point, Point)> {
    d.shapes.iter().filter_map(|s| match s {
        Shape::Rect { at, size, role: Role::Node, .. } => Some((*at, (at.0 + size.0, at.1 + size.1))),
        _ => None,
    }).collect()
}

/// Points along every arrow.
pub fn arrows(d: &Drawing) -> Vec<Vec<Point>> {
    d.shapes.iter().filter_map(|s| {
        let Shape::Path { from, steps, role: Role::Edge, .. } = s else { return None };
        let (mut at, mut out) = (*from, vec![*from]);
        for step in steps {
            let (a, b, e) = match *step {
                Step::Line(p) => (at, p, p),
                Step::Curve(a, b, e) => (a, b, e),
            };
            for t in (1..=20).map(|t| t as f64 / 20.0) {
                let mix = |p: f64, q: f64, r: f64, s: f64| (1.0 - t).powi(3) * p + 3.0 * (1.0 - t).powi(2) * t * q + 3.0 * (1.0 - t) * t * t * r + t.powi(3) * s;
                out.push((mix(at.0, a.0, b.0, e.0), mix(at.1, a.1, b.1, e.1)));
            }
            at = e;
        }
        Some(out)
    }).collect()
}

pub fn no_faults(d: &Drawing, source: &str) {
    let all = boxes(d);
    for (i, (a, b)) in all.iter().enumerate() {
        assert!(a.0 > -0.01 && a.1 > -0.01 && b.0 < d.size.0 + 0.01 && b.1 < d.size.1 + 0.01, "a box out of the picture\n{source}");
        for (c, e) in &all[i + 1..] {
            assert!(a.0 >= e.0 || c.0 >= b.0 || a.1 >= e.1 || c.1 >= b.1, "a box over a box\n{source}");
        }
    }
    let lines = arrows(d);
    for s in &d.shapes {
        let Shape::Rect { at, size, radius: r, role: Role::Node, .. } = s else { continue };
        for p in lines.iter().flatten() {
            // How far it is from what is left of the box without its round corners.
            let out = |p: f64, at: f64, size: f64| (at + r - p).max(p - at - size + r).max(0.0);
            assert!(out(p.0, at.0, size.0).hypot(out(p.1, at.1, size.1)) > r - 0.1, "an arrow through a box\n{source}");
        }
    }
}

pub fn on_border(p: Point, boxes: &[(Point, Point)]) -> bool {
    boxes.iter().any(|(a, b)| p.0 >= a.0 - 0.1 && p.0 <= b.0 + 0.1 && ((p.1 - a.1).abs() < 0.1 || (p.1 - b.1).abs() < 0.1))
}

pub fn words(d: &Drawing) -> Vec<&str> {
    d.shapes.iter().filter_map(|s| match s { Shape::Text { text, .. } => Some(text.as_str()), _ => None }).collect()
}
