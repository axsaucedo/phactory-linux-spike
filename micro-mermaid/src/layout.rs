// Places a flowchart, in layers (after Sugiyama). Every box gets a layer, and between two layers of
// boxes is one for the words of arrows. An arrow is a chain of points, one in each layer it passes,
// that keep their room beside the boxes and the words there, and it bends only between layers. So no
// arrow goes through a box or through the words of another. A group is laid out by itself first and
// is then one large box. An arrow into it or out of it has a gate on its border, which is a point in
// the first or the last layer of its inside, so that the arrow keeps its room there too.
//
// "Across" is along a layer and "down" from layer to layer. For LR the two are swapped at the end.
use crate::flow::{Chart, Kind};
use std::f64::consts::PI;

use crate::{Drawing, HEAD, Label, Point, Role, Shape, Step, Stroke, Words, head, spread};

/// What is laid out: a box, or a group with all in it. Its places are from its top left corner.
struct Part {
    size: Point,
    shapes: Vec<Shape>,
    /// Where arrows to and from what is in it pass its border: which arrow, and the place.
    gates: Vec<(usize, Point)>,
}

/// An arrow that passes the border of a group, and if it does so on the side where the layers end.
type Gate = (usize, bool);

/// What stands in a layer: first all parts, then the points of arrows.
struct Item {
    across: f64,
    down: f64,
    label: Option<Label>,
    layer: usize,
    /// Its neighbours in the layer above and in the one below.
    links: [Vec<Link>; 2],
}

struct Link {
    to: usize,
    /// Where the arrow is at the other one and at this one, from the middle of each.
    there: f64,
    here: f64,
    /// How much it matters that it is straight.
    weight: f64,
}

/// An arrow that is part of this level, turned so that it runs down.
struct Run {
    edge: usize,
    /// It was turned: its head is at the upper end.
    back: bool,
    /// If each end is at a box of this level, and not at a gate.
    ends: [bool; 2],
    /// How many layers more than one it goes over at least.
    long: usize,
    /// The items it goes through, from part to part. A gate of this level is an item too.
    items: Vec<usize>,
}

pub fn place(chart: &Chart, words: &Words) -> Drawing {
    // Each group is ordered by itself. So it is all placed again, with the arrows into the groups in
    // the order in which they came from above the last time, and then so with those from below. The
    // one with the fewest crossings is taken.
    let far = Far::default();
    let place = || level(chart, None, chart.right, &[], words, &far);
    let mut all = vec![place()];
    let start = far.take();
    for below in [false, true] {
        far.replace(start.clone());
        for _ in 0..if start.is_empty() { 0 } else { 3 } {
            far.borrow_mut().retain(|k, _| k.2 == below);
            all.push(place());
        }
    }
    let all = all.into_iter().min_by_key(|p| crossings(&p.shapes)).unwrap();
    Drawing { size: all.size, shapes: all.shapes, left_out: chart.left_out.clone() }
}

/// Where an arrow of a group is at its other end, across: of which group, which arrow, and if that is below.
type Far = std::cell::RefCell<std::collections::HashMap<(usize, usize, bool), f64>>;

/// How often arrows cross. Each bend counts as the straight line between its ends.
fn crossings(shapes: &[Shape]) -> usize {
    let lines: Vec<(Point, Point)> = shapes.iter().flat_map(|s| {
        let Shape::Path { from, steps, role: Role::Edge, .. } = s else { return Vec::new() };
        let mut at = *from;
        steps.iter().map(|s| match s { Step::Line(p) | Step::Curve(_, _, p) => (std::mem::replace(&mut at, *p), *p) }).collect()
    }).collect();
    let side = |a: Point, b: Point, c: Point| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let cross = |a: &(Point, Point), b: &(Point, Point)| side(a.0, a.1, b.0) * side(a.0, a.1, b.1) < 0.0 && side(b.0, b.1, a.0) * side(b.0, b.1, a.1) < 0.0;
    lines.iter().enumerate().map(|(i, a)| lines[i + 1..].iter().filter(|b| cross(a, b)).count()).sum()
}

fn part(chart: &Chart, n: usize, right: bool, gates: &[Gate], words: &Words, far: &Far) -> Part {
    let node = &chart.nodes[n];
    let mut shapes = Vec::new();
    let stroke = if node.look.dashed { Stroke::Dashed } else { Stroke::Solid };
    shapes.push(Shape::Look(node.look));
    if node.kind == Kind::Group {
        const PAD: f64 = 16.0;
        // As in Mermaid, a group runs its own way only if no arrow goes into it or out of it.
        let right = node.right.filter(|_| gates.is_empty()).unwrap_or(right);
        let inner = level(chart, Some(n), right, gates, words, far);
        // The title has a band of its own over all else, and stands there between the arrows that
        // come in from above: as it is written if it can, else broken once, else the group gets wider.
        let mut stops: Vec<f64> = inner.gates.iter().filter(|g| !right && g.1.1 < 1.0).map(|g| g.1.0).collect();
        stops.sort_by(f64::total_cmp);
        let wide = inner.size.0;
        let title = |wrap: f64| Words { measure: words.measure, wrap }.label(&node.text);
        let from = std::iter::once(0.0).chain(stops.iter().map(|s| s + 10.0));
        let gaps: Vec<Point> = from.zip(stops.iter().map(|s| s - 10.0).chain([wide])).collect();
        let free = |label: &Label| gaps.iter().find(|(a, b)| b - a >= label.w).map(|g| g.0);
        let one = title(if stops.is_empty() { wide.max(words.wrap) } else { f64::MAX });
        let two = title(gaps.iter().map(|(a, b)| b - a).fold(0.0, f64::max));
        let (label, at) = match (free(&one), free(&two).filter(|_| two.h < one.h * 2.1)) {
            _ if stops.is_empty() => (one, 0.0),
            (Some(at), _) => (one, at),
            (_, Some(at)) => (two, at),
            _ => {
                let at = stops[0] - 10.0 - one.w;
                (one, at)
            }
        };
        let (before, after) = ((-at).max(0.0), (at + label.w - wide).max(0.0));
        let top = if label.h > 0.0 { label.h + 18.0 } else { PAD };
        let size = (before + wide + after + 2.0 * PAD, inner.size.1 + top + PAD);
        shapes.push(Shape::Rect { at: (0.0, 0.0), size, radius: 8.0, role: Role::Group, stroke });
        let by = (PAD + before + if stops.is_empty() { after / 2.0 } else { 0.0 }, top);
        let gates: Vec<(usize, Point)> = inner.gates.into_iter().map(|(e, p)| (e, add(p, by))).collect();
        label.put((PAD + before + at + label.w / 2.0, 10.0 + label.h / 2.0), Role::Group, &mut shapes);
        shapes.extend(inner.shapes.into_iter().map(|s| moved(s, by)));
        return Part { size, shapes, gates };
    }
    let label = words.label(&node.text);
    let (w, h) = ((label.w + 32.0).max(72.0), label.h + 22.0);
    let size = match node.kind {
        Kind::Diamond => {
            // The corners of the words are inside too.
            let h = label.h * 2.0 + 14.0;
            ((label.w / (1.0 - label.h / h) + 12.0).max(72.0), h)
        }
        Kind::Stadium => (w + h * 0.4, h),
        Kind::Cylinder => (w, h + 2.0 * LID),
        Kind::Start | Kind::End => (16.0, 16.0),
        _ => (w, h),
    };
    let (x, y) = (size.0 / 2.0, size.1 / 2.0);
    let role = if node.kind == Kind::Note { Role::Note } else { Role::Node };
    let rect = |radius| Shape::Rect { at: (0.0, 0.0), size, radius, role, stroke };
    match node.kind {
        Kind::Diamond => shapes.push(Shape::Polygon { points: vec![(x, 0.0), (size.0, y), (x, size.1), (0.0, y)], role: Role::Node }),
        Kind::Cylinder => {
            // Half an ellipse, from the left to the right or back.
            let half = |y: f64, up: f64| (0..=24).map(move |i| (x - x * (i as f64 * PI / 24.0).cos(), y + up * LID * (i as f64 * PI / 24.0).sin()));
            let points = half(LID, -1.0).chain(half(size.1 - LID, 1.0).collect::<Vec<_>>().into_iter().rev()).collect();
            shapes.push(Shape::Polygon { points, role: Role::Node });
            shapes.push(Shape::Path { from: (0.0, LID), steps: half(LID, 1.0).skip(1).map(Step::Line).collect(), role: Role::Node, stroke: Stroke::Solid });
        }
        k => shapes.push(rect(radius(k, size.1))),
    }
    // The dot, which is all of a start and the middle of an end. It is filled as the head of an arrow is.
    let small = match node.kind { Kind::Start => 0.0, Kind::End => 4.0, _ => x };
    if small < x {
        shapes.push(Shape::Rect { at: (small, small), size: (size.0 - 2.0 * small, size.1 - 2.0 * small), radius: x - small, role: Role::Edge, stroke: Stroke::Solid });
    }
    label.put((x, if node.kind == Kind::Cylinder { y + LID / 2.0 } else { y }), role, &mut shapes);
    Part { size, shapes, gates: Vec::new() }
}

/// How far the lid of a cylinder curves.
const LID: f64 = 7.0;

fn radius(kind: Kind, high: f64) -> f64 {
    match kind {
        Kind::Stadium | Kind::Start | Kind::End => high / 2.0,
        Kind::Round => (high / 2.0).min(18.0),
        _ => 6.0,
    }
}

/// How far inside of its rectangle the border of a box is, this far from the middle of a side.
fn inset(kind: Kind, right: bool, off: f64, (across, down): Point) -> f64 {
    let half = across / 2.0;
    match kind {
        Kind::Diamond => off / half * down / 2.0,
        Kind::Cylinder if !right => LID * (1.0 - (1.0 - (off / half).powi(2)).max(0.0).sqrt()),
        Kind::Stadium | Kind::Round | Kind::Start | Kind::End => {
            let r = radius(kind, if right { across } else { down });
            r - (r * r - (off - half + r).max(0.0).powi(2)).max(0.0).sqrt()
        }
        _ => 0.0,
    }
}

/// All that is directly in a group, or in the chart, and the gates of the group.
fn level(chart: &Chart, of: Option<usize>, right: bool, gates: &[Gate], words: &Words, far: &Far) -> Part {
    let turn = |p: Point| if right { (p.1, p.0) } else { p };
    let ids: Vec<usize> = (0..chart.nodes.len()).filter(|i| chart.nodes[*i].parent == of).collect();
    let find = |n| chart.child(of, n).and_then(|c| ids.iter().position(|i| *i == c));

    let mut runs = Vec::new();
    for (e, edge) in chart.edges.iter().enumerate() {
        if let (Some(a), Some(b)) = (find(edge.from), find(edge.to)) && a != b {
            runs.push(Run { edge: e, back: false, ends: [ids[a] == edge.from, ids[b] == edge.to], long: edge.long, items: vec![a, b] });
        }
    }
    let mut layers = layers(ids.len(), &mut runs);
    if runs.is_empty() && gates.is_empty() && ids.len() > 4 {
        // Boxes that no arrow joins stand in rows of 4, and not all in one.
        layers.iter_mut().enumerate().for_each(|(i, l)| *l = i / 4);
    }
    // The gates after the parts. One at the start goes to layer 0, and what is there moves on.
    let shift = gates.iter().any(|g| !g.1) as usize;
    layers.iter_mut().for_each(|l| *l += shift);
    let end = layers.iter().max().map_or(0, |l| l + 1);
    for (g, &(e, out)) in gates.iter().enumerate() {
        let edge = &chart.edges[e];
        let leaves = find(edge.from).is_some();
        let n = if leaves { edge.from } else { edge.to };
        let (i, gate) = (find(n).unwrap_or(0), ids.len() + g);
        let real = ids[i] == n;
        let (items, ends) = if out { (vec![i, gate], [real, false]) } else { (vec![gate, i], [false, real]) };
        runs.push(Run { edge: e, back: leaves != out, ends, long: 0, items });
        layers.push(if out { end } else { 0 });
    }

    let mut inner: Vec<Vec<Gate>> = vec![Vec::new(); ids.len()];
    for r in &runs {
        for side in 0..2 {
            if !r.ends[side] && r.items[side] < ids.len() {
                inner[r.items[side]].push((r.edge, side == 0));
            }
        }
    }
    let parts: Vec<Part> = ids.iter().zip(&inner).map(|(n, g)| part(chart, *n, right, g, words, far)).collect();
    // Where an arrow passes the border of a part, across and down, if it goes on inside.
    let gate = |i: usize, e: usize| parts.get(i).and_then(|p| p.gates.iter().find(|g| g.0 == e)).map(|g| turn(g.1));
    let sizes = parts.iter().map(|p| turn(p.size)).chain(gates.iter().map(|_| (0.0, 0.0)));
    let mut items: Vec<Item> = sizes.zip(&layers).map(|((across, down), l)| Item { across, down, label: None, layer: l * 2, links: Default::default() }).collect();
    let deep = items.iter().map(|i| i.layer + 1).max().unwrap_or(0);

    // The points of the arrows, the short arrows first. The words of a long one go where there are
    // fewest others, and then near its middle.
    let mut used = vec![0.0; deep];
    let mut by_length: Vec<usize> = (0..runs.len()).collect();
    by_length.sort_by_key(|r| layers[runs[*r].items[1]] - layers[runs[*r].items[0]]);
    for r in by_length {
        let run = &mut runs[r];
        let edge = &chart.edges[run.edge];
        let (a, b) = (run.items[0], run.items[1]);
        let (from, to) = (items[a].layer, items[b].layer);
        // The words of an arrow are where it is between parts, not at the gates.
        let label = if a.max(b) < parts.len() { words.label(&edge.text) } else { Label::default() };
        let (across, down) = turn((label.w + 8.0, label.h + 4.0));
        let at = (from + 1..to).step_by(2).min_by(|x, y| {
            let far = |l: usize| (l as f64 - (from + to) as f64 / 2.0).abs();
            (used[*x], far(*x)).partial_cmp(&(used[*y], far(*y))).unwrap()
        });
        if let Some(at) = at.filter(|_| label.w > 0.0) {
            used[at] += across;
        }
        let mut chain = vec![a];
        for layer in from + 1..to {
            let here = Some(layer) == at && label.w > 0.0;
            let (across, down) = if here { (across, down) } else { (0.0, 0.0) };
            items.push(Item { across, down, label: here.then(|| label.clone()), layer, links: Default::default() });
            chain.push(items.len() - 1);
        }
        chain.push(b);
        // From the middle of a part to its gate.
        let off = |i: usize| gate(i, run.edge).map_or(0.0, |g| g.0 - items[i].across / 2.0);
        let (first, second) = (off(a), off(b));
        let last = chain.len() - 2;
        for k in 0..=last {
            let (up, low) = (chain[k], chain[k + 1]);
            let here = if k == 0 { first } else { 0.0 };
            let there = if k == last { second } else { 0.0 };
            // One that comes back is led round, and does not pull its boxes to the side.
            let weight = if k > 0 && k < last { 6.0 } else if run.back { 0.2 } else { 1.0 };
            items[up].links[1].push(Link { to: low, there, here, weight });
            items[low].links[0].push(Link { to: up, there: here, here: there, weight });
        }
        run.items = chain;
    }

    let given = |below: bool| {
        let known = |g: &Gate| of.filter(|_| g.1 == below).and_then(|of| far.borrow().get(&(of, g.0, below)).copied());
        let mut row: Vec<(f64, usize)> = gates.iter().enumerate().filter_map(|(i, g)| Some((known(g)?, ids.len() + i))).collect();
        row.sort_by(|a, b| a.0.total_cmp(&b.0));
        row.into_iter().map(|r| r.1).collect::<Vec<_>>()
    };
    let rows = order(&items, deep, [given(false), given(true)]);
    let mut x = across(&items, &rows);
    straighten(&items, &rows, &runs, &mut x);

    // Where each arrow leaves and enters its boxes: towards its next point, in the order of these.
    let mut ports = vec![[0.0; 2]; runs.len()];
    let mut ends: Vec<(usize, usize, f64, usize)> = Vec::new();
    for (r, run) in runs.iter().enumerate() {
        let last = run.items.len() - 1;
        for (side, at, next) in [(0, 0, 1), (1, last, last - 1)] {
            let i = run.items[at];
            if run.ends[side] {
                ends.push((i, side, x[run.items[next]], r));
            } else {
                ports[r][side] = x[i] - items[i].across / 2.0 + gate(i, run.edge).map_or(0.0, |g| g.0);
            }
        }
    }
    ends.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
    for same in ends.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        let (i, side, ..) = same[0];
        let (middle, wide) = (x[i], items[i].across);
        let most = if chart.nodes[ids[i]].kind == Kind::Diamond { 0.2 * wide } else { (0.5 * wide - 12.0).max(0.0) };
        let want: Vec<Point> = same.iter().map(|e| {
            let by = e.2 - middle;
            // Straight if that can be, and else not at the corner.
            (middle + if by.abs() <= most { by } else { by.signum() * most.min(wide * 0.32) }, 1.0)
        }).collect();
        let room = (2.0 * most / (same.len() as f64 - 1.0).max(1.0)).min(16.0);
        let mut at = spread(&want, &vec![room; same.len() - 1]);
        let left = (middle - most - at[0]).max(0.0) - (at[at.len() - 1] - middle - most).max(0.0);
        at.iter_mut().for_each(|a| *a += left);
        for (e, a) in same.iter().zip(at) {
            ports[e.3][side] = a;
        }
    }

    for (r, run) in runs.iter().enumerate() {
        for (side, at) in [(0, 0), (1, run.items.len() - 1)] {
            if let Some(group) = ids.get(run.items[at]).filter(|_| !run.ends[side]) {
                far.borrow_mut().insert((*group, run.edge, side == 0), ports[r][1 - side]);
            }
        }
    }

    // The layers, one under the other, further apart where an arrow goes far to the side.
    let high: Vec<f64> = rows.iter().map(|r| r.iter().map(|i| items[*i].down).fold(0.0, f64::max)).collect();
    let point = |r: usize, k: usize| match k {
        0 => ports[r][0],
        k if k == runs[r].items.len() - 1 => ports[r][1],
        k => x[runs[r].items[k]],
    };
    let mut side = vec![0.0_f64; deep];
    for (r, run) in runs.iter().enumerate() {
        for k in 1..run.items.len() {
            let layer = items[run.items[k]].layer;
            side[layer] = side[layer].max((point(r, k) - point(r, k - 1)).abs());
        }
    }
    let mut top = vec![0.0; deep];
    for l in 1..deep {
        // Little room at gates, where no words and no heads are.
        let least = if high[l - 1] == 0.0 && l == 1 || high[l] == 0.0 && l == deep - 1 { 4.0 } else { 20.0 };
        top[l] = top[l - 1] + high[l - 1] + least + (side[l] * 0.1).min(20.0);
    }

    let left_end = (0..items.len()).map(|i| x[i] - items[i].across / 2.0).fold(f64::MAX, f64::min);
    let right_end = (0..items.len()).map(|i| x[i] + items[i].across / 2.0).fold(f64::MIN, f64::max);
    let size = turn(((right_end - left_end).max(0.0), top.last().map_or(0.0, |t| t + high[deep - 1])));
    let real = |x: f64, y: f64| turn((x - left_end, y));

    let mut out = Part { size, shapes: Vec::new(), gates: Vec::new() };
    let corner = |i: usize| (x[i] - items[i].across / 2.0, top[items[i].layer] + (high[items[i].layer] - items[i].down) / 2.0);
    for (i, p) in parts.iter().enumerate() {
        let c = corner(i);
        let by = real(c.0, c.1);
        out.shapes.extend(p.shapes.iter().map(|s| moved(s.clone(), by)));
    }
    out.gates = gates.iter().enumerate().map(|(g, gate)| (gate.0, real(x[parts.len() + g], top[items[parts.len() + g].layer]))).collect();
    for (r, run) in runs.iter().enumerate().filter(|r| chart.edges[r.1.edge].seen) {
        let edge = &chart.edges[run.edge];
        let stroke = if edge.look.dashed { Stroke::Dashed } else { edge.stroke };
        out.shapes.push(Shape::Look(edge.look));
        let last = run.items.len() - 1;
        // The border of the box at an end, where the arrow touches it.
        let border = |e: usize| {
            let i = run.items[e * last];
            let (c, item) = (corner(i), &items[i]);
            if let Some(g) = gate(i, run.edge) {
                return c.1 + g.1;
            }
            let slope = if i < parts.len() { inset(chart.nodes[ids[i]].kind, right, (ports[r][e] - x[i]).abs(), (item.across, item.down)) } else { 0.0 };
            c.1 + if e == 0 { item.down - slope } else { slope }
        };
        let heads = [edge.heads[run.back as usize] && run.ends[0], edge.heads[!run.back as usize] && run.ends[1]];
        let (start, end) = (border(0), border(1));
        let mut line = Pen { from: (ports[r][0], start + if heads[0] { HEAD - 1.0 } else { 0.0 }), steps: Vec::new(), now: (0.0, 0.0) };
        line.now = line.from;
        // Room for a head at every box, so that two arrows side by side bend at the same height.
        let room = |e: usize| if run.ends[e] { HEAD } else { 0.0 };
        line.down(top[items[run.items[0]].layer] + high[items[run.items[0]].layer] + room(0));
        let done = |line: Pen, out: &mut Vec<Shape>| {
            let step = |s: Step| match s {
                Step::Line(p) => Step::Line(real(p.0, p.1)),
                Step::Curve(a, b, c) => Step::Curve(real(a.0, a.1), real(b.0, b.1), real(c.0, c.1)),
            };
            out.push(Shape::Path { from: real(line.from.0, line.from.1), steps: line.steps.into_iter().map(step).collect(), role: Role::Edge, stroke });
        };
        for &i in &run.items[1..last] {
            let l = items[i].layer;
            if let Some(label) = &items[i].label {
                let c = corner(i);
                line.bend(x[i], top[l]);
                line.down(c.1);
                done(line, &mut out.shapes);
                label.put(real(x[i], c.1 + items[i].down / 2.0), Role::Edge, &mut out.shapes);
                let from = (x[i], c.1 + items[i].down);
                line = Pen { from, steps: Vec::new(), now: from };
                line.down(top[l] + high[l]);
            } else if high[l] > 0.0 {
                line.bend(x[i], top[l]);
                line.down(top[l] + high[l]);
            }
        }
        line.bend(ports[r][1], top[items[run.items[last]].layer] - room(1));
        line.down(end - if heads[1] { HEAD - 1.0 } else { 0.0 });
        done(line, &mut out.shapes);
        for (e, y) in [(0, start), (1, end)] {
            if heads[e] {
                out.shapes.push(head(real(ports[r][e], y), turn((0.0, if e == 0 { -1.0 } else { 1.0 }))));
            }
        }
    }
    out
}

struct Pen {
    from: Point,
    steps: Vec<Step>,
    now: Point,
}

impl Pen {
    fn down(&mut self, y: f64) {
        if y > self.now.1 {
            self.now.1 = y;
            self.steps.push(Step::Line(self.now));
        }
    }

    fn bend(&mut self, x: f64, y: f64) {
        if (x - self.now.0).abs() < 0.5 {
            self.now.0 = x;
            return self.down(y);
        }
        let half = (y - self.now.1) / 2.0;
        self.steps.push(Step::Curve((self.now.0, self.now.1 + half), (x, y - half), (x, y)));
        self.now = (x, y);
    }
}

/// A layer for each part: under all that point to it. An arrow that would close a circle is turned.
fn layers(count: usize, runs: &mut [Run]) -> Vec<usize> {
    // How many arrows away from the first one written each part is. In a circle, an arrow that does
    // not lead away from there is the one to turn: so it reads from the top as it is written.
    let mut steps = vec![usize::MAX; count];
    for r in 0..runs.len() {
        let mut next = vec![runs[r].items[0]];
        next.retain(|n| steps[*n] == usize::MAX);
        next.iter().for_each(|n| steps[*n] = 0);
        while !next.is_empty() {
            let now = std::mem::take(&mut next);
            for run in runs.iter().filter(|r| now.contains(&r.items[0])) {
                let (a, b) = (run.items[0], run.items[1]);
                if steps[b] == usize::MAX {
                    steps[b] = steps[a] + 1;
                    next.push(b);
                }
            }
        }
    }
    let mut leaves = vec![Vec::new(); count];
    let (away, other): (Vec<usize>, Vec<usize>) = (0..runs.len()).partition(|r| steps[runs[*r].items[1]] > steps[runs[*r].items[0]]);
    for r in away.into_iter().chain(other) {
        let (a, b) = (runs[r].items[0], runs[r].items[1]);
        let (mut seen, mut todo) = (vec![false; count], vec![b]);
        while let Some(n) = todo.pop() {
            if !std::mem::replace(&mut seen[n], true) {
                todo.extend(&leaves[n]);
            }
        }
        runs[r].back = seen[a];
        if seen[a] { leaves[b].push(a) } else { leaves[a].push(b) }
    }
    for r in runs.iter_mut().filter(|r| r.back) {
        r.items.reverse();
        r.ends.reverse();
    }
    let mut layer = vec![0; count];
    loop {
        let mut same = true;
        for r in runs.iter() {
            let least = layer[r.items[0]] + 1 + r.long;
            if layer[r.items[1]] < least {
                layer[r.items[1]] = least;
                same = false;
            }
        }
        if same {
            break;
        }
    }
    // What nothing points to stands just above what it points to.
    for i in 0..count {
        if !runs.iter().any(|r| r.items[1] == i) && let Some(l) = runs.iter().filter(|r| r.items[0] == i).map(|r| layer[r.items[1]] - r.long).min() {
            layer[i] = l - 1;
        }
    }
    layer
}

const STARTS: usize = 12;

/// The items of each layer from left to right, so that few arrows cross: sort each layer by the mean
/// place of its neighbours in the last one, down and up in turn, and swap two neighbours where that
/// helps. The first and the last layer stay as they are if their order is given. Tried from the order in which it is written, from its reverse, and from some mixed ones.
fn order(items: &[Item], deep: usize, given: [Vec<usize>; 2]) -> Vec<Vec<usize>> {
    let mut best: Option<(usize, Vec<Vec<usize>>)> = None;
    let mut dice = 1_u32;
    for start in 0..STARTS {
        if best.as_ref().is_some_and(|b| b.0 == 0) {
            break;
        }
        let mut rows: Vec<Vec<usize>> = (0..deep).map(|l| (0..items.len()).filter(|i| items[*i].layer == l).collect()).collect();
        for row in rows.iter_mut().filter(|_| start > 0) {
            row.reverse();
            for i in (1..row.len()).filter(|_| start > 1) {
                // The same numbers each time, so the same picture.
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                row.swap(i, (dice >> 16) as usize % (i + 1));
            }
        }
        for (row, given) in [0, deep.saturating_sub(1)].into_iter().zip(&given).filter(|g| !g.1.is_empty()) {
            rows[row] = given.clone();
        }
        let free = !given[0].is_empty() as usize..deep - !given[1].is_empty() as usize;
        let mut place = vec![0.0; items.len()];
        let note = |row: &[usize], place: &mut [f64]| row.iter().enumerate().for_each(|(p, i)| place[*i] = p as f64);
        rows.iter().for_each(|r| note(r, &mut place));
        // Where an arrow is at a neighbour: in a group it is at the box in it.
        let at = |l: &Link, place: &[f64]| place[l.to] + l.there / items[l.to].across.max(1.0);
        for round in 0..16 {
            for k in free.clone() {
                let (l, side) = if round % 2 == 0 { (k, 0) } else { (free.start + free.end - 1 - k, 1) };
                let mean = |i: usize| {
                    let to = &items[i].links[side];
                    if to.is_empty() { place[i] } else { to.iter().map(|l| at(l, &place)).sum::<f64>() / to.len() as f64 }
                };
                let mut row: Vec<(f64, usize)> = rows[l].iter().map(|i| (mean(*i), *i)).collect();
                row.sort_by(|a, b| a.0.total_cmp(&b.0));
                rows[l] = row.into_iter().map(|r| r.1).collect();
                note(&rows[l], &mut place);
            }
            for row in &mut rows[free.clone()] {
                for p in 1..row.len() {
                    // How often the arrows of the left one cross those of the right one.
                    let cross = |a: usize, b: usize| -> usize {
                        (0..2).map(|s| items[a].links[s].iter().map(|x| items[b].links[s].iter().filter(|y| at(x, &place) > at(y, &place)).count()).sum::<usize>()).sum()
                    };
                    if cross(row[p], row[p - 1]) < cross(row[p - 1], row[p]) {
                        row.swap(p - 1, p);
                        note(row, &mut place);
                    }
                }
            }
            let mut count = 0;
            for row in &rows {
                let lines: Vec<Point> = row.iter().flat_map(|i| items[*i].links[1].iter().map(|l| (place[*i] + l.here / items[*i].across.max(1.0), at(l, &place)))).collect();
                count += lines.iter().enumerate().map(|(i, a)| lines[i + 1..].iter().filter(|b| (a.0 - b.0) * (a.1 - b.1) < 0.0).count()).sum::<usize>();
            }
            if best.as_ref().is_none_or(|b| count < b.0) {
                best = Some((count, rows.clone()));
            }
        }
    }
    best.map(|b| b.1).unwrap_or_default()
}

/// How far apart the middles of two neighbours in a layer are at least.
fn gap(items: &[Item], a: usize, b: usize) -> f64 {
    let part = |i: usize| items[i].across > 0.0 && items[i].label.is_none();
    (items[a].across + items[b].across) / 2.0 + if part(a) && part(b) { 28.0 } else { 16.0 }
}

/// Long arrows without small bends: as many points in a row as can be are put at one place across.
fn straighten(items: &[Item], rows: &[Vec<usize>], runs: &[Run], x: &mut [f64]) {
    for run in runs.iter().filter(|r| r.items.len() > 3) {
        let chain = &run.items[1..run.items.len() - 1];
        let mut from = 0;
        while from < chain.len() {
            // The room that all points from this one on have.
            let (mut low, mut high, mut to) = (f64::MIN, f64::MAX, from);
            while let Some(&i) = chain.get(to) {
                let row = &rows[items[i].layer];
                let p = row.iter().position(|r| *r == i).unwrap();
                let a = if p > 0 { x[row[p - 1]] + gap(items, row[p - 1], i) } else { f64::MIN };
                let b = row.get(p + 1).map_or(f64::MAX, |n| x[*n] - gap(items, i, *n));
                if low.max(a) > high.min(b) + 0.01 {
                    break;
                }
                (low, high, to) = (low.max(a), high.min(b), to + 1);
            }
            let to = to.max(from + 1);
            let part = &chain[from..to];
            let mean = part.iter().map(|i| x[*i]).sum::<f64>() / part.len() as f64;
            part.iter().for_each(|i| x[*i] = mean.min(high).max(low));
            from = to;
        }
    }
}

/// The middle of each item across: as near to its neighbours above and below as the others in its
/// layer allow, layer after layer until it settles.
fn across(items: &[Item], rows: &[Vec<usize>]) -> Vec<f64> {
    let mut x = vec![0.0; items.len()];
    let gap = |a, b| gap(items, a, b);
    let rooms: Vec<Vec<f64>> = rows.iter().map(|r| r.windows(2).map(|w| gap(w[0], w[1])).collect()).collect();
    for (row, room) in rows.iter().zip(&rooms) {
        let mut at = -room.iter().sum::<f64>() / 2.0;
        for (k, i) in row.iter().enumerate() {
            x[*i] = at;
            at += room.get(k).unwrap_or(&0.0);
        }
    }
    for round in 0..60 {
        for k in 0..rows.len() {
            let l = if round % 2 == 0 { k } else { rows.len() - 1 - k };
            let want: Vec<Point> = rows[l].iter().map(|&i| {
                // First from one side only, which moves whole trees, and then from both.
                let sides = if round >= 8 { 0..2 } else { round % 2..round % 2 + 1 };
                let (mut sum, mut weight) = (x[i] * 0.01, 0.01);
                for n in sides.flat_map(|s| &items[i].links[s]) {
                    sum += (x[n.to] + n.there - n.here) * n.weight;
                    weight += n.weight;
                }
                (sum / weight, weight)
            }).collect();
            for (i, at) in rows[l].iter().zip(spread(&want, &rooms[l])) {
                x[*i] = at;
            }
        }
    }
    // Nothing pulls at parts that no arrow joins to the others: they go as far to the left as there is room.
    let mut seen = vec![false; items.len()];
    let mut from_left: Vec<usize> = (0..items.len()).collect();
    from_left.sort_by(|a, b| x[*a].total_cmp(&x[*b]));
    for i in from_left {
        let (mut whole, mut todo) = (Vec::new(), vec![i]);
        while let Some(n) = todo.pop() {
            if !std::mem::replace(&mut seen[n], true) {
                whole.push(n);
                todo.extend(items[n].links.iter().flatten().map(|l| l.to));
            }
        }
        let room = rows.iter().flat_map(|r| r.windows(2)).filter(|w| whole.contains(&w[1]) && !whole.contains(&w[0])).map(|w| x[w[1]] - x[w[0]] - gap(w[0], w[1]));
        let room = room.fold(f64::MAX, f64::min);
        whole.iter().filter(|_| room < f64::MAX).for_each(|n| x[*n] -= room);
    }
    x
}

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

pub fn moved(s: Shape, by: Point) -> Shape {
    let go = |p: Point| add(p, by);
    match s {
        Shape::Look(_) => s,
        Shape::Rect { at, size, radius, role, stroke } => Shape::Rect { at: go(at), size, radius, role, stroke },
        Shape::Polygon { points, role } => Shape::Polygon { points: points.into_iter().map(go).collect(), role },
        Shape::Text { middle, text, face, role } => Shape::Text { middle: go(middle), text, face, role },
        Shape::Path { from, steps, role, stroke } => {
            let steps = steps.into_iter().map(|s| match s {
                Step::Line(p) => Step::Line(go(p)),
                Step::Curve(a, b, c) => Step::Curve(go(a), go(b), go(c)),
            });
            Shape::Path { from: go(from), steps: steps.collect(), role, stroke }
        }
    }
}
