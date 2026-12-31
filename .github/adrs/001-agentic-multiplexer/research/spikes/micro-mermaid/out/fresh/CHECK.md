# The 85 fresh blocks, each judged

Every picture of ours and of the library, merman, was opened on 2026-12-26 and compared with its source. For 5 blocks that are the same text as another one, one picture was opened: the pictures are the same bytes.

- **right**: each box, arrow and word is there and can be read. What is not perfect is said.
- **readable with a fault**: all is there, and something makes it hard to read. Every picture drawn at under 65% is here, ours or the library's.
- **wrong**: something says what the source does not, or cannot be read.
- **After** is the engine with what was mended after the test. It does not count for the test.

The arrow heads of all of our pictures were also counted by [a script](../../check/count-heads.py) against the source: none is missing and none is too many, in the first round and in the second.

| Block | Kind | Ours, first time | The library | Ours, after |
|---|---|---|---|---|
| 01-website | sequence | refused: settings above it, `%%{init}%%` | readable with a fault. Small: drawn at 54%. | right |
| 02-website | sequence | refused: settings above it, `%%{init}%%` | readable with a fault. Small: drawn at 59%. | right |
| 03-website | sequence | refused: settings above it, `%%{init}%%` | right | right |
| 04-website | sequence | refused: settings above it, `%%{init}%%` | right | right |
| 05-website | flowchart | right. At 88%. | right | the same picture |
| 06-modelcontextprotocol | sequence | right | right | the same picture |
| 07-modelcontextprotocol | sequence | right | right | the same picture |
| 08-modelcontextprotocol | sequence | right | right | the same picture |
| 09-modelcontextprotocol | sequence | right | right | the same picture |
| 10-modelcontextprotocol | state | refused: a note on a state | right | right. The note stands under its state and not beside it. |
| 11-modelcontextprotocol | sequence | refused: the message `-)` | refused: its list of shapes does not hold `signal-marker` | right. The JSON is centred. |
| 12-backstage | sequence | refused: the message `-)` | refused: its list of shapes does not hold `signal-marker` | right |
| 13-backstage | sequence | refused: the message `-)` | refused: its list of shapes does not hold `signal-marker` | right |
| 14-backstage | flowchart | right. At 82%, for its width. | readable with a fault. Small: drawn at 62%. | the same picture |
| 15-backstage | flowchart | refused: `accTitle` | refused: its list of shapes does not hold `flowchart-literal-label` | right |
| 16-opentelemetry | flowchart | refused: `a:::class` | readable with a fault. Small: drawn at 42%. | right. At 81%, 4 crossings. Yellow and pale brown are dark here, the same in block 17. |
| 17-opentelemetry | flowchart | refused: `a:::class` | right | right |
| 18-opentelemetry | flowchart | refused: the shape `[/ /]` | refused: its list of shapes does not hold `flowchart-cluster-style` | refused: the shape `[/ /]` |
| 19-opentelemetry | flowchart | right | right | the same picture |
| 20-opentelemetry | flowchart | right | right | the same picture |
| 21-argo-cd | sequence | right. "POST" stands alone on a line. | right | the same picture |
| 22-semantic-kernel | block | refused: another kind: block-beta | refused: the trial has block diagrams switched off | refused: another kind |
| 23-semantic-kernel | flowchart | right | right | the same picture |
| 24-semantic-kernel | flowchart | right | right | the same picture |
| 25-semantic-kernel | class | refused: settings above it, between `---` | refused: its list of shapes does not hold `class-html-label` | refused: another kind |
| 26-semantic-kernel | class | refused: settings above it, between `---` | refused: its list of shapes does not hold `class-html-label` | refused: another kind |
| 27-dagster | flowchart | right | right | the same picture |
| 28-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 29-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 30-dagster | flowchart | refused: settings above it, `%%{init}%%` | right | right |
| 31-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | readable with a fault. The heads of 7 arrows lie over each other at one box. |
| 32-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 33-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 34-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 35-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 36-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | readable with a fault. The heads of 6 arrows lie over each other at one box. |
| 37-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 38-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | readable with a fault. The heads of 7 arrows lie over each other at one box. |
| 39-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 40-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 41-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 42-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 43-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 44-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 45-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 46-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 47-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 48-dagster | flowchart | refused: settings above it, `%%{init}%%` | readable with a fault. Light words on a pale grey box, hard to read. | right |
| 49-airflow | sequence | right. At 89%. | readable with a fault. Small: drawn at 44%. | the same picture |
| 50-airflow | flowchart | right. All 22 arrows are there, 1 crossing. "no" stands left of "yes". | readable with a fault. Small: drawn at 49%. | the same picture |
| 51-airflow | sequence | right. One message is in 5 lines. | readable with a fault. Small: drawn at 43%. | the same picture |
| 52-airflow | flowchart | right | right | the same picture |
| 53-airflow | gantt | refused: settings above it, between `---` | **wrong.** The names of the events lie over each other and cannot be read. | refused: another kind |
| 54-electron | gantt | refused: another kind: gantt | right | refused: another kind |
| 55-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 56-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 57-electron | gantt | refused: another kind: gantt | right | refused: another kind |
| 58-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 59-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 60-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 61-electron | gitGraph | refused: another kind: gitGraph | refused: the trial has git graphs switched off | refused: another kind |
| 62-electron | gitGraph | refused: settings above it, between `---` | refused: the trial has git graphs switched off | refused: another kind |
| 63-openai-agents-python | flowchart | refused: `<small>` | refused: its list of shapes does not hold `flowchart-literal-label` | readable with a fault. The small words are as large as the names, so the author's lines run together. |
| 64-openai-agents-python | sequence | right | readable with a fault. Small: drawn at 64%. | the same picture |
| 65-openai-agents-python | flowchart | refused: `a:::class` | refused: its list of shapes does not hold `flowchart-node-style` | right. Bold words are plain, and a line says so. |
| 66-openai-agents-python | flowchart | refused: `a:::class` | refused: its list of shapes does not hold `flowchart-node-style` | right. As 65. |
| 67-openai-agents-python | flowchart | refused: `<small>` | refused: its list of shapes does not hold `flowchart-literal-label` | readable with a fault. The small words are as large as the names, so the author's lines run together. |
| 68-openai-agents-python | sequence | right | readable with a fault. Small: drawn at 64%. | the same picture |
| 69-cilium | sequence | right. One message is in 4 short lines. | readable with a fault. Small: drawn at 61%. | the same picture |
| 70-cilium | flowchart | refused: a `:` in the name of a box | right | right |
| 71-cilium | flowchart | refused: a label over more than one line | refused: its list of shapes does not hold `flowchart-literal-label` | readable with a fault. The indent of the YAML is lost, and its lines are centred. |
| 72-cilium | flowchart | readable with a fault. The author's own lines run together: a name and what it is look like one text of 8 lines. | right | the same picture |
| 73-cilium | flowchart | right. The order is another than written, and it is clear. | right | the same picture |
| 74-cilium | flowchart | readable with a fault. The same, in boxes of up to 7 lines. | readable with a fault. Small: drawn at 53%. | the same picture |
| 75-cilium | flowchart | readable with a fault. The same, in boxes of up to 8 lines. | readable with a fault. Small: drawn at 55%. | the same picture |
| 76-docs | flowchart | right | right | the same picture |
| 77-docs | flowchart | refused: Markdown in a label | right | right |
| 78-docs | flowchart | refused: Markdown in a label | refused: its list of shapes does not hold `flowchart-literal-label` | right |
| 79-docs | flowchart | refused: Markdown in a label | right | right |
| 80-docs | flowchart | refused: Markdown in a label | refused: its list of shapes does not hold `flowchart-cluster-title-text` | right |
| 81-docs | flowchart | refused: Markdown in a label | refused: its list of shapes does not hold `flowchart-cluster-title-text` | right |
| 82-docs | state | right | right | the same picture |
| 83-docs | flowchart | refused: Markdown in a label | right | right |
| 84-docs | flowchart | refused: Markdown in a label | refused: its list of shapes does not hold `flowchart-cluster-title-text` | right. The arrow back to the ledger runs close to the border of the group. |
| 85-docs | flowchart | refused: Markdown in a label | refused: its list of shapes does not hold `flowchart-literal-label` | right. At 75%. |
