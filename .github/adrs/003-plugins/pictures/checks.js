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
stage.height = 760;
box(40, 40, 440, "30 workflows", "drive the real ph", BLUE);
box(580, 40, 440, "Fresh agents", "write a plugin from the page", PINK);
box(1120, 40, 440, "Real tools", "eight run as plugins", PINK);
box(580, 310, 440, "The plugin system", "", PURPLE);
box(40, 580, 440, "ph itself", "refuses wrong rows and lines", BLUE);
box(580, 580, 440, "A plugin of yours", "", PURPLE);
box(1120, 580, 440, "Its author", "gives it a test", PINK);
arrow([[260, 150], [260, 345], [576, 345]], BLUE); words(410, 300, "it does as written", BLUE);
arrow([[800, 150], [800, 306]], PINK); words(816, 210, "it can be learned", PINK, "left");
arrow([[1340, 150], [1340, 345], [1024, 345]], PINK); words(1190, 300, "it is enough", PINK);
arrow([[800, 420], [800, 576]], PURPLE); words(816, 480, "carries", PURPLE, "left");
arrow([[480, 635], [576, 635]], BLUE); words(260, 710, "catches wrong form", BLUE);
arrow([[1120, 635], [1024, 635]], PINK); words(1340, 710, "only that catches wrong facts", PINK);
