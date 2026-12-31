/* ======================================================================
   One space, at 3 sizes and in 4 moments. We only show words that an agent
   gives us: Claude Code says what it's doing and what it asks, and titles
   its session. Codex only gives its state.
   ====================================================================== */
const TOPIC = { price: "Round tax per line", pay: "Webhook retry with backoff", stock: "Import stock in batches", index: "Why the rebuild takes 40 minutes", syn: "Unused synonyms", deploy: "Canary to 10%", tide: "Tide as a curve", a11y: "Checkout with a screen reader", load: "Where checkout breaks", evals: "Label the gold set", alerts: "Alerts nobody acts on" };
const NOW = { price: "Running the tax tests", pay: "Editing src/webhook/send.ts", stock: "Reading jobs/import.py", index: "Profiling the merge step", syn: "Counting hits per synonym", deploy: "Checking the canary", tide: "Editing src/chart.ts", a11y: "Reading src/form", load: "Running k6 at 900 a second", evals: "Labelling 300 queries", alerts: "Reading alerts/*.yaml" };
const ASKS = { stock: ["approve Bash: make migrate", "make migrate"], evals: ["answer: Drop the 12 unsure ones? (Yes · No)", ""], tf: ["", "terraform apply"], rank: ["", "python train.py --full"], cart: ["", "npm run test:e2e"], deploy: ["approve Bash: ./canary rollback", "./canary rollback"] };
const words = p => p.st === "blocked" ? p.msg || "wants a permission" : p.st === "error" ? "stopped with an error" : p.st === "done" ? "finished" : p.st === "working" ? p.now || "" : "";
const topic = p => p.temp ? p.ask : TOPIC[p.key] || "";

// who is in which state, and for how many minutes. Everybody else is working, or idle when listed in QUIET.
const QUIET = { cart: 22, syn: 65, tide: 180, docs: 95 };
const MOMENTS = {
  normal: ["an ordinary moment", { stock: ["blocked", 9], pay: ["done", 6] }],
  many: ["several blocked at once", { stock: ["blocked", 9], evals: ["blocked", 5], tf: ["blocked", 3], cart: ["blocked", 1], pay: ["done", 6] }],
  away: ["back after an hour", { stock: ["blocked", 52], tf: ["blocked", 31], deploy: ["error", 44], pay: ["done", 57], evals: ["done", 38], cart: ["done", 25], index: ["done", 12] }],
  quiet: ["nobody waits", {}],
};
const SIZES = {
  three: ["3 panes", w => { const s = w.space("main"); w.tab(s, "price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]); }],
  nine: ["9 tabs", w => {
    const s = w.space("main"), t = (n, r) => w.tab(s, n, r); t("price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]); t("payments", ["h", .5, w.agent("pay"), w.agent("mail")]); t("editor", w.shell("vim")); t("stock-sync", w.agent("stock"));
    t("ranking", ["h", .6, w.agent("rank"), w.shell("gpu")]); t("evals", w.agent("evals")); t("canary", ["h", .55, w.agent("deploy"), w.shell("logs")]); t("infra", w.agent("tf")); t("notes", w.shell("note"));
  }],
  floor: ["22 panes", w => {
    const s = w.space("main"), t = (n, r) => w.tab(s, n, r), three = (a, b, c) => ["h", .5, a, ["v", .5, b, c]]; t("price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]); t("payments", three(w.agent("pay"), w.agent("mail"), w.agent("docs"))); t("quality", three(w.agent("a11y"), w.agent("load"), w.shell("vim")));
    t("stock-sync", three(w.agent("stock"), w.agent("feat"), w.agent("syn"))); t("ranking", three(w.agent("rank"), w.agent("index"), w.shell("gpu"))); t("canary", three(w.agent("deploy"), w.agent("tf"), w.shell("logs"))); t("evals", three(w.agent("evals"), w.agent("alerts"), w.shell("note"))); t("tide-app", w.agent("tide"));
  }],
};
function makeWorld(size, moment) {
  const w = new World(); SIZES[size][1](w); const M = MOMENTS[moment][1];
  for (const p of Object.values(w.panes)) if (isAgent(p)) {
    const m = M[p.key] || (QUIET[p.key] ? ["idle", QUIET[p.key]] : ["working", p.st === "working" ? AG[p.key][3] : 2 + p.key.length]), ask = ASKS[p.key] || ["", ""];
    p.st = m[0]; p.at = clock() - m[1] * 60; p.now = NOW[p.key] || ""; p.cmd = m[0] === "blocked" ? ask[1] : ""; p.msg = m[0] === "blocked" ? ask[0] : m[0] === "error" ? "stopped with an error" : "";
  }
  return w;
}
