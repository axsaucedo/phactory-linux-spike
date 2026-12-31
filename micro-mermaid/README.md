# micro-mermaid

![micro-mermaid, pure Rust: a ghost holds a very small mermaid on its hand](../branding/wordmark/micro-mermaid-banner.png)

A small Mermaid renderer in pure Rust: no browser, no Node, no dependencies. It reads flowcharts, sequence diagrams and state diagrams, and returns rectangles, lines, curves and words with their places. You draw them.

micro-mermaid is part of the Phantom Factory (phactory) family, whose mascot is a friendly ghost.

This source:

```
flowchart LR
    order[Order received] --> stock{In stock?}
    stock -->|yes| pack[Pack the box]
    stock -->|no| wait[Order from supplier]
    wait -.-> pack
    subgraph ship[Shipping]
        pack --> label[Print label]
        label --> van([Hand to courier])
    end
    classDef late stroke:#c62828,stroke-dasharray:4 3
    class wait late
```

becomes this picture:

![The flowchart of the source above](examples/flowchart.png)

The crate does not write pictures. It returns shapes. This picture was drawn from them by a separate macOS program, which also chose the font and the colours of the page.

## Use

```rust
let source = "flowchart LR\n a[Client] --> b[Server]";
let drawing = micro_mermaid::draw(source, 760.0, &|text, _face| (text.chars().count() as f64 * 8.0, 17.0))?;
for shape in &drawing.shapes {
    println!("{shape:?}"); // draw it on your canvas
}
```

- `760.0` is the width you want. If the diagram is wider, words are broken shorter. It can still be wider, and you shrink it.
- The closure says how wide and high one line of text is. Ask your font. The sizes of arrow heads and padding fit letters of about 14 units.
- `drawing.size` is the size. `drawing.shapes` are in the order to draw them.
- `drawing.left_out` lists what was asked for and is not in the shapes. Show it under the picture.
- A `Shape::Look` sets the colours for the shapes after it. The colours a diagram asks for are turned to read on a dark page.
- An error has `line` and `text`, and prints as `line 3: ...`.

## What it draws

**Flowcharts** (`flowchart`, `graph`)

- Directions `TD`, `TB` and `LR`.
- Boxes `a`, `a[ ]`, `a( )`, `a([ ])`, `a[( )]` and `a{ }`.
- Arrows `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `<-->` and `~~~`, also longer ones. Words on an arrow as `-->|words|` or `-- words -->`.
- Chains, and `a & b`.
- `subgraph`, also one in another, with a title and `direction`.
- `classDef`, `class`, `:::`, `style` and `linkStyle`, for fill, line, word colour, dashes and wide lines.
- In labels: `<br/>`, `<b>` and `<i>` round whole lines, letters by number or by the common names such as `&amp;`, a label in quotes over several lines, and Markdown in backquotes if nothing in it is bold, italic or code.

**Sequence diagrams** (`sequenceDiagram`)

- `participant` and `actor`, with `as`. An actor is drawn as a box.
- Messages `->>`, `-->>`, `->`, `-->`, `-)` and `--)`, also to oneself.
- `Note over`, `Note left of`, `Note right of`.
- `alt` with `else`, `opt` and `loop`.

**State diagrams** (`stateDiagram-v2`, `stateDiagram`)

- `a --> b: words` and `[*]`.
- `state "words" as a` and `a: words`.
- `direction`, and `note left of` or `note right of`.

## What it does not draw

Class, ER, Gantt, pie, journey, git graph, mindmap, timeline and the other kinds. It could. They were left out for now, to stay small. The estimate for the eight named here is about 790 more lines. It is an estimate: none of it is built, and an earlier, rougher one put class and ER alone at about 300 lines each.

Inside the three kinds it reads, these are not drawn, among others: the directions `RL` and `BT`, the shapes `(( ))`, `{{ }}`, `>]`, `[/ /]` and `@{ }`, an arrow from a box to itself, two statements on one line with `;`, a `%%` comment at the end of a line, `click`, `autonumber`, `activate`, `+` and `-` on a message, `par`, `critical`, `rect`, `box`, `title`, `-x`, a state inside a state, forks, and `classDef` in a state diagram.

## When it meets something it does not read

It returns an error with the line and the reason. You get no picture, so show the source instead. For example:

```
line 1: "erDiagram" is not a kind of diagram that is drawn: flowchart, graph, sequenceDiagram and stateDiagram-v2 are
```

The aim is that no picture ever has a part silently missing. What is left out and listed in `left_out`, to show under the picture: settings above the diagram (`%%{ }%%`, or between `---` lines, with their `title`), style entries it does not know, and a `:::` class that does not exist.

Skipped without a word, since the diagram means the same: `%%` comment lines, `accTitle:` and `accDescr:`, and the smaller size of `<small>`. A `direction` in a group with arrows across its border may be ignored. A state note stands under its state, whichever side was asked for. Icon names such as `fa:fa-car`, formulas in `$$`, and `**` outside backquotes are shown as written.

### Known faults

Two cases in state diagrams give a wrong picture instead of an error:

- `a:::name` is read as words. `a:::x --> b` draws one box and no arrow.
- A `note` over several lines with no `end note` takes the rest of the diagram as its words.

## How small it is

- 1,807 lines in `src`, counted with `wc -l`. 1,529 without comment and empty lines. No dependencies.
- It added 0.27 MB to the program that drew the picture above (0.93 MB with it, 0.67 MB without, release build on a Mac, symbols stripped). That includes the code that draws the shapes.
- Reading and placing 36 diagrams took 0.20 ms in the middle and 8.5 ms at most, on one Mac, with text sizes counted by letters. A real font and the drawing add to that.

## How it was tested

23 tests of layout rules and of errors.

And two sets of diagrams from real documentation, beside the Rust library [`merman`](https://crates.io/crates/merman) 0.14.0:

| Diagrams drawn | micro-mermaid, first try | micro-mermaid, after mending | merman |
|---|---|---|---|
| 36 from one project of the same author | 19 | 36, after about 400 more lines | 27 |
| 85 from 12 large public repositories, not seen before | 25 | 71, after 150 more lines | 60 |

Read the first try, not the second: the mending was done against these very diagrams. On documents by strangers it drew 25 of 85 where `merman` drew 60.

Of the 25 first pictures, 22 were judged right and 3 readable with a fault. Of the 71, 62 and 9. The judgement is that of the engine's maker, by eye. The pictures were not compared with Mermaid.js.

## When to use something else

Use [Mermaid.js](https://mermaid.js.org/) or `merman` if you need every kind of diagram, a picture that looks like Mermaid's to the pixel, or one that draws whatever a stranger wrote. Use micro-mermaid if your diagrams are of these three kinds, you draw shapes yourself, and size matters.

micro-mermaid is not part of the Mermaid project and is not endorsed by it.

## Licence

Apache-2.0. See `LICENSE` and `NOTICE`.
