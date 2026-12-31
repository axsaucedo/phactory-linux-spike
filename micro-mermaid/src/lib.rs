//! A small part of Mermaid as plain shapes: the source of a flowchart, a sequence or a state
//! diagram in, and rectangles, lines and words with their places out. It has no font. The caller says how
//! large a line of text is, and draws each shape by its role, and with the colours that the author of the
//! diagram asked for.
//!
//! # What is passed over, and what is refused
//!
//! The rule: what cannot change what a diagram says is passed over, and each time it is an entry in
//! [`Drawing::left_out`], with its line. Whatever could change it is an [`Error`] with its line, and there is
//! no picture. Nothing is guessed: a line that is not known is an error, and never read as something else.
//!
//! Passed over and said:
//! - settings and a title above the diagram, between lines of `---` or in `%%{ }%%`
//! - `accTitle:` and `accDescr:`, which are for those who hear the page
//! - `click`, a link on a box
//! - styling that is not known or is for something that is not there: in `classDef`, `class`, `style`, `linkStyle`
//!   and `:::name`. In a state diagram, all styling
//! - missing quotes round a label that has brackets or `|` in it, if the brackets are in pairs and no arrow is in it
//! - bold, italic and underlined words inside of a line of a label. The words are drawn plain
//! - in a sequence, the bars of `activate`, `deactivate`, `->>+` and `->>-`, and `wrap:` before the words
//!
//! Refused:
//! - every kind of diagram but `flowchart`, `graph`, `sequenceDiagram`, `stateDiagram` and `stateDiagram-v2`
//! - the directions `RL` and `BT`
//! - shapes of boxes other than `[ ]`, `( )`, `([ ])`, `[( )]` and `{ }`, and `a@{ }`
//! - arrows with a circle or a cross, with a name, and from a box to itself
//! - a group, a box round rows or a note that does not end, that ends twice, or a second group of one name
//! - states in states, `<<fork>>`, `<<choice>>` and `--`
//! - in a sequence `par`, `critical`, `break`, `rect`, `box`, `create`, `destroy`, `autonumber`, `title`, `link`,
//!   a message with `x` or with two heads, and a second message after a `;`
//! - other HTML and Markdown in a label, such as `<sup>`, a link or a list
//!
//! Drawn, but not as Mermaid does: an `actor` is a box like others, a note stands under its state, and the
//! colours are turned for a dark page. Lines that start with `%%` are comments and nothing is said of them.

mod flow;
mod layout;
mod look;
mod sequence;
mod state;

pub use look::{Look, Rgb};

/// Right and down from the top left corner of the diagram.
pub type Point = (f64, f64);

/// What a shape is, for its colour and the width of its line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Node,
    /// The box round a `subgraph`, and its title.
    Group,
    Note,
    /// The box round an `alt`, `opt` or `loop`, and its words.
    Frame,
    /// An arrow, its head and its words.
    Edge,
    /// The line down from a participant.
    Life,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stroke {
    Solid,
    Dashed,
    Thick,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Line(Point),
    /// Two control points and the end.
    Curve(Point, Point, Point),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Face {
    Plain,
    Bold,
    Italic,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Shape {
    Rect { at: Point, size: Point, radius: f64, role: Role, stroke: Stroke },
    /// Closed: a diamond, which has a border, or the head of an arrow, which is filled.
    Polygon { points: Vec<Point>, role: Role },
    Path { from: Point, steps: Vec<Step>, role: Role, stroke: Stroke },
    /// One line of words, with this point in its middle.
    Text { middle: Point, text: String, face: Face, role: Role },
    /// Nothing to draw: the shapes from here to the next one of these look like this.
    Look(Look),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Drawing {
    pub size: Point,
    /// In the order to draw them.
    pub shapes: Vec<Shape>,
    /// What was passed over, each with its line, in their order. The rule for it is at the top of this crate.
    /// The caller should say so under the picture, since only the author knows what it was for.
    pub left_out: Vec<Error>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Error {
    /// Of the source, from 1.
    pub line: usize,
    pub text: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.text)
    }
}

impl std::error::Error for Error {}

pub(crate) fn wrong<T>(line: usize, text: impl Into<String>) -> Result<T, Error> {
    Err(Error { line, text: text.into() })
}

/// Its line without the `;` that may end it. One that ends a letter by its number or name is part of that.
pub(crate) fn unended(l: &str) -> &str {
    let bare = l.trim_end_matches(';').trim_end();
    let letter = bare.rfind(['#', '&']).is_some_and(|i| bare.len() > i + 1 && bare[i + 1..].chars().all(|c| c.is_ascii_alphanumeric() || c == '#'));
    if letter && l.len() > bare.len() { &l[..bare.len() + 1] } else { bare }
}

/// If a line that starts with a word for styling or links is one, and not a box of that name with an arrow.
pub(crate) fn styles(l: &str) -> bool {
    let mut words = l.split_whitespace();
    let known = words.next().is_some_and(|w| ["classDef", "class", "style", "linkStyle", "click"].contains(&w));
    known && words.next().is_some_and(|w| w.starts_with(|c: char| c.is_alphanumeric() || c == '_') && !["--", "==", "-.", ">"].iter().any(|a| w.contains(a)))
}

/// The lines with those made one that a label in quotes goes over.
fn joined<'a>(source: &'a str, lines: &[(usize, &'a str)]) -> Vec<(usize, &'a str)> {
    let at = |l: &str| l.as_ptr() as usize - source.as_ptr() as usize;
    let odd = |l: &&(usize, &str)| l.1.matches('"').count() % 2 == 1;
    let (mut out, mut i) = (Vec::new(), 0);
    while let Some(&(n, l)) = lines.get(i) {
        let more = lines[i + 1..].iter().position(|l| odd(&l)).filter(|_| odd(&&lines[i])).map_or(0, |m| m + 1);
        let last = lines[i + more].1;
        out.push((n, if more == 0 { l } else { &source[at(l)..at(last) + last.len()] }));
        i += more + 1;
    }
    out
}

/// How wide and high one line of text is.
pub type Measure<'a> = &'a dyn Fn(&str, Face) -> Point;

/// Read a diagram and place its parts. If it is wider than `width`, its words are broken into
/// shorter lines, as far as that goes: the result can still be wider, and is then the caller's to shrink.
pub fn draw(source: &str, width: f64, measure: Measure) -> Result<Drawing, Error> {
    // To measure is the slow part, and the same words are asked for again at each width.
    let known = std::cell::RefCell::new(std::collections::HashMap::new());
    let measure: Measure = &|text, face| {
        let key = (text.to_string(), face);
        if let Some(size) = known.borrow().get(&key) {
            return *size;
        }
        let size = measure(text, face);
        known.borrow_mut().insert(key, size);
        size
    };
    // Lines with their number, without blank ones and comments.
    let lines = source.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|l| !l.1.is_empty() && !l.1.starts_with("%%") || l.1.starts_with("%%{"));
    let mut lines: Vec<(usize, &str)> = lines.collect();
    let mut set = settings(&mut lines);
    lines.retain(|&(line, l)| {
        let heard = ["accTitle:", "accDescr:"].iter().any(|w| l.starts_with(w));
        if heard {
            set.push(Error { line, text: format!("\"{l}\" is left out") });
        }
        !heard
    });
    let mut lines = lines.into_iter();
    let Some((n, first)) = lines.next() else { return wrong(1, "the diagram is empty") };
    let (kind, rest) = first.split_once(char::is_whitespace).unwrap_or((first, ""));
    let lines: Vec<(usize, &str)> = lines.collect();
    let place: Box<dyn Fn(f64) -> Drawing> = match kind {
        "flowchart" | "graph" => {
            let chart = flow::read((n, rest.trim()), &joined(source, &lines))?;
            Box::new(move |wrap| layout::place(&chart, &Words { measure, wrap }))
        }
        "stateDiagram-v2" | "stateDiagram" if rest.is_empty() => {
            let chart = state::read(n, &lines)?;
            Box::new(move |wrap| layout::place(&chart, &Words { measure, wrap }))
        }
        "sequenceDiagram" if rest.is_empty() => {
            let talk = sequence::read(&lines)?;
            Box::new(move |wrap| sequence::place(&talk, &Words { measure, wrap }))
        }
        _ => return wrong(n, format!("\"{kind}\" is not a kind that is drawn: flowchart, sequence and state diagrams are")),
    };
    let mut best = place(200.0);
    for wrap in [165.0, 135.0, 110.0] {
        if best.size.0 <= width {
            break;
        }
        let next = place(wrap);
        // Words in more lines are worse to read, so only for a picture that is clearly narrower.
        if next.size.0 < best.size.0 * 0.97 {
            best = next;
        }
    }
    best.left_out.extend(set);
    best.left_out.sort_by_key(|e| e.line);
    Ok(best)
}

/// Takes the settings away that stand above a diagram, between two lines of `---` or in `%%{ }%%`:
/// they are for the colours and the layout of Mermaid's own pictures.
fn settings(lines: &mut Vec<(usize, &str)>) -> Vec<Error> {
    let mut out = Vec::new();
    while let Some(&(line, first)) = lines.first() {
        let end = match first {
            "---" => lines[1..].iter().position(|l| l.1 == "---").map(|i| i + 1),
            l if l.starts_with("%%{") => lines.iter().position(|l| l.1.ends_with("}%%")),
            _ => break,
        };
        let Some(end) = end else { break };
        let title = lines[..end].iter().find(|l| first == "---" && l.1.starts_with("title:"));
        out.push(title.map_or(Error { line, text: "the settings above the diagram are left out".into() }, |t| Error { line: t.0, text: format!("the {} is left out", t.1) }));
        lines.drain(..=end);
    }
    out
}

/// The words of a label in its lines, and how large they are together.
#[derive(Clone, Default)]
pub(crate) struct Label {
    lines: Vec<(String, f64, Face)>,
    pub w: f64,
    pub h: f64,
    line: f64,
}

pub(crate) struct Words<'a> {
    measure: Measure<'a>,
    wrap: f64,
}

impl Words<'_> {
    pub fn label(&self, text: &str) -> Label {
        if text.is_empty() {
            return Label::default();
        }
        let mut lines = Vec::new();
        for part in text.split('\n') {
            let face = if part.starts_with(BOLD) { Face::Bold } else if part.starts_with(ITALIC) { Face::Italic } else { Face::Plain };
            // The sign of a list stays with its first word, and one between two words with the first of them.
            let mut part = part.trim_start_matches([BOLD, ITALIC]).trim_start().replace("• ", "•\u{a0}");
            for sign in ["·", "/", "+", "&"] {
                part = part.replace(&format!(" {sign} "), &format!("\u{a0}{sign} "));
            }
            let words: Vec<&str> = part.split([' ', '\t']).filter(|w| !w.is_empty()).collect();
            let mut now = self.fill(&words, self.wrap, face);
            // As narrow as it gets without one more line, so that no word is left alone.
            let (count, mut w) = (now.len(), self.wrap);
            while count > 1 && w > self.wrap / 2.0 {
                w -= 6.0;
                let next = self.fill(&words, w, face);
                if next.len() > count || next.iter().any(|l| l.1 > w) {
                    break;
                }
                now = next;
            }
            if now.is_empty() {
                now.push((String::new(), 0.0, face));
            }
            lines.extend(now);
        }
        let line = (self.measure)("Mg", Face::Plain).1 * 1.05;
        Label { w: lines.iter().map(|l| l.1).fold(0.0, f64::max), h: line * lines.len() as f64, line, lines }
    }

    fn fill(&self, words: &[&str], width: f64, face: Face) -> Vec<(String, f64, Face)> {
        let mut lines: Vec<(String, f64, Face)> = Vec::new();
        for w in words {
            if let Some(last) = lines.last_mut() {
                let more = format!("{} {w}", last.0);
                let wide = (self.measure)(&more, face).0;
                if wide <= width {
                    *last = (more, wide, face);
                    continue;
                }
            }
            lines.push((w.to_string(), (self.measure)(w, face).0, face));
        }
        lines
    }
}

impl Label {
    /// Its lines, one under the other, with the middle of all of them at a point.
    pub fn put(&self, middle: Point, role: Role, out: &mut Vec<Shape>) {
        let top = middle.1 - self.h / 2.0;
        for (i, (text, _, face)) in self.lines.iter().enumerate().filter(|l| !l.1.0.is_empty()) {
            out.push(Shape::Text { middle: (middle.0, top + self.line * (i as f64 + 0.5)), text: text.clone(), face: *face, role });
        }
    }
}

/// What a line starts with that is all bold or italic. No source has these letters.
const BOLD: char = '\u{2}';
const ITALIC: char = '\u{3}';

/// The words between marks, as they are to be read: `<br/>` is a new line, `<b>` and `<i>` hold for
/// whole lines and are left out inside of one, and other marks are an error.
pub(crate) fn plain(text: &str, line: usize, left_out: &mut Vec<Error>) -> Result<String, Error> {
    let mut bare = |mark: &str| left_out.push(Error { line, text: format!("\"{mark}\" inside of a line is left out, its words are plain") });
    let strong;
    let mut open = 0;
    let mut out = String::new();
    let mut face: Option<(char, &str)> = None;
    let mut rest = text.trim();
    if let Some(r) = rest.strip_prefix('`') {
        let r = r.strip_suffix('`').unwrap_or("*");
        let marks = r.matches("**").count();
        strong = r.replace("**", "");
        let r = if marks > 0 && marks % 2 == 0 { bare("**"); &strong } else { r };
        if r.contains(['*', '`']) || r.split_whitespace().any(|w| w.starts_with('_')) {
            return wrong(line, "Markdown in a label is not drawn if something in it is italic, code or a list with *");
        }
        rest = r.trim();
    }
    while let Some(i) = rest.find(['<', '&', '#']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let known = [("<br/>", "\n"), ("<br>", "\n"), ("<br />", "\n"), ("&amp;", "&"), ("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&nbsp;", "\u{a0}"), ("#quot;", "\""), ("#amp;", "&"), ("#lt;", "<"), ("#gt;", ">"), ("<small>", ""), ("</small>", "")];
        if let Some((k, v)) = known.iter().find(|k| rest.starts_with(k.0)) {
            out.push_str(v);
            out.extend(face.filter(|_| *v == "\n").map(|f| f.0));
            rest = &rest[k.len()..];
            continue;
        }
        // A letter by its number: `#40;`, or as in HTML, where the `;` may be missing.
        let html = rest.strip_prefix("&#");
        let number = html.or(rest.strip_prefix('#')).unwrap_or("");
        let (digits, after) = number.split_at(number.find(|c: char| !c.is_ascii_digit()).unwrap_or(number.len()));
        let letter = digits.parse().ok().and_then(char::from_u32).filter(|c| *c >= ' ' && (html.is_some() || after.starts_with(';')));
        if let Some(c) = letter {
            out.push(c);
            rest = after.strip_prefix(';').unwrap_or(after);
            continue;
        }
        let marks = [("<b>", "</b>", BOLD), ("<strong>", "</strong>", BOLD), ("<i>", "</i>", ITALIC), ("<em>", "</em>", ITALIC)];
        let starts = out.rsplit('\n').next().is_some_and(|l| l.trim().is_empty());
        if let Some((open, close, mark)) = marks.iter().find(|m| rest.starts_with(m.0)).filter(|_| starts && face.is_none()) {
            face = Some((*mark, close));
            // It has to be the first letter of its line.
            out.truncate(out.trim_end_matches(' ').len());
            out.push(*mark);
            rest = &rest[open.len()..];
            continue;
        }
        if let Some(r) = face.and_then(|f| rest.strip_prefix(f.1)).filter(|r| r.trim_start().is_empty() || r.trim_start().starts_with("<br")) {
            (face, rest) = (None, r);
            continue;
        }
        // Inside of a line they only say how words look, so the words stay, and the whole line is plain.
        let inside = ["<b>", "</b>", "<strong>", "</strong>", "<i>", "</i>", "<em>", "</em>", "<u>", "</u>"];
        if let Some(mark) = inside.iter().find(|m| rest.starts_with(**m)) {
            if face.is_some_and(|f| f.1 == *mark) {
                let from = out.rfind('\n').map_or(0, |i| i + 1);
                let line = out.split_off(from);
                out.push_str(line.trim_start_matches([BOLD, ITALIC]));
                face = None;
            }
            // Said once for the two marks of a pair.
            if mark.starts_with("</") && open > 0 { open -= 1 } else { bare(mark) }
            open += !mark.starts_with("</") as usize;
            rest = &rest[mark.len()..];
            continue;
        }
        let word = rest[1..].find(|c: char| !c.is_alphanumeric() && c != '/').map_or(rest, |n| &rest[..n + 1 + rest[n + 1..].starts_with(['>', ';']) as usize]);
        let tag = word.starts_with('<') && word[1..].starts_with(|c: char| c.is_alphabetic() || c == '/');
        // `<the name>` is words and no tag, which has no space in it, or a `=` or a `/` too.
        let words = rest[word.len()..].starts_with(' ') && rest.find('>').is_some_and(|e| !rest[..e].contains(['=', '/']));
        if tag && !words || word.len() > 2 && word.ends_with(';') {
            return wrong(line, format!("\"{word}\" here in a label is not drawn: <br/> is, and <b> and <i> round whole lines"));
        }
        out.push_str(&rest[..1]);
        rest = &rest[1..];
    }
    if let Some((_, close)) = face {
        return wrong(line, format!("the label has no \"{close}\""));
    }
    out.push_str(rest);
    Ok(out)
}

/// The filled head of an arrow that ends at `tip`, coming from the direction `(dx, dy)` of length 1.
pub(crate) fn head(tip: Point, (dx, dy): Point) -> Shape {
    let (x, y) = (tip.0 - dx * HEAD, tip.1 - dy * HEAD);
    let half = HEAD * 0.42;
    Shape::Polygon { points: vec![tip, (x - dy * half, y + dx * half), (x + dy * half, y - dx * half)], role: Role::Edge }
}

pub(crate) const HEAD: f64 = 8.0;

/// Places as near to the wanted ones as can be, in their order and with `room` between each and the
/// next. Each is a wanted place and how much it matters. Neighbours that would come too near form a
/// block, which goes to the mean of what its members want (pool adjacent violators).
pub(crate) fn spread(want: &[Point], room: &[f64]) -> Vec<f64> {
    let mut before = vec![0.0; want.len()];
    for i in 1..want.len() {
        before[i] = before[i - 1] + room[i - 1];
    }
    // Sum of weight * place, sum of weights, and how many.
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for (i, &(x, weight)) in want.iter().enumerate() {
        let mut b = (weight * (x - before[i]), weight, 1);
        while let Some(l) = blocks.last().filter(|l| l.0 / l.1 > b.0 / b.1) {
            b = (b.0 + l.0, b.1 + l.1, b.2 + l.2);
            blocks.pop();
        }
        blocks.push(b);
    }
    let all = blocks.iter().flat_map(|b| std::iter::repeat_n(b.0 / b.1, b.2));
    all.zip(before).map(|(x, b)| x + b).collect()
}
