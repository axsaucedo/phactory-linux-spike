// The rules of the layout, which are decisions of this crate and hold for every diagram, so they are
// checked on random ones too.
mod help;
use help::*;
use micro_mermaid::{Drawing, Face, Look, Point, Role, Shape, Step};

#[test]
fn a_chain_goes_down_or_right() {
    let down = boxes(&place("flowchart TD\n a --> b --> c"));
    assert!(down[0].1.1 < down[1].0.1 && down[1].1.1 < down[2].0.1);
    assert!((down[0].0.0 - down[2].0.0).abs() < 0.1, "and is straight");
    let right = boxes(&place("flowchart LR\n a --> b --> c"));
    assert!(right[0].1.0 < right[1].0.0 && right[1].1.0 < right[2].0.0);
}

#[test]
fn a_loop_starts_with_what_is_written_first() {
    let b = boxes(&place("flowchart TD\n a --> b\n b --> c\n c --> a"));
    assert!(b[0].1.1 < b[1].0.1 && b[1].1.1 < b[2].0.1);
}

#[test]
fn both_ends_of_an_arrow_are_on_its_boxes() {
    let d = place("flowchart TD\n a --> b\n a --> c\n b --> d\n c --> d\n a --> d\n d --> b");
    let all = boxes(&d);
    let mut heads = 0;
    for s in &d.shapes {
        match s {
            Shape::Polygon { points, role: Role::Edge } => {
                heads += 1;
                assert!(on_border(points[0], &all), "a head at {:?}", points[0]);
            }
            // The line ends in the middle of the head, so its other end is looked at.
            Shape::Path { from, steps, role: Role::Edge, .. } => {
                let end = match steps[steps.len() - 1] { Step::Line(p) | Step::Curve(_, _, p) => p };
                assert!(on_border(*from, &all) || on_border(end, &all));
            }
            _ => {}
        }
    }
    assert_eq!(heads, 6);
}

#[test]
fn nothing_is_over_something_else_in_random_charts() {
    let mut dice = 7_u32;
    let mut roll = |n: usize| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 16) as usize % n
    };
    for round in 0..300 {
        let count = 2 + roll(14);
        let mut source = String::from(if round % 2 == 0 { "flowchart TD\n" } else { "flowchart LR\n" });
        // Some of the boxes are in groups, the second in the first at times.
        if round % 3 == 0 {
            source += &format!("subgraph one\n b0[\"{}\"]\n b1\n", "word ".repeat(1 + roll(9)));
            source += if roll(2) == 0 { "end\nsubgraph two\n b2\n b3\nend\n" } else { "subgraph two\n b2\n b3\nend\nend\n" };
        }
        let mut heads = 0;
        for _ in 0..count + roll(6) {
            let (a, b) = (roll(count), roll(count));
            if a != b {
                heads += 1;
                source += &format!("b{a} -->{} b{b}\n", if roll(3) == 0 { "|some words|" } else { "" });
            }
        }
        if heads == 0 {
            continue;
        }
        let d = place(&source);
        no_faults(&d, &source);
        assert_eq!(d.shapes.iter().filter(|s| matches!(s, Shape::Polygon { role: Role::Edge, .. })).count(), heads, "{source}");
    }
}

#[test]
fn a_sequence_has_a_row_for_each_message() {
    let d = place("sequenceDiagram\n participant A as One\n A->>B: first\n B-->>A: second\n Note over A: third\n alt yes\n A->>A: fourth\n else no\n B->>A: fifth\n end");
    let y = |t: &str| d.shapes.iter().find_map(|s| match s { Shape::Text { middle, text, .. } if text == t => Some(middle.1), _ => None }).unwrap_or_else(|| panic!("no {t}"));
    let rows = ["first", "second", "third", "yes", "fourth", "no", "fifth"].map(y);
    assert!(rows.windows(2).all(|w| w[0] < w[1]), "{rows:?}");
}

#[test]
fn colours_are_read_for_a_dark_page_and_what_is_not_read_is_said() {
    let plain = place("flowchart TD\n a --> b");
    let d = place("flowchart TD\n a --> b\n classDef dim fill:#eeeeee,stroke:#bbb,color:#999,stroke-dasharray:4 3\n class a dim\n style b fill:#2d6a4f,color:#fff,rx:5\n linkStyle 0 stroke:#2e7d32,stroke-width:2px");
    // Colours move nothing.
    let bare = |d: &Drawing| d.shapes.iter().filter(|s| !matches!(s, Shape::Look(_) | Shape::Rect { .. })).cloned().collect::<Vec<_>>();
    assert_eq!((bare(&d), d.size), (bare(&plain), plain.size));
    let looks: Vec<Look> = d.shapes.iter().filter_map(|s| match s { Shape::Look(l) => Some(*l), _ => None }).collect();
    let sum = |c: Option<micro_mermaid::Rgb>| c.map(|c| c.0 as u32 + c.1 as u32 + c.2 as u32).unwrap();
    assert!(sum(looks[0].fill) < 100 && sum(looks[0].line) < 300 && looks[0].dashed, "pale is dark here: {looks:?}");
    assert!((300..450).contains(&sum(looks[0].words)), "and its words can still be read");
    assert_eq!((looks[1].fill, looks[1].words), (Some((45, 106, 79)), Some((255, 255, 255))), "dark stays");
    assert!(looks[2].line.unwrap().1 > 180 && looks[2].wide, "a dark green line is a light green one");
    assert_eq!(d.left_out.iter().map(|l| l.to_string()).collect::<Vec<_>>(), ["line 5: \"rx:5\" is left out"]);
    assert!(plain.left_out.is_empty());
}

#[test]
fn whole_lines_are_bold_or_italic() {
    let d = place("flowchart TD\n a[\"one<br/> <i>two<br/>three</i><br><br><b>four</b>\"]");
    let lines: Vec<(&str, Face, f64)> = d.shapes.iter().filter_map(|s| match s { Shape::Text { middle, text, face, .. } => Some((text.as_str(), *face, middle.1)), _ => None }).collect();
    assert_eq!(lines.iter().map(|l| (l.0, l.1)).collect::<Vec<_>>(), [("one", Face::Plain), ("two", Face::Italic), ("three", Face::Italic), ("four", Face::Bold)]);
    assert!(lines[3].2 - lines[2].2 > 1.9 * (lines[1].2 - lines[0].2), "an empty line keeps its room");
}

#[test]
fn arrows_end_on_the_border_of_each_shape() {
    for way in ["TD", "LR"] {
        let d = place(&format!("flowchart {way}\n a --> x([a stadium]) --> y[(\"some<br/>rows\")] --> z{{is it so?}} --> w(round)\n a --> y\n a --> z\n a --> w\n x --> w"));
        // The outline of each shape as short lines, and how near to it each head ends.
        let mut outlines: Vec<Vec<Point>> = Vec::new();
        for s in &d.shapes {
            match s {
                Shape::Rect { at, size, radius: r, role: Role::Node, .. } => outlines.push((0..=360).map(|i| {
                    let t = (i as f64).to_radians();
                    let side = |c: f64, wide: f64, from: f64| from + if c > 0.0 { wide - r } else { *r } + r * c;
                    (side(t.cos(), size.0, at.0), side(t.sin(), size.1, at.1))
                }).collect()),
                Shape::Polygon { points, role: Role::Node } => outlines.push(points.iter().chain(points.first()).copied().collect()),
                _ => {}
            }
        }
        let far = |p: Point| outlines.iter().flat_map(|o| o.windows(2)).map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
            (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
        }).fold(f64::MAX, f64::min);
        let tips: Vec<Point> = d.shapes.iter().filter_map(|s| match s { Shape::Polygon { points, role: Role::Edge } => Some(points[0]), _ => None }).collect();
        assert_eq!((outlines.len(), tips.len()), (5, 8));
        for tip in tips {
            assert!(far(tip) < 0.3, "{way}: a head ends {} from the border", far(tip));
        }
    }
}

#[test]
fn an_error_names_its_line_and_the_word() {
    for (source, says) in [
        ("mindmap\n a", "line 1: \"mindmap\" is not"),
        ("flowchart TD\n a --> b\n\n b[no end --> c", "line 4: the label of \"b\" has no \"]\""),
        ("flowchart TD\n a --o b", "line 2: \"--o\""),
        ("flowchart TD\n subgraph x\n a --> b", "line 2: this subgraph has no \"end\""),
        ("flowchart TD\n a[\"x<sup>2</sup>\"]", "line 2: \"<sup>\""),
        ("flowchart TD\n a[\"<i>open\"]", "line 2: the label has no \"</i>\""),
        ("sequenceDiagram\n A->>B: x\n destroy B", "line 3: \"destroy\""),
        ("sequenceDiagram\n loop always\n A->>B: x", "line 2: this \"loop\" has no \"end\""),
    ] {
        let e = error(source);
        assert!(e.starts_with(says), "{e}");
    }
}

#[test]
fn an_arrow_needs_no_blanks() {
    assert_eq!(boxes(&place("flowchart TD\n a-->order")).len(), 2);
}

#[test]
fn an_arrow_has_two_heads_or_is_not_seen() {
    let heads = |d: &Drawing| d.shapes.iter().filter_map(|s| match s { Shape::Polygon { points, role: Role::Edge } => Some(points[0]), _ => None }).collect::<Vec<_>>();
    for arrow in ["<-->", "<-.->", "<==>", "<-->|both|", "<-- both -->"] {
        let d = place(&format!("flowchart TD\n a {arrow} b"));
        let (tips, all) = (heads(&d), boxes(&d));
        assert_eq!(tips.len(), 2, "{arrow}");
        assert!(tips.iter().all(|t| on_border(*t, &all)) && tips[0] != tips[1]);
    }
    let d = place("flowchart TD\n a ~~~ b");
    let all = boxes(&d);
    assert!(all[0].1.1 < all[1].0.1, "it places its boxes");
    assert!(arrows(&d).is_empty() && heads(&d).is_empty());
}

#[test]
fn a_group_runs_its_own_way_if_no_arrow_leaves_it() {
    let own = boxes(&place("flowchart TD\n subgraph g\n direction LR\n a --> b\n end\n c --> g"));
    assert!(own[0].1.0 < own[1].0.0 && own[0].0.1 == own[1].0.1);
    let outside = boxes(&place("flowchart TD\n subgraph g\n direction LR\n a --> b\n end\n c --> a"));
    assert!(outside[0].1.1 < outside[1].0.1, "as Mermaid does, it goes the way of the chart then");
}

#[test]
fn a_state_diagram_starts_with_a_dot_and_ends_with_a_ring() {
    let d = place("stateDiagram-v2\n [*] --> a\n a --> b: some words\n state \"Two words\" as b\n a: First\n b --> [*]\n a --> [*]");
    let all = boxes(&d);
    let dots: Vec<Point> = d.shapes.iter().filter_map(|s| match s { Shape::Rect { at, role: Role::Edge, .. } => Some(*at), _ => None }).collect();
    let words: Vec<&str> = d.shapes.iter().filter_map(|s| match s { Shape::Text { text, .. } => Some(text.as_str()), _ => None }).collect();
    assert_eq!((all.len(), dots.len()), (4, 2), "one start and one end");
    assert!(["First", "Two words", "some words"].iter().all(|w| words.contains(w)) && words.len() == 3, "{words:?}");
    assert!(all[0].1.1 < all[1].0.1 && all.iter().all(|b| b.0.1 <= all[3].0.1) && dots[0] == all[0].0);
    no_faults(&d, "states");
    assert!(error("stateDiagram-v2\n state a {\n b --> c\n }").starts_with("line 2: \"a {\""));
}

#[test]
fn a_title_is_whole_and_no_arrow_goes_through_it() {
    for count in 1..7 {
        for title in ["Short", "A title of a group that is long (with more)"] {
            let mut source = format!("flowchart TD\n subgraph g[\"{title}\"]\n");
            source += &(0..count).map(|i| format!(" b{i}\n")).collect::<String>();
            source += &(0..count).map(|i| format!(" a{i} --> b{i}\n")).collect::<String>().replacen(" a0", "end\n a0", 1);
            let d = place(&source);
            let lines: Vec<(Point, f64)> = d.shapes.iter().filter_map(|s| match s { Shape::Text { middle, text, role: Role::Group, .. } => Some((*middle, text.len() as f64 * 4.0)), _ => None }).collect();
            assert!(lines.len() <= 2, "{} lines\n{source}", lines.len());
            for p in arrows(&d).iter().flatten() {
                assert!(lines.iter().all(|(m, half)| (p.0 - m.0).abs() > *half || (p.1 - m.1).abs() > 8.0), "an arrow through a title\n{source}");
            }
            no_faults(&d, &source);
        }
    }
}

#[test]
fn arrows_between_two_groups_do_not_cross_if_they_need_not() {
    let d = place("flowchart TD\n subgraph one\n a\n b\n c\n end\n subgraph two\n x\n y\n z\n end\n a --> z\n b --> y\n c --> x");
    let b = boxes(&d);
    let left = |i: usize| b[i].0.0;
    // The boxes come in the order in which they are written: a, b, c, x, y, z.
    assert_eq!(left(0) < left(1), left(5) < left(4));
    assert_eq!(left(1) < left(2), left(4) < left(3));
}

#[test]
fn settings_above_a_diagram_are_left_out_and_this_is_said() {
    for (source, says) in [
        ("---\ntitle: Mine\n---\nflowchart TD\n a --> b", "line 2: the title: Mine is left out"),
        ("%%{\n init: {}\n}%%\nflowchart TD\n a --> b", "line 1: the settings above the diagram are left out"),
        ("%%{init: {}}%%\nsequenceDiagram\n a->>b: x", "line 1: the settings above the diagram are left out"),
    ] {
        let d = place(source);
        assert_eq!(d.left_out.iter().map(|l| l.to_string()).collect::<Vec<_>>(), [says]);
        assert!(boxes(&d).len() >= 2);
    }
    assert!(error("---\ntitle: x\n---\ngantt\n a: 1d").starts_with("line 4: \"gantt\""), "the kind is named and not the settings");
}

#[test]
fn labels_with_plain_markdown_and_letters_by_number() {
    let d = place("flowchart TD\n a[\"`Two\n   lines, one_word`\"] --> b[\"x<br/><small>small</small> #40;1&#41\"]\n c[\"<the name> &lt;b&gt; #40\"]");
    assert_eq!(words(&d), ["Two", "lines, one_word", "x", "small (1)", "<the name> <b> #40"]);
    for bad in ["`*this* one`", "`_this_ one`", "`open"] {
        assert!(error(&format!("flowchart TD\n a[\"{bad}\"]")).starts_with("line 2: Markdown"), "{bad}");
    }
    assert!(error("flowchart TD\n a[\"<a href='x'>b</a>\"]").starts_with("line 2: \"<a\""));
}

#[test]
fn several_boxes_classes_and_longer_arrows() {
    let d = place("flowchart TD\n a & b:::red --> c & d\n classDef red fill:red\n e:::none");
    assert_eq!((boxes(&d).len(), arrows(&d).len()), (5, 4));
    assert!(d.shapes.iter().any(|s| matches!(s, Shape::Look(l) if l.fill == Some((255, 0, 0)))));
    assert_eq!(d.left_out[0].to_string(), "line 4: \":::none\" is left out, there is no such classDef");
    // x is 3 layers above y, so y is no higher than what is 3 arrows down.
    let b = boxes(&place("flowchart TD\n x ----> y\n x --> p --> q --> r"));
    assert_eq!(b[1].0.1, b[4].0.1);
    for line in ["----", "====", "====>"] {
        assert_eq!(arrows(&place(&format!("flowchart TD\n a {line} b"))).len(), 1, "{line}");
    }
}

#[test]
fn a_message_that_waits_for_nothing_has_an_open_head() {
    let d = place("sequenceDiagram\n a-)b: x\n b--)a: y\n a-)a: z");
    assert!(d.shapes.iter().all(|s| !matches!(s, Shape::Polygon { .. })));
    assert_eq!(arrows(&d).len(), 6, "3 lines and 3 heads");
}

#[test]
fn a_note_hangs_on_its_state() {
    let d = place("stateDiagram-v2\n a --> b\n note right of a\n one\n two\n end note\n note left of b: three");
    assert_eq!(d.shapes.iter().filter(|s| matches!(s, Shape::Rect { role: Role::Note, .. })).count(), 2);
    assert!(["one", "two", "three"].iter().all(|w| words(&d).contains(w)));
    no_faults(&d, "notes");
}

#[test]
fn boxes_that_nothing_joins_stand_in_rows() {
    let d = place("flowchart TD\n a\n b\n c\n d\n e\n f");
    assert!(boxes(&d)[4].0.1 > boxes(&d)[0].1.1 && boxes(&d)[3].0.1 == boxes(&d)[0].0.1);
}

fn notes(d: &Drawing) -> Vec<String> {
    d.left_out.iter().map(|l| l.to_string()).collect()
}

/// The first half of the rule at the top of `lib.rs`: what cannot change what a diagram says is passed
/// over, all else is as it would be without it, and each time it is said.
#[test]
fn what_cannot_change_the_meaning_is_passed_over_and_said() {
    let same = |with: &str, without: &str, says: &[&str]| {
        let (a, b) = (place(with), place(without));
        assert_eq!((words(&a), boxes(&a).len(), arrows(&a)), (words(&b), boxes(&b).len(), arrows(&b)), "{with}");
        assert!(a.left_out.len() == says.len() && notes(&a).iter().zip(says).all(|(n, s)| n.starts_with(s)), "{with}\n{:?}", a.left_out);
        assert!(b.left_out.is_empty());
    };
    for (line, says) in [
        ("accTitle: x", "line 3: \"accTitle: x\""), ("accDescr: x", "line 3: \"accDescr: x\""),
        ("click a call go()", "line 3: \"click a call go()\""), ("click a \"https://x\"", "line 3: \"click"),
        ("classDef x", "line 3: \"classDef x\""), ("classDef x foo", "line 3: \"foo\""), ("classDef x fill:rgb(1,2,3)", "line 3: \"fill:rgb(1,2,3)\""),
        ("class a x", "line 3: \"class a x\""), ("style zz fill:red", "line 3: \"style zz fill:red\""), ("linkStyle 9 stroke:red", "line 3: \"linkStyle 9"), ("linkStyle default stroke:red", "line 3: \"linkStyle default"),
    ] {
        same(&format!("flowchart TD\n a --> b\n {line}"), "flowchart TD\n a --> b", &[says]);
    }
    same("flowchart TD\n a:::my-class --> b", "flowchart TD\n a --> b", &["line 2: \":::my-class\""]);
    for (label, clean) in [("x (y)", "x (y)"), ("x | y", "x | y"), ("\"x <i>y</i> z\"", "x y z"), ("\"<b>Name</b>: words\"", "Name: words"), ("\"`**x** y`\"", "x y"), ("\"<u>x</u>\"", "x")] {
        let d = place(&format!("flowchart TD\n a[{label}]"));
        assert_eq!((words(&d), d.left_out.is_empty()), (vec![clean], false), "{label}");
        assert!(d.shapes.iter().all(|s| !matches!(s, Shape::Text { face, .. } if *face != Face::Plain)), "{label}");
    }
    same("flowchart TD\n a -->|x (y)| b", "flowchart TD\n a -->|\"x (y)\"| b", &["line 2: "]);
    for line in ["accTitle: x", "classDef x fill:red", "class a x", "style a fill:red", "click a href \"x\""] {
        same(&format!("stateDiagram-v2\n a --> b\n {line}"), "stateDiagram-v2\n a --> b", &[&format!("line 3: \"{line}\"")]);
    }
    for line in ["a:::x --> b", "a --> b:::x", "a:::x --> b:::y", "a --> b\n a:::x", "a:::x --> b: words"] {
        let clean = line.replace("\n a:::x", "").replace(":::x", "").replace(":::y", "");
        same(&format!("stateDiagram-v2\n {line}"), &format!("stateDiagram-v2\n {clean}"), if line.contains('y') { &["line 2: \":::x\"", "line 2: \":::y\""] } else { &["line "] });
    }
    for (with, without) in [("a->>+b: x", "a->>b: x"), ("a-->>-b: x", "a-->>b: x"), ("a->>b: x\n activate b\n deactivate b", "a->>b: x"), ("a->>b: nowrap: x", "a->>b: x"), ("accTitle: t\n a->>b: x", "a->>b: x")] {
        same(&format!("sequenceDiagram\n {with}"), &format!("sequenceDiagram\n {without}"), &["line "].repeat(if with.contains("deactivate") { 2 } else { 1 }));
    }
}

/// The other half: a line that could say something is never passed over, and never read as something else.
#[test]
fn what_could_change_the_meaning_is_refused() {
    for (kind, lines) in [
        ("flowchart TD\n a --> b", &[
            "a@{ shape: cyl }", "a e1@--> c", "c[[x]]", "c((x))", "c>x]", "c[/x/]", "c{{x}}", "a --x c", "a --o c", "a <--x c", "a -.x c", "a --> a", "a --> c &", "a b", "end", "direction LR", "title x",
            "click --> c", "style --> c", "class a-->c x", "class", "c[one --> d[two]", "c[one --> d(two)]", "c[5\" disk]", "c[\"x<sup>2</sup>\"]", "c[\"`_x_`\"]", "c[\"<i>x\"]", "subgraph g(foo)\n d\n end", "subgraph g\n d", "accDescr {\n x\n }",
        ][..]),
        ("stateDiagram-v2\n a --> b", &[
            "note right of a\n one\n a --> c", "--", "state c <<fork>>", "state a {\n c --> d\n }", "note over a: x", "note \"x\" as N", "a --> c --> d", "a -> c", "a --> c: x; c --> d", "direction RL", "title x", "hide empty description", "a:::", "accDescr {\n x\n }",
        ][..]),
        ("sequenceDiagram\n a->>b: m", &[
            "a->>b: x; b->>a: y", "a->b->c: x", "a-xb: x", "a<<->>b: x", "a->>b", "alt x\n else y\n end", "opt x\n a->>b: x\n else y\n end", "par x\n a->>b: x\n end", "critical x\n end", "break x\n end", "rect rgb(1,2,3)\n a->>b: x\n end", "box x\n participant c\n end",
            "create participant c", "destroy b", "autonumber", "title: x", "link a: x @ y", "activate", "participant c@{ \"type\": \"x\" }", "Note above a: x", "and x", "end x",
        ][..]),
    ] {
        for line in lines {
            let source = format!("{kind}\n {line}");
            assert!(error(&source).starts_with("line "), "{source}");
        }
    }
    for kind in ["gantt", "gitGraph", "classDiagram", "erDiagram", "mindmap", "pie title x", "journey", "timeline", "block-beta"] {
        assert!(error(&format!("{kind}\n a: 1")).contains("is not a kind"));
    }
}

#[test]
fn words_of_a_state_and_letters_at_the_end_of_a_line_are_all_there() {
    assert_eq!(words(&place("stateDiagram-v2\n a: one\n a: two\n state \"W\" as b\n b: more")), ["one", "two", "W", "more"]);
    assert_eq!(words(&place("sequenceDiagram\n a->>b: is #35;"))[2..3], ["is #"]);
    assert_eq!(words(&place("sequenceDiagram\n a->>b: first; then a &lt; b-c;"))[2..3], ["first; then a < b-c"]);
    assert_eq!(words(&place("flowchart TD\n a[\"x&nbsp;y\"]")), ["x\u{a0}y"]);
}
