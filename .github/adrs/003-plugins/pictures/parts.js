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
stage.height = 820;
box(40, 340, 360, "plugin.conf", "what this plugin offers", PINK);
box(600, 40, 400, "Its command", "a program in your pane", PURPLE);
box(600, 240, 400, "Its view", "a program in a pane of its own", PURPLE);
box(600, 440, 400, "Its feed", "a program that stays on", PURPLE);
box(1180, 340, 380, "ph", "sidebar, status line, rows", BLUE);
box(1180, 670, 380, "You", "keys and answers", PINK);
arrow([[220, 340], [220, 95], [596, 95]], PINK); words(410, 56, "ph NAME", PINK);
arrow([[400, 380], [500, 380], [500, 295], [596, 295]], PINK); words(490, 250, "key, opens", PINK);
arrow([[400, 410], [500, 410], [500, 495], [596, 495]], PINK); words(490, 520, "feed", PINK);
arrow([[1000, 295], [1090, 295], [1090, 370], [1176, 370]], PURPLE); words(1110, 250, "draws its pane", PURPLE);
arrow([[1000, 480], [1130, 480], [1130, 420], [1176, 420]], PURPLE); words(1096, 500, "words, as lines", PURPLE);
arrow([[1230, 450], [1230, 590], [800, 590], [800, 554]], BLUE); words(1010, 602, "what happens in ph", BLUE);
arrow([[1330, 450], [1330, 666]], BLUE); words(1316, 610, "shows", BLUE, "right");
arrow([[1430, 670], [1430, 454]], PINK); words(1446, 610, "keys", PINK, "left");
