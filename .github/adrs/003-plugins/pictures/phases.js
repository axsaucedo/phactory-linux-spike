// A diagram of plan/proposed-phase-2.md of ph's plugins, drawn by e2d: e2d test FILE.js, then "size WxH", "wait 500" and "shot FILE.png".
const INK = "#f1eaff", DIM = "#b9a9dd", PURPLE = "#a870ff", BLUE = "#00b0ff", PINK = "#ff5e87";
const put = n => stage.add(n);
const words = (x, y, s, fill = DIM, align = "center", size = 24, weight = 500) => put(text({ x, y, text: s, fontSize: size, fill, align, fontWeight: weight }));
const arrow = (points, color) => {
  put(polyline({ points, stroke: color, strokeWidth: 3 }));
  const [a, b] = points.slice(-2), l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = (b[0] - a[0]) / l, v = (b[1] - a[1]) / l;
  put(polyline({ points: [[b[0] - 16 * u - 9 * v, b[1] - 16 * v + 9 * u], b, [b[0] - 16 * u + 9 * v, b[1] - 16 * v - 9 * u]], stroke: color, strokeWidth: 3 }));
};
const box = (x, y, w, title, more, color) => {
  put(rect({ x, y, width: w, height: 110, radius: 18, fill: "#1a0f2e", stroke: color, strokeWidth: 2.5, glow: 14 }));
  words(x + w / 2, y + (more ? 16 : 36), title, INK, "center", 30, 700); if (more) words(x + w / 2, y + 62, more);
};
stage.width = 1600; stage.background = "#0d0718";
stage.height = 620;
words(260, 24, "PHASE 1: YOU AND YOUR AGENTS", BLUE, "center", 24, 700); words(1070, 24, "PHASE 2: OTHER PEOPLE", PINK, "center", 24, 700);
box(40, 80, 440, "Built", "commands, keys, views, feeds", BLUE);
box(40, 330, 440, "Being built now", "test, restart, who waits", BLUE);
box(580, 80, 440, "1. Add and remove", "with the page and your yes", PURPLE);
box(1120, 80, 440, "2. Update", "shows what changed", PURPLE);
box(1120, 330, 440, "3. For authors", "a start, a test, a promise", PURPLE);
box(580, 330, 440, "4. A list to find them", "", PINK);
arrow([[260, 190], [260, 326]], BLUE);
arrow([[480, 135], [576, 135]], PURPLE); arrow([[1020, 135], [1116, 135]], PURPLE);
arrow([[1340, 190], [1340, 326]], PURPLE); arrow([[1120, 385], [1024, 385]], PINK);
arrow([[260, 440], [260, 540], [1340, 540], [1340, 444]], BLUE); words(800, 555, "the test of a plugin is what an author has to bring", BLUE);
