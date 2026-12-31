# The 36 pictures of kaos, each looked at

Every picture was opened on 2026-12-26 and compared with its source: each box, each arrow with its words and its direction, each group with its members. After the last change of the engine all 36 were looked at once more, at a smaller size for most, and nothing new was found.

- **Source**: boxes, arrows and groups, counted in the text by a small script that shares nothing with the engine.
- **Engine**: boxes and arrows among the shapes that it returned. An arrow with two heads counts once, and a line without a head counts too.
- **Eyes**: boxes, arrows and groups, counted in the picture.
- In a sequence the boxes are the participants and the arrows are the messages.
- **Size**: 100% is letters of 14. **Cross**: how often arrows cross.

The checker of the crate also looks for words that are cut off, words over words, and arrows through boxes, words or titles. It finds none in the 36.

| Block | Source | Engine | Eyes | Size | Cross | Faults seen and mended | Still not good |
|---|---|---|---|---|---|---|---|
| 01-instructions | 3, 2, 0 | 3, 2 | 3, 2, 0 | 100% | 0 | None. | Nothing. |
| 02-readme | 6, 5, 2 | 6, 5 | 6, 5, 2 | 100% | 0 | An arrow ran through a title, and arrows crossed twice. Mended: the title is beside them and none cross. | The controllers stand in another order than written. |
| 03-authorization | 8, 3, 2 | 8, 3 | 8, 3, 2 | 100% | 0 | Was refused, for `~~~` and `<-->`. Drawn, "Part 5" dimmed and dashed. | The box "KAOS Operator" has nothing to hold it and stands alone on the left, as written. |
| 04-authorization | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | Had no colours. The red dashed arrow and the green ones are there. | Nothing. |
| 05-authorization | 6, 6, 0 | 6, 6 | 6, 6, 0 | 68% | 0 | A line began with a lone dot. Mended. | Small: drawn at 68%. The words fill their diamond nearly to its edge. |
| 06-authorization | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | Had no colours. Mended. | Nothing. |
| 07-authorization | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | Had no grey, so all seemed to take part. bob and autobot are dimmed. | Nothing. |
| 08-authorization | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | The same. Only bob and researcher stand out. | Nothing. |
| 09-authorization | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | The same. Only autobot and model-api stand out. | Nothing. |
| 10-authorization | 9, 9, 3 | 9, 9 | 9, 9, 3 | 100% | 0 | Was refused, for `direction` and `<-->`. 2 dashed arrows crossed. Mended. The grey lines were too dark, and are lighter. | 3 dashed arrows run close beside each other. |
| 11-authorization | 4, 3, 1 | 4, 3 | 4, 3, 1 | 97% | 0 | Was refused, for `direction`. A line began with a lone dot. Mended. | Nothing. |
| 12-authorization | 6, 6, 0 | 6, 6 | 6, 6, 0 | 86% | 0 | None. | Drawn at 86%. |
| 13-authorization | 9, 10, 3 | 9, 10 | 9, 10, 3 | 100% | 1 | Was refused, for `direction`. 3 crossings became 1. | Arrows 0 and 4 still cross once. It is long, 1,059 high, and the groups stand in steps. |
| 14-authorization | 3, 2, 0 | 3, 2 | 3, 2, 0 | 100% | 0 | None. | Nothing. |
| 15-autonomous-agent | 6, 6, 0 | 6, 6 | 6, 6, 0 | 100% | 0 | Had no colours. Mended. | The diamond is flat and wide. |
| 16-autonomous-agent | 6, 5, 3 | 6, 5 | 6, 5, 3 | 70% | 0 | Had no colours, and the yellow box first came out brown with grey words. Mended. | Small: drawn at 70%. |
| 17-custom-agent | 3, 6, 0 | 3, 6 | 3, 6, 0 | 100% | 0 | None. The note is there too. | Nothing. |
| 18-custom-mcp-server | 4, 8, 0 | 4, 8 | 4, 8, 0 | 100% | 0 | None. | Nothing. |
| 19-fastmcp-codemode | 5, 4, 0 | 5, 4 | 5, 4, 0 | 100% | 0 | None. | Nothing. |
| 20-kaos-monkey | 7, 6, 0 | 7, 6 | 7, 6, 0 | 77% | 0 | None. | Drawn at 77%. |
| 21-memory | 5, 5, 0 | 5, 5 | 5, 5, 0 | 100% | 0 | None. | Nothing. |
| 22-multi-agent-telemetry | 5, 6, 0 | 5, 6 | 5, 6, 0 | 100% | 0 | None. | Nothing. |
| 23-unified-mcp-gateway | 5, 4, 0 | 5, 4 | 5, 4, 0 | 100% | 0 | None. | Nothing. |
| 24-concepts | 5, 3, 3 | 5, 3 | 5, 3, 3 | 100% | 0 | None. | Nothing. |
| 25-gateway-api | 7, 4, 2 | 7, 4 | 7, 4, 2 | 100% | 0 | An arrow ran through the title "User Namespace". Mended. | Nothing. |
| 26-memory-architecture | 5, 4, 2 | 5, 4 | 5, 4, 2 | 100% | 0 | A line began with a lone "+". Mended. | The words of the storage take 6 lines. |
| 27-overview | 15, 10, 3 | 15, 10 | 15, 10, 3 | 75% | 0 | The title was in 5 lines with an arrow through all. It is in 3 between two arrows, and the author wrote 2. | Drawn at 75%. |
| 28-overview | 6, 5, 0 | 6, 5 | 6, 5, 0 | 100% | 0 | None. | 4 arrows leave the box "Agent" close together. |
| 29-a2a-tasks | 7, 10, 0 | 7, 10 | 7, 10, 0 | 100% | 0 | Was refused, a state diagram. 5 states, a dot for the start and a ring for the end. | The 3 arrows to the end share its one point. |
| 30-agentic-loop | 5, 5, 0 | 5, 5 | 5, 5, 0 | 100% | 0 | None. | Nothing. |
| 31-autonomous | 12, 16, 0 | 12, 16 | 12, 16, 0 | 100% | 0 | None. | Nothing. |
| 32-mcp-tools | 2, 1, 2 | 2, 1 | 2, 1, 2 | 100% | 0 | None. | Nothing. |
| 33-overview | 11, 6, 3 | 11, 6 | 11, 6, 3 | 98% | 0 | An arrow through a title, titles in 3 lines, a bullet alone on its line, 1 crossing, and an empty space that made all of it small. Mended: 98% and not 75%. | Lines such as "Native tool calling" are broken in 2. |
| 34-overview | 6, 6, 0 | 6, 6 | 6, 6, 0 | 99% | 0 | 2 crossings of the arrows there and back. Mended. | The arrows to and from "Envoy Gateway" stand close. |
| 35-walkthrough-auth | 6, 6, 0 | 6, 6 | 6, 6, 0 | 99% | 0 | The same. Mended. | The same. |
| 36-server-readme | 11, 10, 1 | 11, 10 | 11, 10, 1 | 95% | 0 | None. | Drawn at 95%. |
