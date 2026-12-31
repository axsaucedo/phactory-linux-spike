# The owner's notes on the page of the 36 kaos diagrams

Read in ph view on 2026-12-26. His words, as typed, each with the line of `KAOS.md` it hangs on.

```
.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/KAOS.md:58: Error
    > Ours
.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/KAOS.md:159: why do we have these refused notes?
    > Refused
.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/KAOS.md:295: error
    > Ours
.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/KAOS.md:350: error
    > Ours
.github/adrs/001-agentic-multiplexer/research/spikes/micro-mermaid/KAOS.md:372: hey there's quite a few errors. fix it before you show me again. and check before you show me again
    > kaos-12-authorization

```

What he saw: for 5 blocks our engine's picture is its refusal (the source with a line saying what is not drawn), and for 9 the library has none. I had built the page by script and not looked at it. Owed: all 36 drawn by ours, every picture looked at, before he is shown again.

## His decision, 2026-12-26, word for word

> let's call it micro-mermaid. i think this is good, adn we can be explicit that we only support those diagrams. i think we can say that we could support the rest but chose to leave them out for now. and mention the lines of code. Let's add some robustness where maybe we ignore osme ofhtose strange chars and jsut render still (where impact is not clearly significant). maybe. maybe not because it could be magic that is not desired. But yes this sounds good. let's release it as its own project. Empahasie the word rust. Proceed with this one. 3. yes put it in ph view, but kick off the work to release it. and then we can explore if i need to create a crates accoutn or whatever.

Decided: the name is micro-mermaid. It says plainly that it draws flowcharts, sequences and state diagrams only, that the rest could be supported and was left out for now, and how many lines it is. It is released as its own project, with the word Rust in front. It goes into ph view. Not decided by him: how forgiving it is with what it does not know ("maybe. maybe not because it could be magic that is not desired"). Publishing, and an account at crates.io, are his and come later.
