// What a view/src/mermaid.rs would be: merman reads the block and places its parts, and this
// draws them. Included into the viewer's `md` module, so its fonts, lines and map are used.
use merman::draw_list::*;
use merman::svg::{LayoutAdaptation, LayoutOptions, LineTextMetrics, TextStyle};
use merman::theme::{Appearance, ThemeCompiler, ThemeSelection};
use merman::{DrawList, DrawListRequest, MermaidConfig, OperationControl, Renderer};

/// The colours of the page, in merman's words for them.
const LOOK: &str = r##"{
  "schema_version": 2, "extends": "studio",
  "typography": { "base_size_px": 14, "title_weight": 600, "label_weight": 400 },
  "form": { "radius": 8, "container_radius": 9, "stroke_width": 1, "connector_width": 1.25, "elevation": "flat", "marker_style": "filled" },
  "appearances": { "dark": {
    "seed": { "canvas": "#0B0912", "surface": "#1B1530", "ink": "#DCD9E6", "accent": "#B070FF", "callout": "#2A2340" },
    "roles": { "surface.node": "#1B1530", "surface.container": "#100D1B", "surface.callout": "#2A2340", "stroke.border": "#6B5C96",
      "stroke.connector": "#8F8AA3", "text.primary": "#DCD9E6", "text.muted": "#B7B2C8", "text.title": "#FFFFFF", "text.callout": "#DCD9E6" }
  } }
}"##;

thread_local! {
    // Measures a label with the very code that draws it.
    static RULER: std::cell::RefCell<Option<Md>> = const { std::cell::RefCell::new(None) };
}

pub struct Diagrams {
    merman: Renderer,
    request: DrawListRequest,
}

#[derive(Debug)]
pub struct Wrong {
    /// Of the block, from 1.
    pub line: Option<usize>,
    pub text: String,
    pub kind: Option<String>,
    pub code: String,
}

impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "code {:?}, kind {:?}, line {:?}: {}", self.code, self.kind, self.line, self.text)
    }
}

impl Diagrams {
    pub fn new(u: f64) -> Diagrams {
        let look = ThemeCompiler::new().compile_json(LOOK.as_bytes(), Some(Appearance::Dark)).expect("our own colours");
        let measure = move |text: &str, st: &TextStyle| {
            RULER.with_borrow_mut(|r| {
                let r = r.get_or_insert_with(|| Md::new("", Path::new("."), 100, u, Theme { lead: [INK; 3] }).unwrap());
                let bold = st.font_weight.as_deref().is_some_and(|w| w == "bold" || w.parse::<u32>().is_ok_and(|w| w >= 600));
                let l = r.lines(&vec![(text.into(), Style { bold, ..Default::default() })], st.font_size * u, INK, 1e6, false).into_iter().next()?;
                Some(LineTextMetrics::new(l.xs.last().unwrap_or(&0.0) / u, l.up / u, l.down / u).with_line_height(st.font_size * 1.4))
            })
        };
        struct Ruler<F>(F);
        impl<F: Fn(&str, &TextStyle) -> Option<LineTextMetrics> + Send + Sync> merman::svg::LineTextMeasurer for Ruler<F> {
            fn measure_line(&self, text: &str, st: &TextStyle) -> Option<LineTextMetrics> {
                (self.0)(text, st)
            }
        }
        // The list of shapes exists only for this look and for plain labels, and merman's own
        // settings are others: without these lines it refuses flowcharts, sequences and classes.
        // 200 is how wide Mermaid itself lets a label be. merman's own is narrower, and a label that
        // it then breaks at a hyphen it refuses to give as text.
        let settings = serde_json::json!({ "look": "classic", "theme": "default", "htmlLabels": false, "flowchart": { "htmlLabels": false, "curve": "basis", "wrappingWidth": 200 } });
        let merman = Renderer::builder().fast_defaults().with_site_config(MermaidConfig::from_value(settings)).with_line_text_measurer(Ruler(measure)).build().expect("our own settings");
        let request = merman.default_draw_list_request();
        Diagrams { merman, request: request.with_native_theme(ThemeSelection::compiled(look)).with_expand_markers(true) }
    }

    /// Read a block and place its parts, no wider than `width` if that can be.
    pub fn layout(&self, source: &str, width: f64) -> Result<DrawList, Wrong> {
        let mut request = self.request.clone();
        request.layout = LayoutOptions::default().with_adaptation_if_supported(LayoutAdaptation::FitWidth).with_container_size(width, 600.0);
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.merman.render_draw_list_with(source, request, OperationControl::new())));
        match done {
            Err(_) => Err(Wrong { line: None, text: "merman crashed".into(), kind: None, code: "crash".into() }),
            Ok(Ok(list)) => Ok(list),
            Ok(Err(merman::RenderError::Parse(e))) => {
                let d = e.terminal_diagnostic_details();
                let line = d.span.map(|s| source[..s.start.min(source.len())].matches('\n').count() + 1);
                Err(Wrong { line, text: e.terminal_safe_message(), kind: d.diagram_type, code: d.code })
            }
            Ok(Err(e)) => Err(Wrong { line: None, text: e.to_string(), kind: None, code: "other".into() }),
        }
    }
}

impl Md {
    /// Put a diagram on the page. How much smaller it had to be made to fit.
    pub fn diagram(&mut self, list: &DrawList) -> f64 {
        let (left, room) = (30.0 * self.u, self.width as f64 - 60.0 * self.u);
        let v = list.viewport().view_box;
        let k = (room / (v.width * self.u)).min(1.0);
        let s = self.u * k;
        let at = Rect { x: (left + (room - v.width * s) / 2.0).round(), y: self.y.round(), w: (v.width * s).ceil(), h: (v.height * s).ceil() };
        if let Some(i) = self.shapes(list, at.w as usize, at.h as usize, s) {
            self.draws.push((at.y, at.y + at.h, Draw::Image(i, at)));
        }
        for g in list.groups() {
            let shift = g.effects.as_ref().and_then(|e| e.transform.as_ref()).map_or([0.0; 2], |t| t.translation);
            let mut put = |text: &str, p: [f64; 2], dy: f64, anchor: DrawTextAnchor, base: DrawTextBaseline, st: &DrawTextStyle| {
                let c = st.fill;
                let ink = Some((c.red as u8, c.green as u8, c.blue as u8));
                let style = Style { bold: st.weight.is_some_and(|w| w >= 600), italic: !matches!(st.style, DrawFontStyle::Normal), ink, ..Default::default() };
                self.block += 1;
                for l in self.lines(&vec![(text.into(), style)], st.size * s, INK, 1e6, false) {
                    let wide = *l.xs.last().unwrap_or(&0.0);
                    let x = at.x + (p[0] + shift[0] - v.x) * s - match anchor {
                        DrawTextAnchor::Start => 0.0,
                        DrawTextAnchor::Middle => wide / 2.0,
                        DrawTextAnchor::End => wide,
                    };
                    let y = at.y + (p[1] + dy + shift[1] - v.y) * s;
                    let base = y + match base {
                        DrawTextBaseline::Alphabetic => 0.0,
                        _ => (l.up - l.down) / 2.0,
                    };
                    // `set` puts a line in the middle of its height; this height makes that our base line.
                    let height = l.up + l.down;
                    self.set(vec![l], x, 0.0, height, false);
                    if let (Some((a, b, Draw::Text(_, _, was, _))), Some(run)) = (self.draws.last_mut(), self.map.runs.last_mut()) {
                        let down = base - *was;
                        (*a, *b, *was, run.at.y) = (*a + down, *b + down, base, run.at.y + down);
                    }
                }
            };
            for i in &g.items {
                match i {
                    DrawItem::Text(t) => put(&t.text, t.position, t.dy, t.anchor, t.baseline, &t.style),
                    DrawItem::TextRuns(t) => t.runs.iter().for_each(|r| put(&r.text, r.position, r.dy, t.anchor, t.baseline, &t.style)),
                    _ => {}
                }
            }
        }
        self.y = at.y + at.h + 14.0 * self.u;
        self.map.height = self.y + 24.0 * self.u;
        k
    }

    /// All but the words, as a picture with nothing behind it.
    fn shapes(&self, list: &DrawList, w: usize, h: usize, s: f64) -> Option<CFRetained<CGImage>> {
        // SAFETY: with no memory of ours the context has its own.
        let ctx = unsafe { CGBitmapContextCreate(ptr::null_mut(), w, h, 8, w * 4, Some(&self.space), CGImageAlphaInfo::PremultipliedLast.0) }?;
        let c = Some(&*ctx);
        let v = list.viewport().view_box;
        CGContext::translate_ctm(c, 0.0, h as f64);
        CGContext::scale_ctm(c, s, -s);
        CGContext::translate_ctm(c, -v.x, -v.y);
        for g in list.groups() {
            CGContext::save_g_state(c);
            if let Some(e) = &g.effects {
                if let Some(t) = &e.transform {
                    let [[a, b], [cc, d]] = t.columns;
                    CGContext::concat_ctm(c, CGAffineTransform { a, b, c: cc, d, tx: t.translation[0], ty: t.translation[1] });
                }
                if let Some(o) = e.opacity {
                    CGContext::set_alpha(c, o);
                }
                if let Some(b) = &e.clip {
                    CGContext::clip_to_rect(c, cg(b));
                }
            }
            for i in &g.items {
                match i {
                    DrawItem::Rect { bounds, radius, paint } => {
                        self.path(&ctx, cg(bounds), *radius);
                        ink(c, paint);
                    }
                    DrawItem::Circle { center: [x, y], radius: r, paint } => {
                        CGContext::add_ellipse_in_rect(c, cg(&DrawBox { x: x - r, y: y - r, width: r * 2.0, height: r * 2.0 }));
                        ink(c, paint);
                    }
                    DrawItem::Ellipse { center: [x, y], radii: [a, b], paint } => {
                        CGContext::add_ellipse_in_rect(c, cg(&DrawBox { x: x - a, y: y - b, width: a * 2.0, height: b * 2.0 }));
                        ink(c, paint);
                    }
                    DrawItem::Polygon { points, paint } => {
                        for (n, p) in points.iter().enumerate() {
                            if n == 0 { CGContext::move_to_point(c, p[0], p[1]) } else { CGContext::add_line_to_point(c, p[0], p[1]) }
                        }
                        CGContext::close_path(c);
                        ink(c, paint);
                    }
                    DrawItem::Path(p) => stroke(self, &ctx, p),
                    DrawItem::WindowedPath { path, window } => {
                        CGContext::save_g_state(c);
                        let side = |r: &DrawClipRect| cg(&DrawBox { x: r.min[0], y: r.min[1], width: r.max[0] - r.min[0], height: r.max[1] - r.min[1] });
                        CGContext::clip_to_rect(c, side(&window.frame));
                        let all = CGRect { origin: CGPoint { x: -1e5, y: -1e5 }, size: CGSize { width: 2e5, height: 2e5 } };
                        let holes = window.cutouts.iter().map(|r| (side(r), false)).chain(window.circle_cutouts.iter().map(|o| {
                            let r = o.radius;
                            (cg(&DrawBox { x: o.center[0] - r, y: o.center[1] - r, width: r * 2.0, height: r * 2.0 }), true)
                        }));
                        for (hole, round) in holes {
                            CGContext::add_rect(c, all);
                            if round { CGContext::add_ellipse_in_rect(c, hole) } else { CGContext::add_rect(c, hole) }
                            CGContext::eo_clip(c);
                        }
                        stroke(self, &ctx, path);
                        CGContext::restore_g_state(c);
                    }
                    DrawItem::Text(_) | DrawItem::TextRuns(_) => {}
                }
            }
            CGContext::restore_g_state(c);
        }
        CGBitmapContextCreateImage(c)
    }
}

fn cg(b: &DrawBox) -> CGRect {
    CGRect { origin: CGPoint { x: b.x, y: b.y }, size: CGSize { width: b.width, height: b.height } }
}

fn stroke(md: &Md, ctx: &CGContext, p: &DrawPath) {
    let c = Some(ctx);
    CGContext::save_g_state(c);
    for clip in &p.clips {
        if let DrawLocalClip::Rect { bounds, radius } = clip {
            md.path(ctx, cg(bounds), *radius);
            CGContext::clip(c);
        }
    }
    CGContext::begin_path(c);
    let mut at = [0.0; 2];
    for d in &p.commands {
        match *d {
            DrawPathCommand::MoveTo { end } => CGContext::move_to_point(c, end[0], end[1]),
            DrawPathCommand::LineTo { end } => CGContext::add_line_to_point(c, end[0], end[1]),
            DrawPathCommand::QuadTo { control: q, end } => CGContext::add_quad_curve_to_point(c, q[0], q[1], end[0], end[1]),
            DrawPathCommand::CubicTo { control1: a, control2: b, end } => CGContext::add_curve_to_point(c, a[0], a[1], b[0], b[1], end[0], end[1]),
            DrawPathCommand::ArcTo { radii, x_axis_rotation_deg, large_arc, clockwise, end } => {
                for p in arc(at, radii, x_axis_rotation_deg, large_arc, clockwise, end) {
                    CGContext::add_line_to_point(c, p[0], p[1]);
                }
            }
            DrawPathCommand::Close => CGContext::close_path(c),
        }
        at = end_of(d).unwrap_or(at);
    }
    ink(c, &p.paint);
    CGContext::restore_g_state(c);
}

fn end_of(d: &DrawPathCommand) -> Option<[f64; 2]> {
    match *d {
        DrawPathCommand::MoveTo { end } | DrawPathCommand::LineTo { end } | DrawPathCommand::QuadTo { end, .. } | DrawPathCommand::CubicTo { end, .. } | DrawPathCommand::ArcTo { end, .. } => Some(end),
        DrawPathCommand::Close => None,
    }
}

/// An arc as SVG says it, in 24 short lines.
fn arc(from: [f64; 2], r: [f64; 2], turn: f64, large: bool, sweep: bool, to: [f64; 2]) -> Vec<[f64; 2]> {
    let (sin, cos) = turn.to_radians().sin_cos();
    let (dx, dy) = ((from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0);
    let (x, y) = (cos * dx + sin * dy, cos * dy - sin * dx);
    if r[0] == 0.0 || r[1] == 0.0 || (x == 0.0 && y == 0.0) {
        return vec![to];
    }
    let grow = ((x / r[0]).powi(2) + (y / r[1]).powi(2)).sqrt().max(1.0);
    let (a, b) = (r[0] * grow, r[1] * grow);
    let k = ((a * a * b * b - a * a * y * y - b * b * x * x) / (a * a * y * y + b * b * x * x)).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (cx, cy) = (k * a * y / b, -k * b * x / a);
    let (start, mut by) = (((y - cy) / b).atan2((x - cx) / a), 0.0);
    by += ((-y - cy) / b).atan2((-x - cx) / a) - start;
    if sweep && by < 0.0 {
        by += std::f64::consts::TAU;
    } else if !sweep && by > 0.0 {
        by -= std::f64::consts::TAU;
    }
    let (mx, my) = ((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    (1..=24)
        .map(|i| {
            let (s, c) = (start + by * i as f64 / 24.0).sin_cos();
            let (x, y) = (a * c + cx, b * s + cy);
            [cos * x - sin * y + mx, sin * x + cos * y + my]
        })
        .collect()
}

/// Fill and stroke the path that is there.
fn ink(c: Option<&CGContext>, p: &DrawPaint) {
    let part = |c: &DrawColor| (c.red / 255.0, c.green / 255.0, c.blue / 255.0, c.alpha);
    if let Some(f) = &p.fill {
        let (r, g, b, a) = part(f);
        CGContext::set_rgb_fill_color(c, r, g, b, a);
    }
    if let Some(s) = &p.stroke {
        let (r, g, b, a) = part(&s.color);
        CGContext::set_rgb_stroke_color(c, r, g, b, a);
        CGContext::set_line_width(c, s.width);
        CGContext::set_line_cap(c, match s.line_cap {
            DrawLineCap::Butt => CGLineCap::Butt,
            DrawLineCap::Round => CGLineCap::Round,
            DrawLineCap::Square => CGLineCap::Square,
        });
        CGContext::set_line_join(c, match s.line_join {
            DrawLineJoin::Miter => CGLineJoin::Miter,
            DrawLineJoin::Round => CGLineJoin::Round,
            DrawLineJoin::Bevel => CGLineJoin::Bevel,
        });
        let dash = s.dash.unwrap_or([0.0; 2]);
        // SAFETY: two numbers, or none.
        unsafe { CGContext::set_line_dash(c, 0.0, dash.as_ptr(), if s.dash.is_some() { 2 } else { 0 }) };
    }
    match (&p.fill, &p.stroke) {
        (Some(_), Some(_)) => CGContext::draw_path(c, CGPathDrawingMode::FillStroke),
        (Some(_), None) => CGContext::fill_path(c),
        (None, Some(_)) => CGContext::stroke_path(c),
        (None, None) => CGContext::begin_path(c),
    }
}

/// The page when a block is not drawn: a line that says why, and the source.
pub fn failed(e: &Wrong, source: &str, width: usize, u: f64, theme: Theme) -> Md {
    let mut m = Md::new("", Path::new("."), width, u, theme).unwrap();
    let place = e.line.map_or(String::new(), |l| format!(", line {l}"));
    let says = match (&e.kind, e.code.contains("unsupported") || e.code.contains("detect")) {
        (Some(k), true) => format!("ph view does not draw \"{k}\" diagrams. This is the source."),
        _ if e.code == "other" && e.text.contains("unsupported") => format!("ph view cannot draw this diagram ({}). This is the source.", e.text.rsplit(": ").next().unwrap_or("")),
        _ => format!("This diagram has an error{place}: {}", e.text),
    };
    let (left, right) = (30.0 * u, width as f64 - 30.0 * u);
    m.paragraph(&mut vec![(says, Style { ink: Some((255, 190, 120)), ..Default::default() })], left, right, &mut None, 0.6);
    m.code("mermaid", source, left, right);
    m.map.height = m.y + 24.0 * u;
    m
}

/// What is in a drawing, in numbers, and faults a program can see: words out of their box or of the
/// picture, words over words, and arrows through boxes they do not belong to.
pub fn report(list: &DrawList, k: f64) -> String {
    let v = list.viewport().view_box;
    let (mut count, mut words, mut boxes, mut lines) = (std::collections::BTreeMap::new(), Vec::new(), Vec::new(), Vec::new());
    let mut out = format!("{} {:.0} x {:.0}, drawn at {:.0}%", list.family(), v.width, v.height, k * 100.0);
    for g in list.groups() {
        let shift = g.effects.as_ref().and_then(|e| e.transform.as_ref()).map_or([0.0; 2], |t| t.translation);
        for i in &g.items {
            let kind = match i {
                DrawItem::Rect { .. } => "rect",
                DrawItem::Circle { .. } | DrawItem::Ellipse { .. } => "round",
                DrawItem::Polygon { .. } => "polygon",
                DrawItem::Path(_) | DrawItem::WindowedPath { .. } => "path",
                DrawItem::Text(_) | DrawItem::TextRuns(_) => "text",
            };
            *count.entry(format!("{:?} {kind}", g.role)).or_insert(0) += 1;
            match i {
                DrawItem::Rect { bounds: b, .. } if matches!(g.role, DrawRole::Node | DrawRole::Note) => {
                    boxes.push((g.id.clone().unwrap_or_default(), Rect { x: b.x + shift[0], y: b.y + shift[1], w: b.width, h: b.height }));
                }
                DrawItem::Path(p) | DrawItem::WindowedPath { path: p, .. } if matches!(g.role, DrawRole::Edge) && p.paint.fill.is_none() => lines.push(points(p, shift)),
                DrawItem::Text(t) => words.push((t.text.clone(), t.position, t.dy, t.anchor, t.style.size, shift)),
                DrawItem::TextRuns(t) => words.extend(t.runs.iter().map(|r| (r.text.clone(), r.position, r.dy, t.anchor, t.style.size, shift))),
                _ => {}
            }
        }
    }
    out += &format!("\n  {count:?}");
    let mut ruler = Md::new("", Path::new("."), 100, 1.0, Theme { lead: [INK; 3] }).unwrap();
    let mut spots: Vec<(String, Rect)> = Vec::new();
    for (t, p, dy, anchor, size, shift) in words {
        let w = ruler.lines(&vec![(t.clone(), Style::default())], size, INK, 1e6, false).first().map_or(0.0, |l| *l.xs.last().unwrap());
        let x = p[0] + shift[0] - match anchor { DrawTextAnchor::Start => 0.0, DrawTextAnchor::Middle => w / 2.0, DrawTextAnchor::End => w };
        spots.push((t, Rect { x, y: p[1] + dy + shift[1] - size * 0.7, w, h: size * 0.7 }));
    }
    out += &format!("\n  words: {}", spots.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(" | "));
    for (i, (t, r)) in spots.iter().enumerate() {
        if r.x < v.x || r.y < v.y || r.x + r.w > v.x + v.width || r.y + r.h > v.y + v.height {
            out += &format!("\n  FAULT cut off: {t}");
        }
        for (o, q) in &spots[i + 1..] {
            if r.x < q.x + q.w && q.x < r.x + r.w && r.y < q.y + q.h && q.y < r.y + r.h {
                out += &format!("\n  FAULT words over words: {t} / {o}");
            }
        }
        for l in &lines {
            if l.iter().any(|p| r.has(p[0], p[1])) {
                out += &format!("\n  look: a line passes behind the words {t}");
            }
        }
    }
    for l in &lines {
        for (id, b) in &boxes {
            let b = Rect { x: b.x + 3.0, y: b.y + 3.0, w: b.w - 6.0, h: b.h - 6.0 };
            if b.w > 0.0 && b.h > 0.0 && l.iter().any(|p| b.has(p[0], p[1])) {
                out += &format!("\n  FAULT a line from {:.0?} to {:.0?} goes through the box {id}", l[0], l[l.len() - 1]);
            }
        }
    }
    out
}

fn points(p: &DrawPath, shift: [f64; 2]) -> Vec<[f64; 2]> {
    let (mut at, mut out) = ([0.0; 2], Vec::new());
    for d in &p.commands {
        let Some(end) = end_of(d) else { continue };
        let (a, b) = match *d {
            DrawPathCommand::CubicTo { control1, control2, .. } => (control1, control2),
            DrawPathCommand::QuadTo { control: q, .. } => ([0, 1].map(|i| at[i] + (q[i] - at[i]) * 2.0 / 3.0), [0, 1].map(|i| end[i] + (q[i] - end[i]) * 2.0 / 3.0)),
            _ => ([0, 1].map(|i| at[i] + (end[i] - at[i]) / 3.0), [0, 1].map(|i| at[i] + (end[i] - at[i]) * 2.0 / 3.0)),
        };
        for n in if matches!(d, DrawPathCommand::MoveTo { .. }) { 40..=40 } else { 0..=40 } {
            let t = n as f64 / 40.0;
            let s = 1.0 - t;
            out.push([0, 1].map(|i| s * s * s * at[i] + 3.0 * s * s * t * a[i] + 3.0 * s * t * t * b[i] + t * t * t * end[i] + shift[i]));
        }
        at = end;
    }
    out
}
