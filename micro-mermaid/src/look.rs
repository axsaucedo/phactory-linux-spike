// The colours that a flowchart asks for with `classDef`, `class`, `style` and `linkStyle`, as they
// read on a dark page.
use crate::Error;

pub type Rgb = (u8, u8, u8);

/// What the author asked for, over the colours of the page. What is None is as it always is.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Look {
    pub fill: Option<Rgb>,
    pub line: Option<Rgb>,
    pub words: Option<Rgb>,
    pub dashed: bool,
    /// A line of 2 pixels or more.
    pub wide: bool,
}

impl Look {
    /// Read `fill:#eee,stroke:#bbb`. What is not known is an entry in `left_out`.
    pub fn read(text: &str, line: usize, left_out: &mut Vec<Error>) -> Look {
        let mut look = Look::default();
        // A piece with no `:` goes on the one before it, as in `fill:rgb(1,2,3)`.
        let mut pieces: Vec<String> = Vec::new();
        for p in text.split(',') {
            match pieces.last_mut().filter(|_| !p.contains(':')) {
                Some(last) => *last += &format!(",{p}"),
                None => pieces.push(p.into()),
            }
        }
        for p in &pieces {
            let (k, v) = p.split_once(':').unwrap_or((p, ""));
            let (k, v) = (k.trim(), v.trim());
            let known = match k {
                "fill" => { look.fill = colour(v); look.fill.is_some() }
                "stroke" => { look.line = colour(v); look.line.is_some() }
                "color" => { look.words = colour(v); look.words.is_some() }
                "stroke-dasharray" => { look.dashed = v != "0"; true }
                "stroke-width" => v.trim_end_matches("px").parse().map(|w: f64| look.wide = w >= 2.0).is_ok(),
                _ => false,
            };
            if !known {
                left_out.push(Error { line, text: format!("\"{}\" is left out", p.trim()) });
            }
        }
        look
    }

    pub fn over(self, below: Look) -> Look {
        Look { fill: self.fill.or(below.fill), line: self.line.or(below.line), words: self.words.or(below.words), dashed: self.dashed || below.dashed, wide: self.wide || below.wide }
    }

    /// Colours are chosen for a white page. So what is pale there, and stands back, is made dark here,
    /// and dark lines and words are made light. A fill that is dark already stays, with its words.
    pub fn on_dark(self) -> Look {
        let bright = |c: Rgb| 0.3 * c.0 as f64 + 0.6 * c.1 as f64 + 0.1 * c.2 as f64;
        let turned = |c: Rgb, low: f64, high: f64| light(c, (1.0 - lightness(c)).clamp(low, high));
        let kept = self.fill.is_some_and(|f| bright(f) < 160.0);
        // The words of the page are light, and would not be read on a fill that is not dark enough.
        let words = self.words.or(self.fill.filter(|f| kept && bright(*f) > 120.0).map(|_| (0, 0, 0)));
        Look {
            fill: self.fill.map(|f| if kept { f } else { turned(f, 0.05, 0.25) }),
            line: self.line.map(|l| turned(l, 0.36, 0.8)),
            words: words.map(|w| if kept { w } else { turned(w, 0.48, 1.0) }),
            ..self
        }
    }
}

fn lightness(c: Rgb) -> f64 {
    (c.0.max(c.1).max(c.2) as f64 + c.0.min(c.1).min(c.2) as f64) / 510.0
}

/// The same colour as light as this: mixed with black or with white.
fn light(c: Rgb, to: f64) -> Rgb {
    let from = lightness(c);
    let mix = |v: u8| if to <= from { v as f64 * to / from.max(0.001) } else { 255.0 - (255.0 - v as f64) * (1.0 - to) / (1.0 - from) };
    (mix(c.0).round() as u8, mix(c.1).round() as u8, mix(c.2).round() as u8)
}

/// `#rgb` or `#rrggbb`, or one of the names that people use.
fn colour(text: &str) -> Option<Rgb> {
    let names = [
        ("white", (255, 255, 255)), ("black", (0, 0, 0)), ("gray", (128, 128, 128)), ("grey", (128, 128, 128)), ("red", (255, 0, 0)), ("green", (0, 128, 0)),
        ("blue", (0, 0, 255)), ("yellow", (255, 255, 0)), ("orange", (255, 165, 0)), ("purple", (128, 0, 128)), ("pink", (255, 192, 203)),
    ];
    if let Some(n) = names.iter().find(|n| n.0 == text) {
        return Some(n.1);
    }
    let hex = text.strip_prefix('#').filter(|h| h.is_ascii())?;
    let part = |i: usize| if hex.len() == 3 { u8::from_str_radix(&hex[i..i + 1], 16).map(|v| v * 17) } else { u8::from_str_radix(&hex[2 * i..2 * i + 2], 16) };
    if hex.len() != 3 && hex.len() != 6 {
        return None;
    }
    Some((part(0).ok()?, part(1).ok()?, part(2).ok()?))
}

/// The word, whom it is for and the rest, of `class a,b dim`. None if one is missing.
pub type Parts<'a> = (&'a str, Vec<&'a str>, &'a str);

pub fn parts(l: &str) -> Option<Parts<'_>> {
    let mut words = l.splitn(3, char::is_whitespace);
    Some((words.next()?, words.next()?.split(',').collect(), words.next()?.trim()))
}
