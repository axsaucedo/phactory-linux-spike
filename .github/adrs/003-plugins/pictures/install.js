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
stage.height = 780;
box(40, 40, 440, "Its address", "a git repository", PINK);
box(580, 40, 440, "A copy, set aside", "nothing in it has run", BLUE);
box(1120, 40, 440, "One page", "what it is and what it does", PURPLE);
box(1120, 330, 440, "You", "read, then type its name", PINK);
box(580, 330, 440, "The plugin runs", "with all your rights", PURPLE);
box(40, 330, 440, "Gone again", "ph plugins remove", BLUE);
box(580, 620, 440, "A file has changed", "it does not run", PINK);
arrow([[480, 95], [576, 95]], BLUE); words(528, 50, "copy", BLUE);
arrow([[1020, 95], [1116, 95]], BLUE); words(1068, 50, "show", BLUE);
arrow([[1340, 150], [1340, 326]], PURPLE); words(1356, 225, "opens over your tab", PURPLE, "left");
arrow([[1120, 385], [1024, 385]], PINK); words(1072, 340, "yes", PINK);
arrow([[580, 385], [484, 385]], BLUE);
arrow([[800, 440], [800, 616]], PINK); words(784, 515, "at each start: is it", PINK, "right"); words(784, 545, "still what you read?", PINK, "right");
arrow([[1020, 675], [1340, 675], [1340, 444]], PURPLE); words(1356, 560, "the page again,", PURPLE, "left"); words(1356, 590, "with what changed", PURPLE, "left");
