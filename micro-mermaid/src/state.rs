// Reads a state diagram as a chart: its states are round boxes, and `[*]` is a dot where it starts
// and a ring where it ends. A note hangs on its state by a dashed line, under it and not beside it.
// States in states and forks are errors, and styling is left out.
use crate::flow::{Chart, Edge, Kind, name, to_right};
use crate::{Error, Look, Stroke, plain, styles, unended, wrong};

pub fn read(n: usize, lines: &[(usize, &str)]) -> Result<Chart, Error> {
    let mut c = Chart::default();
    let mut lines = lines.iter();
    while let Some(&(n, l)) = lines.next() {
        let l = unended(l);
        if styles(l) {
            c.left_out.push(Error { line: n, text: format!("\"{l}\" is left out") });
            continue;
        }
        // `a:::name` is a class, which stands before the `:` that words follow.
        let mut bare = l.to_string();
        while let Some(i) = bare.find(':').filter(|i| bare[*i..].starts_with(":::")) {
            let end = i + 3 + name(&bare[i + 3..]);
            if end == i + 3 {
                return wrong(n, "\":::\" needs the name of a class");
            }
            c.left_out.push(Error { line: n, text: format!("\"{}\" is left out", &bare[i..end]) });
            bare.replace_range(i..end, "");
        }
        let l = bare.as_str();
        if let Some(who) = l.strip_prefix("note right of ").or(l.strip_prefix("note left of ")) {
            let (who, text) = match who.split_once(':') {
                Some((who, text)) => (who, text.to_string()),
                None => {
                    let mut text = Vec::new();
                    loop {
                        match lines.next() {
                            Some((_, "end note")) => break,
                            Some((_, l)) => text.push(*l),
                            None => return wrong(n, "this note has no \"end note\""),
                        }
                    }
                    (who, text.join("\n"))
                }
            };
            let (from, to) = (state(&mut c, who, Kind::Round, n)?, c.node(&format!("note {n}"), None));
            (c.nodes[to].kind, c.nodes[to].text) = (Kind::Note, plain(&text, n, &mut c.left_out)?);
            c.edges.push(Edge { from, to, text: String::new(), stroke: Stroke::Dashed, heads: [false; 2], seen: true, look: Look::default(), long: 0, line: n });
            continue;
        }
        let (what, text) = l.split_once(':').unwrap_or((l, ""));
        if let Some((from, to)) = what.split_once("-->") {
            let (from, to) = (state(&mut c, from, Kind::Start, n)?, state(&mut c, to, Kind::End, n)?);
            let text = words(text, n, &mut c.left_out)?;
            c.edges.push(Edge { from, to, text, stroke: Stroke::Solid, heads: [false, true], seen: true, look: Look::default(), long: 0, line: n });
        } else if let Some(way) = l.strip_prefix("direction ") {
            c.right = to_right(way, n)?;
        } else {
            let named = l.strip_prefix("state \"").and_then(|r| r.split_once("\" as "));
            let (text, id) = named.unwrap_or((text, what.strip_prefix("state ").unwrap_or(what)));
            let i = state(&mut c, id, Kind::Round, n)?;
            if !text.is_empty() {
                let text = words(text, n, &mut c.left_out)?;
                // More words of one state stand under those that it has.
                c.nodes[i].text = if c.nodes[i].text == c.nodes[i].id { text } else { format!("{}\n{text}", c.nodes[i].text) };
            }
        }
    }
    c.checked(n)
}

/// The words after a `:`. For Mermaid a `;` ends them, and an arrow after it is one more.
fn words(text: &str, n: usize, left_out: &mut Vec<Error>) -> Result<String, Error> {
    let text = plain(text, n, left_out)?;
    let more = text.split_once(';').is_some_and(|t| t.1.contains("-->"));
    if more { wrong(n, "an arrow after a \";\" is not read: each needs a line of its own") } else { Ok(text) }
}

/// The state of this name. `[*]` is not the same one where it starts and where it ends.
fn state(c: &mut Chart, id: &str, dot: Kind, n: usize) -> Result<usize, Error> {
    let id = id.trim();
    if id == "[*]" && dot != Kind::Round {
        let i = c.node(if dot == Kind::Start { "[*] start" } else { "[*] end" }, None);
        (c.nodes[i].kind, c.nodes[i].text) = (dot, String::new());
        return Ok(i);
    }
    if !id.contains(char::is_alphanumeric) || id.contains(|c: char| !c.is_alphanumeric() && !"_-.".contains(c)) {
        return wrong(n, format!("\"{id}\" is not a state that is drawn: a --> b: words, state \"words\" as a, a: words and [*] are"));
    }
    let i = c.node(id, None);
    c.nodes[i].kind = Kind::Round;
    Ok(i)
}
