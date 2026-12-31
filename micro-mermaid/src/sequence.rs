// Reads and places a sequence diagram: a column for each participant, and a row for each message.
use crate::{Drawing, Error, HEAD, Label, Point, Role, Shape, Step, Stroke, Words, head, plain, unended, wrong};

enum Row {
    Message { from: usize, to: usize, text: String, stroke: Stroke, tip: Tip },
    /// Over one or more columns, or on one side of the first.
    Note { from: usize, to: usize, side: Side, text: String },
    Open { word: String, text: String, line: usize },
    Else(String),
    End,
}

/// The end of a message: `->`, `->>` and `-)`, which waits for no answer.
#[derive(Clone, Copy, PartialEq)]
enum Tip {
    None,
    Filled,
    Open,
}

impl Tip {
    /// How much of the line it covers.
    fn long(self) -> f64 {
        if self == Tip::Filled { HEAD } else { 0.0 }
    }

    fn put(self, at: Point, dir: f64, out: &mut Vec<Shape>) {
        match self {
            Tip::None => {}
            Tip::Filled => out.push(head(at, (dir, 0.0))),
            Tip::Open => {
                let side = |y: f64| (at.0 - dir * HEAD, at.1 + y);
                out.push(Shape::Path { from: side(-4.0), steps: vec![Step::Line(at), Step::Line(side(4.0))], role: Role::Edge, stroke: Stroke::Solid });
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Over,
    Right,
}

pub struct Talk {
    /// The name in the source, and the words in the box.
    people: Vec<(String, String)>,
    rows: Vec<Row>,
    left_out: Vec<Error>,
}

pub fn read(lines: &[(usize, &str)]) -> Result<Talk, Error> {
    let mut t = Talk { people: Vec::new(), rows: Vec::new(), left_out: Vec::new() };
    // The boxes that are open: which kind, and at which line.
    let mut open: Vec<(&str, usize)> = Vec::new();
    for &(n, l) in lines {
        let l = unended(l);
        let (word, rest) = l.split_once(char::is_whitespace).unwrap_or((l, ""));
        let rest = rest.trim();
        match word {
            "participant" | "actor" => {
                let (id, name) = rest.split_once(" as ").unwrap_or((rest, rest));
                if id.is_empty() || id.contains("@{") {
                    return wrong(n, format!("\"{word}\" needs a name, and \"{rest}\" is none that is read"));
                }
                let (i, name) = (t.person(id.trim()), plain(name, n, &mut t.left_out)?);
                t.people[i].1 = name;
            }
            "Note" | "note" => {
                let Some((place, text)) = rest.split_once(':') else { return wrong(n, "the note has no \":\" before its words") };
                let sides = [("left of ", Side::Left), ("right of ", Side::Right), ("over ", Side::Over)];
                let Some((who, side)) = sides.iter().find_map(|s| place.strip_prefix(s.0).map(|w| (w, s.1))) else {
                    return wrong(n, format!("a note is \"over\", \"left of\" or \"right of\" somebody, not \"{}\"", place.trim()));
                };
                let who: Vec<usize> = who.split(',').map(|w| t.person(w.trim())).collect();
                let (from, to) = (*who.iter().min().unwrap(), *who.iter().max().unwrap());
                let text = t.words(text, n)?;
                t.rows.push(Row::Note { from, to, side, text });
            }
            "alt" | "opt" | "loop" => {
                open.push((word, n));
                let text = plain(rest, n, &mut t.left_out)?;
                t.rows.push(Row::Open { word: word.into(), text, line: n });
            }
            "else" if open.last().is_some_and(|o| o.0 == "alt") => {
                let text = plain(rest, n, &mut t.left_out)?;
                t.rows.push(Row::Else(text));
            }
            "else" => return wrong(n, "\"else\" without an alt"),
            "end" if rest.is_empty() => {
                let Some((word, from)) = open.pop() else { return wrong(n, "\"end\" without an alt, opt or loop") };
                // It would have no place to stand, and its words with it.
                let start = t.rows.iter().rposition(|r| matches!(r, Row::Open { line, .. } if *line == from)).unwrap_or(0);
                if !t.rows[start..].iter().any(|r| matches!(r, Row::Message { .. } | Row::Note { .. })) {
                    return wrong(from, format!("this \"{word}\" has no message in it"));
                }
                t.rows.push(Row::End);
            }
            "activate" | "deactivate" if !rest.is_empty() && !rest.contains(':') => t.left_out.push(Error { line: n, text: BARS.into() }),
            _ => t.message(l, n)?,
        }
    }
    if let Some((word, n)) = open.last() {
        return wrong(*n, format!("this \"{word}\" has no \"end\""));
    }
    if t.people.is_empty() {
        return wrong(1, "the sequence is empty");
    }
    Ok(t)
}

impl Talk {
    fn person(&mut self, id: &str) -> usize {
        self.people.iter().position(|p| p.0 == id).unwrap_or_else(|| {
            self.people.push((id.into(), id.into()));
            self.people.len() - 1
        })
    }

    /// The words after the `:` of a message or a note.
    fn words(&mut self, text: &str, n: usize) -> Result<String, Error> {
        let mut text = text.trim();

        if let Some(r) = text.strip_prefix("wrap:").or(text.strip_prefix("nowrap:")) {
            self.left_out.push(Error { line: n, text: format!("\"{}\" is left out", &text[..text.len() - r.len()]) });
            text = r;
        }
        let text = plain(text, n, &mut self.left_out)?;
        // For Mermaid a `;` ends the words, and what comes then is one more line.
        let more = text.split_once(';').and_then(|t| t.1.split_once(':')).is_some_and(|m| ["->", "--", "-)", "-x"].iter().any(|a| m.0.contains(a)));
        if more { wrong(n, "a message after a \";\" is not read: each needs a line of its own") } else { Ok(text) }
    }

    fn message(&mut self, l: &str, n: usize) -> Result<(), Error> {
        let word = l.split_whitespace().next().unwrap_or("");
        let (who, text) = l.split_once(':').unwrap_or((l, ""));
        // The first arrow in the line, the longest that starts there.
        let arrows = [
            ("-->>", Stroke::Dashed, Tip::Filled), ("->>", Stroke::Solid, Tip::Filled), ("-->", Stroke::Dashed, Tip::None), ("->", Stroke::Solid, Tip::None),
            ("--)", Stroke::Dashed, Tip::Open), ("-)", Stroke::Solid, Tip::Open),
        ];
        let found = arrows.iter().filter_map(|a| who.find(a.0).map(|i| (i, a))).min_by_key(|f| (f.0, 4 - f.1.0.len()));
        let Some((i, &(arrow, stroke, tip))) = found else {
            return wrong(n, format!("\"{word}\" is not read here: participant, actor, Note, alt, else, opt, loop, end and messages with ->>, -->>, ->, -->, -) and --) are"));
        };
        let (from, to) = (who[..i].trim(), who[i + arrow.len()..].trim());
        let busy = to.strip_prefix(['+', '-']).filter(|t| t.starts_with(|c: char| c.is_alphanumeric() || c == '_'));
        if busy.is_some() {
            self.left_out.push(Error { line: n, text: BARS.into() });
        }
        let to = busy.unwrap_or(to);
        let odd = |s: &str| s.is_empty() || s.starts_with(['+', '-', '>', ')', 'x']) && s.len() > 1 && !s.starts_with('x') || s.ends_with(['<', '-', '(', ')']) || s.contains("()") || s.contains("->") || s.contains("--");
        if odd(from) || odd(to) {
            return wrong(n, format!("\"{}\" is not a message that is drawn: A->>B: words", who.trim()));
        }
        if !l.contains(':') {
            return wrong(n, format!("the message \"{l}\" has no \":\" before its words"));
        }
        let (from, to) = (self.person(from), self.person(to));
        let text = self.words(text, n)?;
        self.rows.push(Row::Message { from, to, text, stroke, tip });
        Ok(())
    }
}

/// What is said for `activate`, `deactivate`, `->>+` and `->>-`: who does something meanwhile. Every
/// message, its order and its two ends are the same without it.
const BARS: &str = "the bar that shows who is active is left out";

/// How far a message to oneself goes out.
const LOOP: f64 = 30.0;
const PAD: f64 = 10.0;

/// A box round some rows that is being drawn.
struct Frame {
    top: f64,
    left: f64,
    right: f64,
    /// Where an `else` starts.
    cuts: Vec<f64>,
    shapes: Vec<Shape>,
    /// How wide its words are.
    words: f64,
}

pub fn place(talk: &Talk, words: &Words) -> Drawing {
    let names: Vec<Label> = talk.people.iter().map(|p| words.label(&p.1)).collect();
    let half: Vec<f64> = names.iter().map(|l| (l.w / 2.0 + 14.0).max(40.0)).collect();
    let labels: Vec<Label> = talk.rows.iter().map(|r| match r {
        Row::Message { text, .. } | Row::Note { text, .. } | Row::Open { text, .. } | Row::Else(text) => words.label(text),
        Row::End => Label::default(),
    }).collect();

    // How far apart two columns must be. The nearest are done first, and what is still missing
    // between two that are further apart is shared by all gaps between them.
    let last = names.len() - 1;
    let mut needs: Vec<(usize, usize, f64)> = (0..last).map(|i| (i, i + 1, half[i] + half[i + 1] + 20.0)).collect();
    // What stands out at the first and the last column.
    let (mut left, mut right) = (half[0], half[last]);
    for (row, l) in talk.rows.iter().zip(&labels) {
        let mut beside = |i: usize, before: f64, after: f64| {
            if i > 0 { needs.push((i - 1, i, before + 12.0)) } else { left = left.max(before) }
            if i < last { needs.push((i, i + 1, after + 12.0)) } else { right = right.max(after) }
        };
        match row {
            Row::Message { from, to, .. } if from == to => beside(*from, 0.0, LOOP + 8.0 + l.w),
            Row::Message { from, to, .. } => needs.push((*from.min(to), *from.max(to), l.w + 28.0)),
            Row::Note { from, to, side: Side::Over, .. } if from == to => beside(*from, l.w / 2.0 + PAD, l.w / 2.0 + PAD),
            Row::Note { from, to, side: Side::Over, .. } => needs.push((*from, *to, l.w - 20.0)),
            Row::Note { from, side: Side::Left, .. } => beside(*from, l.w + 2.0 * PAD + 8.0, 0.0),
            Row::Note { from, .. } => beside(*from, 0.0, l.w + 2.0 * PAD + 8.0),
            _ => {}
        }
    }
    needs.sort_by_key(|n| n.1 - n.0);
    let mut gaps = vec![0.0; last];
    for (a, b, need) in needs {
        let more = (need - gaps[a..b].iter().sum::<f64>()) / (b - a) as f64;
        gaps[a..b].iter_mut().for_each(|g| *g += more.max(0.0));
    }
    let mut x = vec![0.0; last + 1];
    (0..last).for_each(|i| x[i + 1] = x[i] + gaps[i]);

    let mut shapes = Vec::new();
    let high = names.iter().map(|l| l.h).fold(0.0, f64::max) + 20.0;
    let people = |y: f64, out: &mut Vec<Shape>| {
        for i in 0..=last {
            out.push(Shape::Rect { at: (x[i] - half[i], y), size: (half[i] * 2.0, high), radius: 6.0, role: Role::Node, stroke: Stroke::Solid });
            names[i].put((x[i], y + high / 2.0), Role::Node, out);
        }
    };
    people(0.0, &mut shapes);

    let mut y = high + 14.0;
    let mut frames: Vec<Frame> = Vec::new();
    let (mut min, mut max) = (-left, x[last] + right);
    for (row, l) in talk.rows.iter().zip(&labels) {
        // How far to the left and to the right this row goes.
        let mut wide = (f64::MAX, f64::MIN);
        match row {
            Row::Message { from, to, stroke, tip, .. } if from == to => {
                let (a, b) = (x[*from], y + (l.h - 18.0).max(0.0) / 2.0);
                let (out, end) = (a + LOOP * 1.3, (a + tip.long(), b + 18.0));
                shapes.push(Shape::Path { from: (a, b), steps: vec![Step::Curve((out, b), (out, b + 18.0), end)], role: Role::Edge, stroke: *stroke });
                tip.put((a, b + 18.0), -1.0, &mut shapes);
                l.put((a + LOOP + 8.0 + l.w / 2.0, b + 9.0), Role::Edge, &mut shapes);
                wide = (a, a + LOOP + 8.0 + l.w);
                y += l.h.max(18.0) + 16.0;
            }
            Row::Message { from, to, stroke, tip, .. } => {
                let (a, b) = (x[*from], x[*to]);
                y += l.h + 5.0;
                let dir = (b - a).signum();
                l.put(((a + b) / 2.0, y - 5.0 - l.h / 2.0), Role::Edge, &mut shapes);
                let end = b - dir * tip.long();
                shapes.push(Shape::Path { from: (a, y), steps: vec![Step::Line((end, y))], role: Role::Edge, stroke: *stroke });
                tip.put((b, y), dir, &mut shapes);
                wide = (a.min(b), a.max(b));
                y += 14.0;
            }
            Row::Note { from, to, side, .. } => {
                let w = l.w + 2.0 * PAD;
                let (a, w) = match side {
                    Side::Left => (x[*from] - 8.0 - w, w),
                    Side::Right => (x[*from] + 8.0, w),
                    Side::Over if from == to => (x[*from] - w / 2.0, w),
                    Side::Over => (x[*from] - 20.0, x[*to] - x[*from] + 40.0),
                };
                shapes.push(Shape::Rect { at: (a, y), size: (w, l.h + 12.0), radius: 5.0, role: Role::Note, stroke: Stroke::Solid });
                l.put((a + w / 2.0, y + 6.0 + l.h / 2.0), Role::Note, &mut shapes);
                wide = (a, a + w);
                y += l.h + 12.0 + 14.0;
            }
            Row::Open { word, .. } => {
                let tag = words.label(word);
                let mut f = Frame { top: y, left: f64::MAX, right: f64::MIN, cuts: Vec::new(), shapes: Vec::new(), words: tag.w + l.w + 40.0 };
                // From the left border, which is not known before its end.
                f.shapes.push(Shape::Rect { at: (0.0, y), size: (tag.w + 16.0, tag.h + 8.0), radius: 4.0, role: Role::Frame, stroke: Stroke::Solid });
                tag.put((8.0 + tag.w / 2.0, y + 4.0 + tag.h / 2.0), Role::Frame, &mut f.shapes);
                l.put((tag.w + 28.0 + l.w / 2.0, y + 4.0 + l.h / 2.0), Role::Frame, &mut f.shapes);
                frames.push(f);
                y += l.h.max(tag.h) + 18.0;
            }
            Row::Else(_) => {
                let f = frames.last_mut().unwrap();
                f.cuts.push(y);
                f.words = f.words.max(l.w + 24.0);
                l.put((12.0 + l.w / 2.0, y + 6.0 + l.h / 2.0), Role::Frame, &mut f.shapes);
                y += l.h + 16.0;
            }
            Row::End => {
                let f = frames.pop().unwrap();
                if f.left > f.right {
                    y += 6.0;
                    continue;
                }
                // Round the boxes of names too, if it goes out to these columns.
                let (a, b) = (f.left - 24.0, (f.right + 24.0).max(f.left - 24.0 + f.words));
                shapes.push(Shape::Rect { at: (a, f.top), size: (b - a, y - f.top), radius: 6.0, role: Role::Frame, stroke: Stroke::Dashed });
                shapes.extend(f.cuts.iter().map(|c| Shape::Path { from: (a, *c), steps: vec![Step::Line((b, *c))], role: Role::Frame, stroke: Stroke::Dashed }));
                shapes.extend(f.shapes.into_iter().map(|s| match s {
                    Shape::Rect { at, size, radius, role, stroke } => Shape::Rect { at: (at.0 + a, at.1), size, radius, role, stroke },
                    Shape::Text { middle, text, face, role } => Shape::Text { middle: (middle.0 + a, middle.1), text, face, role },
                    s => s,
                }));
                wide = (a, b);
                y += 14.0;
            }
        }
        (min, max) = (min.min(wide.0), max.max(wide.1));
        if let Some(f) = frames.last_mut() {
            (f.left, f.right) = (f.left.min(wide.0), f.right.max(wide.1));
        }
    }
    people(y, &mut shapes);

    // The line down from each participant, with a gap where words are.
    let mut lines = Vec::new();
    for at in x {
        let mut holes: Vec<Point> = shapes.iter().filter_map(|s| match s {
            Shape::Text { middle, text, face, role } if *role != Role::Node => {
                let (w, h) = (words.measure)(text, *face);
                ((middle.0 - at).abs() < w / 2.0 + 3.0).then_some((middle.1 - h / 2.0, middle.1 + h / 2.0))
            }
            _ => None,
        }).collect();
        holes.push((y, y));
        holes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut from = high;
        for (a, b) in holes {
            if a > from + 1.0 {
                lines.push(Shape::Path { from: (at, from), steps: vec![Step::Line((at, a))], role: Role::Life, stroke: Stroke::Solid });
            }
            from = from.max(b);
        }
    }
    lines.extend(shapes);
    let shapes = lines.into_iter().map(|s| crate::layout::moved(s, (-min, 0.0))).collect();
    Drawing { size: (max - min, y + high), shapes, left_out: talk.left_out.clone() }

}
