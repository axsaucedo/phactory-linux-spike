// Reads a flowchart: boxes, arrows and groups.
use crate::{Error, Look, Stroke, look, plain, styles, unended, wrong};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Box,
    Round,
    /// `([ ])`, with round ends.
    Stadium,
    /// `[( )]`, as a database is drawn.
    Cylinder,
    Diamond,
    /// Where a state diagram starts, and where it ends.
    Start,
    End,
    /// On a state, as written: `note right of a`.
    Note,
    Group,
}

pub struct Node {
    pub id: String,
    pub text: String,
    pub kind: Kind,
    /// The group it is in.
    pub parent: Option<usize>,
    /// The way a group asks for: to the right, or down.
    pub right: Option<bool>,
    pub look: Look,
}

pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub text: String,
    pub stroke: Stroke,
    /// At the box it is from, and at the one it is to.
    pub heads: [bool; 2],
    /// False for `~~~`, which only places its boxes.
    pub seen: bool,
    pub look: Look,
    /// How many layers more than one it goes over: `--->` is 1.
    pub long: usize,
    pub line: usize,
}

#[derive(Default)]
pub struct Chart {
    /// It runs to the right, not down.
    pub right: bool,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// From `a:::name`: the line, the box and the class.
    classed: Vec<(usize, usize, String)>,
    pub left_out: Vec<Error>,
}

impl Chart {
    /// The child of the group `of` that a node is or is in. None if it is outside.
    pub fn child(&self, of: Option<usize>, mut node: usize) -> Option<usize> {
        while self.nodes[node].parent != of {
            node = self.nodes[node].parent?;
        }
        Some(node)
    }

    /// What holds for every chart, looked at when all of it is read.
    pub fn checked(self, n: usize) -> Result<Chart, Error> {
        for e in &self.edges {
            let inside = |a: usize, b: usize| self.nodes[a].kind == Kind::Group && self.child(Some(a), b).is_some();
            if e.from == e.to || inside(e.from, e.to) || inside(e.to, e.from) {
                return wrong(e.line, "an arrow from a box to itself, or to a box in it, is not drawn");
            }
        }
        if self.nodes.is_empty() {
            return wrong(n, "the diagram is empty");
        }
        Ok(self)
    }
}

pub fn to_right(way: &str, n: usize) -> Result<bool, Error> {
    match way.trim().trim_end_matches(';') {
        "TD" | "TB" | "" => Ok(false),
        "LR" => Ok(true),
        w => wrong(n, format!("the direction \"{w}\" is not drawn: TD, TB and LR are")),
    }
}

pub fn read((n, way): (usize, &str), lines: &[(usize, &str)]) -> Result<Chart, Error> {
    let mut c = Chart { right: to_right(way, n)?, ..Default::default() };
    // The groups that are open, each with its line.
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut looks = Vec::new();
    for &(n, l) in lines {
        let l = unended(l);
        match l.split_whitespace().next().unwrap_or("") {
            "end" if l == "end" => {
                if open.pop().is_none() {
                    return wrong(n, "\"end\" without a subgraph");
                }
            }
            "subgraph" => {
                let rest = l["subgraph".len()..].trim();
                let (id, title) = match rest.split_once('[') {
                    Some((id, t)) => match t.strip_suffix(']') {
                        Some(t) => (id.trim(), label(t, n, &mut c.left_out)?),
                        None => return wrong(n, "the title of the subgraph has no \"]\""),
                    },
                    None if rest.contains(['(', '{', '|']) && !rest.starts_with('"') => return wrong(n, format!("the title \"{rest}\" of the subgraph needs quotes")),
                    None => (rest.trim_matches('"'), label(rest, n, &mut c.left_out)?),
                };
                let parent = open.last().map(|o| o.0);
                let g = c.node(id, parent);
                if c.nodes[g].kind == Kind::Group || Some(g) == parent || c.nodes[g].parent != parent {
                    return wrong(n, format!("the subgraph \"{id}\" is there twice"));
                }
                (c.nodes[g].kind, c.nodes[g].text) = (Kind::Group, title);
                open.push((g, n));
            }
            _ if styles(l) => match look::parts(l).filter(|p| p.0 != "click") {
                Some(p) => looks.push((n, p)),
                None => c.left_out.push(Error { line: n, text: format!("\"{l}\" is left out") }),
            },
            "direction" if !open.is_empty() => c.nodes[open[open.len() - 1].0].right = Some(to_right(&l["direction".len()..], n)?),
            w @ ("click" | "direction" | "classDef" | "class" | "style" | "linkStyle") => return wrong(n, format!("\"{w}\" is not read here")),
            _ => c.chain(l, n, open.last().map(|o| o.0))?,
        }
    }
    if let Some((_, n)) = open.last() {
        return wrong(*n, "this subgraph has no \"end\"");
    }
    c.paint(&looks)?;
    c.checked(n)
}

/// The words of a label, in quotes or without. Mermaid refuses brackets outside of quotes. Here they are
/// read if it is sure where the label ends: each has its pair, and no arrow is in it that it may have swallowed.
fn label(t: &str, n: usize, left_out: &mut Vec<Error>) -> Result<String, Error> {
    let t = t.trim();
    if let Some(q) = t.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        return plain(q, n, left_out);
    }
    let mut open = Vec::new();
    let pairs = t.chars().all(|c| match c {
        '(' | '[' | '{' => { open.push(c); true }
        ')' => open.pop() == Some('('),
        ']' => open.pop() == Some('['),
        '}' => open.pop() == Some('{'),
        _ => c != '"',
    });
    if pairs && open.is_empty() && t.contains(['(', '[', '{', '|']) && !["--", "==", "-.", "~~"].iter().any(|a| t.contains(a)) {
        left_out.push(Error { line: n, text: format!("the missing quotes round \"{t}\" are passed over") });
        return plain(t, n, left_out);
    }
    match t.find(['(', ')', '[', ']', '{', '}', '"', '|']) {
        Some(i) => wrong(n, format!("\"{}\" in the label \"{t}\" needs quotes round the label", &t[i..i + 1])),
        None => plain(t, n, left_out),
    }
}

impl Chart {
    /// The node of this name, made if it is new. It belongs to the innermost group that names it.
    pub fn node(&mut self, id: &str, group: Option<usize>) -> usize {
        let i = self.nodes.iter().position(|n| n.id == id).unwrap_or_else(|| {
            self.nodes.push(Node { id: id.into(), text: id.into(), kind: Kind::Box, parent: group, right: None, look: Look::default() });
            self.nodes.len() - 1
        });
        // Not a group into itself or its own part.
        if group.is_some_and(|g| self.child(self.nodes[i].parent, g).is_some_and(|c| c != i)) {
            self.nodes[i].parent = group;
        }
        i
    }

    /// The colours, when all boxes and arrows are known. A `style` is over a `class`.
    fn paint(&mut self, looks: &[(usize, look::Parts)]) -> Result<(), Error> {
        let mut classes = Vec::new();
        for (n, (_, names, css)) in looks.iter().filter(|l| l.1.0 == "classDef") {
            let look = Look::read(css, *n, &mut self.left_out);
            classes.extend(names.iter().map(|name| (*name, look)));
        }
        for (n, node, name) in std::mem::take(&mut self.classed) {
            match classes.iter().rfind(|c| c.0 == name) {
                Some(c) => self.nodes[node].look = c.1.over(self.nodes[node].look),
                None => self.left_out.push(Error { line: n, text: format!("\":::{name}\" is left out, there is no such classDef") }),
            }
        }
        for word in ["class", "style", "linkStyle"] {
            for (n, (_, names, css)) in looks.iter().filter(|l| l.1.0 == word) {
                let look = match classes.iter().rfind(|c| c.0 == *css) {
                    _ if word != "class" => Look::read(css, *n, &mut self.left_out),
                    Some(c) => c.1,
                    None => {
                        self.left_out.push(Error { line: *n, text: format!("\"class {} {css}\" is left out, there is no such classDef", names.join(",")) });
                        continue;
                    }
                };
                for name in names {
                    let to = if word == "linkStyle" {
                        name.parse().ok().and_then(|i: usize| self.edges.get_mut(i)).map(|e| &mut e.look)
                    } else {
                        self.nodes.iter_mut().find(|n| n.id == *name).map(|n| &mut n.look)
                    };
                    let Some(to) = to else {
                        self.left_out.push(Error { line: *n, text: format!("\"{word} {name} {css}\" is left out, \"{name}\" is not there") });
                        continue;
                    };
                    *to = look.over(*to);
                }
            }
        }
        self.nodes.iter_mut().for_each(|n| n.look = n.look.on_dark());
        self.edges.iter_mut().for_each(|e| e.look = e.look.on_dark());
        Ok(())
    }

    /// A line with one node or more, and arrows between them.
    fn chain(&mut self, l: &str, n: usize, group: Option<usize>) -> Result<(), Error> {
        let (mut from, mut rest) = self.several(l, n, group)?;
        while !rest.is_empty() {
            let (long, r) = longer(rest);
            let (text, stroke, heads, r) = arrow(r, n, &mut self.left_out)?;
            let (to, r) = self.several(r, n, group)?;
            for (from, to) in from.iter().flat_map(|f| to.iter().map(|t| (*f, *t))) {
                self.edges.push(Edge { from, to, text: text.clone(), stroke, heads: heads.unwrap_or_default(), seen: heads.is_some(), look: Look::default(), long, line: n });
            }
            (from, rest) = (to, r);
        }
        Ok(())
    }

    /// One node, or more with `&` between them, each with its class.
    fn several<'a>(&mut self, mut l: &'a str, n: usize, group: Option<usize>) -> Result<(Vec<usize>, &'a str), Error> {
        let mut all = Vec::new();
        loop {
            let (i, mut rest) = self.boxed(l, n, group)?;
            all.push(i);
            if let Some(r) = rest.strip_prefix(":::") {
                let (class, r) = r.split_at(name(r));
                self.classed.push((n, i, class.into()));
                rest = r.trim_start();
            }
            let Some(r) = rest.strip_prefix('&') else { return Ok((all, rest)) };
            l = r;
        }
    }

    /// A node with its label, if it has one here, and what follows it.
    fn boxed<'a>(&mut self, l: &'a str, n: usize, group: Option<usize>) -> Result<(usize, &'a str), Error> {
        let l = l.trim_start();
        let end = name(l);
        if end == 0 {
            let word = l.split_whitespace().next().unwrap_or("the end of the line");
            return wrong(n, format!("a box is expected and not \"{word}\""));
        }
        let (id, rest) = l.split_at(end);
        let i = self.node(id, group);
        let kinds = [("([", "])", Kind::Stadium), ("[(", ")]", Kind::Cylinder), ("[", "]", Kind::Box), ("(", ")", Kind::Round), ("{", "}", Kind::Diamond)];
        for (open, close, kind) in kinds {
            let Some(r) = rest.strip_prefix(open) else { continue };
            if let Some(c) = r.chars().next().filter(|c| "[({/\\".contains(*c)) {
                return wrong(n, format!("the box \"{open}{c}\" of \"{id}\" is not drawn: [ ], ( ), ([ ]), [( )] and {{ }} are"));
            }
            // In quotes the closing bracket is a letter like others.
            let from = r.strip_prefix('"').map_or(0, |q| q.find('"').map_or(r.len(), |i| i + 2));
            let Some(to) = r[from..].find(close).map(|t| t + from) else {
                return wrong(n, format!("the label of \"{id}\" has no \"{close}\""));
            };
            if self.nodes[i].kind == Kind::Group {
                if label(&r[..to], n, &mut self.left_out)? == self.nodes[i].text {
                    return Ok((i, r[to + close.len()..].trim_start()));
                }
                return wrong(n, format!("\"{id}\" is a subgraph and has a label there"));
            }
            (self.nodes[i].text, self.nodes[i].kind) = (label(&r[..to], n, &mut self.left_out)?, kind);
            return Ok((i, r[to + close.len()..].trim_start()));
        }
        Ok((i, rest.trim_start()))
    }
}

/// How long the name is that a text starts with.
pub fn name(l: &str) -> usize {
    let mut end = 0;
    for (i, c) in l.char_indices() {
        // These are part of a name only before a letter, so that `a-->b` has two names.
        let joins = matches!(c, '-' | '.' | ':') && i > 0 && l[i + 1..].starts_with(|c: char| c.is_alphanumeric());
        if !(c.is_alphanumeric() || c == '_' || joins) {
            break;
        }
        end = i + c.len_utf8();
    }
    end
}

/// How much longer than the shortest one an arrow such as `---->` or `====` is, and the shortest one.
fn longer(l: &str) -> (usize, &str) {
    let sign = l.trim_start_matches('<').chars().next().filter(|c| "-=".contains(*c)).unwrap_or(' ');
    let same = l.len() - l.trim_start_matches(sign).len();
    let more = same.saturating_sub(if l[same..].starts_with('>') { 2 } else { 3 });
    (more, &l[more..])
}

type Arrow<'a> = (String, Stroke, Option<[bool; 2]>, &'a str);

/// The label of an arrow, its line, its heads or None if it is not to be seen, and what follows it.
fn arrow<'a>(l: &'a str, n: usize, left_out: &mut Vec<Error>) -> Result<Arrow<'a>, Error> {
    let no = || format!("\"{}\" is not an arrow that is drawn: -->, ---, -.->, -.-, ==>, ===, <--> and ~~~ are", l.split_whitespace().next().unwrap_or(l));
    if let Some(r) = l.strip_prefix("~~~").filter(|r| !r.starts_with('~')) {
        return Ok((String::new(), Stroke::Solid, None, r));
    }
    // `<` before an arrow with a head gives it one at its start too.
    let (both, l) = l.strip_prefix('<').map_or((false, l), |r| (true, r));
    // Each way to write a line: its two whole forms, and how one with words in it starts and ends.
    let all = [("-->", "---", "--", Stroke::Solid), ("-.->", "-.-", "-.", Stroke::Dashed), ("==>", "===", "==", Stroke::Thick)];
    for (with, without, start, stroke) in all {
        for (whole, head) in [(with, true), (without, false)].into_iter().filter(|w| w.1 || !both) {
            let Some(r) = l.strip_prefix(whole) else { continue };
            // `---o` is one with a circle, whatever comes after it.
            if r.starts_with(['-', '=', '.', '>']) || !head && r.starts_with(['o', 'x']) {
                return wrong(n, no());
            }
            let r = r.trim_start();
            let Some(r) = r.strip_prefix('|') else { return Ok((String::new(), stroke, Some([both, head]), r)) };
            let Some((t, r)) = r.split_once('|') else { return wrong(n, "the label of the arrow has no second \"|\"") };
            return Ok((label(t, n, left_out)?, stroke, Some([both, head]), r));
        }
        let Some(r) = l.strip_prefix(start).filter(|r| r.starts_with([' ', '"'])) else { continue };
        let ends = if stroke == Stroke::Dashed { [(".->", true), (".-", false)] } else { [(with, true), (without, false)] };
        let Some((at, end, head)) = ends.iter().filter_map(|e| r.find(e.0).map(|i| (i, e.0, e.1))).min_by_key(|e| e.0) else {
            return wrong(n, format!("the arrow \"{start}\" with words in it has no end, such as \"{}\"", ends[0].0));
        };
        if both && !head {
            return wrong(n, no());
        }
        return Ok((label(&r[..at], n, left_out)?, stroke, Some([both, head]), &r[at + end.len()..]));
    }
    wrong(n, no())
}
