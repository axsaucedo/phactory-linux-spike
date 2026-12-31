// A diagram of GETTING-STARTED.md of ph's plugins, drawn by e2d: e2d test FILE.js, then "size WxH", "wait 500" and "shot FILE.png".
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
stage.height = 900;
box(560, 30, 480, "The agent writes", "plugin.conf and a program", PINK);
box(560, 210, 480, "ph plugins", "", BLUE);
box(560, 390, 480, "ph press, ph NAME", "opens it as you would", BLUE);
box(560, 570, 480, "ph read, ph ls --json", "", BLUE);
box(560, 760, 480, "You", "look and feel", PURPLE);
arrow([[800, 140], [800, 206]], PINK);
arrow([[800, 320], [800, 386]], BLUE); words(820, 338, "no problem listed", BLUE, "left");
arrow([[800, 500], [800, 566]], BLUE); words(820, 518, "its pane is there", BLUE, "left");
arrow([[800, 680], [800, 756]], PURPLE); words(820, 700, "the text is as expected", PURPLE, "left");
arrow([[1040, 265], [1300, 265], [1300, 105], [1044, 105]], PURPLE); words(1320, 170, "text: each problem", PURPLE, "left"); words(1320, 202, "and what to do", PURPLE, "left");
arrow([[1040, 625], [1540, 625], [1540, 65], [1044, 65]], PURPLE); words(1290, 640, "text: what the pane shows, each state", PURPLE);
arrow([[560, 445], [300, 445], [300, 85], [556, 85]], PURPLE); words(280, 250, "text: why it", PURPLE, "right"); words(280, 282, "did not open", PURPLE, "right");
