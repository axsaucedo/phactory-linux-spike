# Recording and dump format (shared by every replayer)

## Recording: `rec/<name>/`

- `stream.bin`: the raw bytes the program wrote to its terminal, in order.
- `events.tsv`: one event per line, tab separated, sorted by byte offset. The first line is always `0	init	120 40`.
  - `<offset>	resize	<cols> <rows>`: after feeding bytes `[0, offset)`, resize the terminal.
  - `<offset>	cp	<label>`: after feeding bytes `[0, offset)`, dump the screen as checkpoint number k (k counts cp events from 0, in file order).
  - The last line is always a `cp` at the end of the stream.
  - When a resize and a cp share an offset, apply them in file order.
- `timing.tsv` (optional): `<offset>	<seconds since start>` per chunk. Replayers ignore it.

## Replayer CLI

```
<replayer> dump <recdir> <outdir>      # writes <outdir>/<k>.json for every cp
<replayer> bench <recdir> <n>          # feeds stream.bin n times into one fresh terminal (no resizes), prints "MBps <float>"
<replayer> scroll <file> <cols> <rows> <scrollback>   # feeds the file once with that scrollback limit, then sleeps 0 and exits (for max RSS)
<replayer> roundtrip <recdir> <outdir> # at the final cp: serialise the screen to bytes, write <outdir>/serial.bin, feed it to a fresh terminal of the same size, write <outdir>/rt.json; if no serialiser, print "no-serialiser" and exit 3
```

Scrollback limit for `dump` and `bench`: 10000 lines.

## Dump: `<k>.json`

```json
{"cols":120,"rows":40,"cursor":[row,col],"lines":["...", ...],"attrs":[["fg|bg|flags", ...], ...],"history":12}
```

- `lines`: exactly `rows` strings, visible screen only, top to bottom. For each cell, append its text (base char plus any combining chars); for the trailing spacer cell of a wide char append nothing; an empty cell is a space. Strip trailing spaces.
- `attrs`: optional. One list per row, one string per cell (spacer cells included, give them the wide char's attrs). `fg` and `bg`: `d` default, `i<n>` palette index 0-255, `r<rrggbb>` truecolor hex lowercase. `flags`: letters in this order, only those set: `b` bold, `f` faint, `i` italic, `u` underline, `r` inverse. Example `i1|d|bu`.
- `cursor`: zero based [row, col].
- `history`: number of scrollback lines above the screen, if known, else null.
