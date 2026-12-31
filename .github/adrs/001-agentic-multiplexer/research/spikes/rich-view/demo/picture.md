# A page with a picture

This page shows what our own renderer does with a file that is not `adrs/features.md`. The picture below is a PNG beside this file.

![How a file gets to the screen](how.png)

## Things to try

1. Drag over this sentence. It lights up as you go, and it is on your clipboard when you let go.
2. Click twice on a word, or three times for the line.
3. Press `/`, type `renderer`, then Enter, and go on with `n`.
4. Click [this link to the notes further down](#leave-a-note), or [the feature list](../../../../../../../adrs/features.md). Backspace goes back.
5. This one leaves ph and opens your browser: [ghostty.org](https://ghostty.org).

- [x] Ticks from Markdown show
- [ ] They can't be clicked here, since the file is only read
  - A list in a list
  - *Italic*, **bold**, ~~struck out~~ and `code`

> A quote looks like this. It can be long, and then it wraps inside of its bar as you would think it does.

```rust
// Code keeps its spaces. It has one colour, since we have no highlighter.
fn main() {
    println!("hello from a picture");
}
```

## Leave a note

Click a paragraph and press `c`. Write something, press Enter, and close the page with `q`. The note is printed with the line of the file it is about.

| Left | Middle | Right |
|:---|:---:|---:|
| a | b | 1 |
| a longer cell that has to wrap when the window is narrow, or not when it is wide | b | 1,000 |

Other letters come from the system: Ω, 漢字, עברית, 🎉.
