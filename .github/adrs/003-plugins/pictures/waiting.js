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
const X = [200, 600, 1000, 1400];
["The list of jobs", "The feed", "ph", "You"].forEach((n, i) => { put(polyline({ points: [[X[i], 120], [X[i], 880]], stroke: "#4a3a70", strokeWidth: 2 })); put(rect({ x: X[i] - 150, y: 40, width: 300, height: 80, radius: 16, fill: "#1a0f2e", stroke: [PURPLE, PINK, BLUE, PINK][i], strokeWidth: 2.5, glow: 12 })); words(X[i], 62, n, INK, "center", 28, 700); });
const step = (y, a, b, s, c) => { arrow([[X[a], y], [X[b] + (b > a ? -4 : 4), y]], c); words((X[a] + X[b]) / 2, y - 38, s, c); };
step(190, 1, 0, "looks", PINK); step(265, 0, 1, "a job asks something", PURPLE);
step(340, 1, 2, "a row: it waits", PINK); step(415, 2, 3, "sidebar, count, notice", BLUE);
step(510, 3, 2, "C-a N", PINK);
put(rect({ x: 810, y: 550, width: 380, height: 90, radius: 14, fill: "#241540", stroke: BLUE, strokeWidth: 2 })); words(1000, 562, "opens a tab, and only now", INK); words(1000, 598, "starts the job's program", INK);
step(710, 2, 3, "the question", BLUE); step(785, 3, 2, "your answer, typed there", PINK);
