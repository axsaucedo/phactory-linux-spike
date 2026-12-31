/* ======================================================================
   What the daemon would hold: panes, tabs, spaces. All names are made up.
   ====================================================================== */
const RANK = { blocked: 6, error: 5, done: 4, working: 3, unknown: 2, idle: 1, none: 0 };
const clock = () => performance.now() / 1000;
const isAgent = p => p.prog === "claude" || p.prog === "codex";
const ago = s => s < 45 ? "now" : s < 3600 ? Math.max(1, Math.floor(s / 60)) + "m" : s < 86400 ? Math.floor(s / 3600) + "h" : Math.floor(s / 86400) + "d";

// [folder, program, state, minutes in it, context %, branch, prompt, message, what it did]
const AG = {
  price:   ["price-svc", "claude", "working", 4, 62, "fix-tax-rounding", "round tax per line, then fix the tests", "", ["Read(src/tax/lines.ts)", "Edit(src/tax/lines.ts) +14 -6", "Bash(npm test tax) 41 passed, 2 failed"]],
  cart:    ["cart-ui", "codex", "idle", 22, 31, "main", "why does the drawer lose focus?", "", ["Read drawer.tsx, focus.ts", "The trap is set before the drawer is in the page."]],
  pay:     ["payments", "claude", "done", 6, 48, "retry-webhooks", "add a retry with backoff to the webhook sender", "Retries added, 18 tests pass", ["Edit(src/webhook/send.ts) +52 -9", "Bash(npm test webhook) 18 passed"]],
  mail:    ["receipts", "codex", "working", 11, 20, "new-template", "move the receipt mail to the new template", "", ["Read templates/receipt.html", "Edited 3 files +88 -120"]],
  stock:   ["stock-sync", "claude", "blocked", 9, 71, "batch-import", "import the stock file in batches", "run make migrate?", ["Read(jobs/import.py)", "Edit(jobs/import.py) +37 -12"], "make migrate"],
  rank:    ["ranking", "codex", "working", 17, 55, "click-model", "train on last week's clicks and compare", "", ["Ran python compare.py --week 50", "nDCG 0.412 before, 0.437 after"]],
  index:   ["indexer", "claude", "working", 2, 12, "main", "find out why the rebuild takes 40 minutes", "", ["Bash(py-spy record ...)", "Read(indexer/merge.py)"]],
  syn:     ["synonyms", "claude", "idle", 65, 80, "main", "list synonyms nobody has used this year", "", ["Bash(python usage.py --since 1y)", "214 of 1,930 synonyms had no hits."]],
  deploy:  ["deploy-bot", "claude", "error", 14, 44, "canary", "roll the canary to 10%", "API error, retried 10 times", ["Bash(./canary status)", "Read(deploy/canary.yaml)"]],
  tf:      ["terraform", "codex", "blocked", 3, 27, "eu-bucket", "add the backup bucket", "apply this plan?", ["Ran terraform plan", "Plan: 3 to add, 0 to change, 0 to destroy."], "terraform apply"],
  tide:    ["tide-app", "claude", "idle", 180, 38, "main", "draw the tide as a curve", "", ["Edit(src/chart.ts) +61 -20", "The curve is on the home page now."]],
  a11y:    ["cart-ui", "claude", "working", 7, 34, "a11y", "go through the checkout with a screen reader in mind", "", ["Read(src/form/*.tsx)", "Edit(src/form/field.tsx) +9 -3"]],
  load:    ["load-test", "claude", "working", 31, 66, "main", "find the request rate where checkout breaks", "", ["Bash(k6 run ramp.js)", "p95 is 480 ms at 900 requests a second."]],
  docs:    ["handbook", "codex", "done", 25, 18, "api-guide", "write the guide for the webhook API", "Draft is in docs/webhooks.md", ["Edited docs/webhooks.md +140"]],
  feat:    ["features", "codex", "working", 1, 9, "main", "add recency as a feature", "", ["Read features/base.py"]],
  evals:   ["evals", "claude", "done", 2, 58, "gold-set", "label the new gold set with the rubric", "300 queries labelled, 12 unsure", ["Bash(python label.py --n 300)", "Write(gold/week50.jsonl)"]],
  lead:    ["release", "claude", "working", 1, 23, "main", "get 4.2 out: start whoever you need in this space", "", ["Read(RELEASE.md)", "Bash(ph new --space release -c ~/shop/changelog claude)"]],
  change:  ["changelog", "claude", "working", 0, 8, "4.2", "write the 4.2 changelog from the merged pull requests", "", ["Bash(gh pr list --state merged)"]],
  smoke:   ["smoke-test", "codex", "working", 0, 6, "4.2", "run the smoke tests against staging", "", ["Ran make smoke ENV=staging"], "make reset-staging"],
  regex:   ["~", "claude", "working", 0, 3, "no repository", "explain this regex: ^(?!-)[a-z0-9-]{1,63}$", "", []],
  alerts:  ["alerts", "claude", "working", 5, 41, "main", "drop alerts nobody has acted on", "", ["Read(alerts/*.yaml)", "Bash(python acted.py --days 90)"]],
};
const SH = {
  test: ["price-svc", "sh", ["dim|~/shop/price-svc ❯ npm run dev", "", "ok|  ready in 412 ms", "  local  http://localhost:5173/", "dim|  10:42:07 page reload src/tax/lines.ts"], true],
  vim:  ["price-svc", "nvim", ["dim|  1 " + "import { lines } from './lines'", "dim|  2", "  3 export function tax(order) {", "  4   return lines(order)", "  5     .map(l => round(l.net * l.rate))", "  6     .reduce((a, b) => a + b, 0)", "  7 }", "dim|~", "dim|~", "mode| NORMAL  src/tax/index.ts        5:12"]],
  logs: ["cluster", "sh", ["dim|~/ops/cluster ❯ kubectl logs -f checkout-7d9", "10:41:58 GET /cart 200 12ms", "10:41:59 POST /pay 200 88ms", "10:42:01 GET /cart 200 9ms", "warn|10:42:03 POST /pay 502 2004ms", "10:42:05 GET /health 200 1ms"], true],
  note: ["notes", "nvim", ["# this week", "", "- tax rounding, then the canary", "- ask about the click model", "", "dim|~", "mode| NORMAL  week.md                1:1"]],
  gpu:  ["ranking", "sh", ["dim|~/search/ranking ❯ watch gpustat", "", "[0] 71C  98%  22.1 / 24.0 GB", "[1] 69C  97%  21.8 / 24.0 GB"], true],
};

// an earlier turn, so a pane looks like somebody has worked in it; temporary ones start empty
const PAST = [
  ["look around and tell me how this is laid out", "Explored 23 files", "The entry point is src/main. Config is read once at start,|and most of the logic sits in 3 modules.", "are the tests any good?", "Ran the tests, 212 passed in 8.4 s", "They cover the happy path well. Nothing checks what happens|when the other side is slow or returns half an answer."],
  ["what changed here since last week?", "Read the log, 14 commits", "Mostly the new retry code. 2 commits touch the public API,|and one of them renames a field without a fallback.", "put the fallback back", "Edited 1 file +6 -1", "Done. Old clients can read both names now."],
  ["start with the smallest thing that could work", "Read 6 files", "I'd change one function and leave the rest. That's about|30 lines, and we can see from it if the idea holds.", "ok, go", "Edited 2 files +31 -4", "It holds for the 3 cases you gave me. I haven't tried it|on the full set yet."],
];
function past(p) { if (p.key === "regex" || p.key === "change" || p.key === "smoke" || p.key === "lead") return []; const h = PAST[[...p.dir].reduce((a, c) => a + c.charCodeAt(0), 0) % 3], cx = p.prog === "codex", d = cx ? "• " : "⏺ ", say = s => s.split("|").map((x, i) => "dim|" + (i ? "  " : d) + x); return ["dim|" + (cx ? "› " : "> ") + h[0], "", "dim|" + d + h[1], ...say(h[2]), "", "dim|" + (cx ? "› " : "> ") + h[3], "", "dim|" + d + h[4], ...say(h[5])]; }

class World {
  constructor() { this.panes = {}; this.tabs = {}; this.spaces = []; this.n = 0; this.tn = 0; this.sn = 0; }
  agent(k) { const a = AG[k], id = "p" + ++this.n; this.panes[id] = { id, key: k, dir: a[0], prog: a[1], st: a[2], at: clock() - a[3] * 60, ctx: a[4], branch: a[5], ask: a[6], msg: a[7], acts: a[8], cmd: a[9], seq: a[3], typed: "" }; return id; }
  shell(k) { const a = SH[k], id = "p" + ++this.n; this.panes[id] = { id, dir: a[0], prog: a[1], st: "none", at: clock() - 3600, body: a[2], run: a[3], typed: "" }; return id; }
  fresh(dir) { const id = "p" + ++this.n; this.panes[id] = { id, dir, prog: "sh", st: "none", at: clock(), body: [], typed: "", born: performance.now() }; return id; }
  tab(space, name, root) { const id = "t" + ++this.tn; this.tabs[id] = { id, name, root, focus: leaves(root)[0], zoom: null }; space.tabs.push(id); return id; }
  space(name, o) { const s = { id: "s" + ++this.sn, name, tabs: [], temp: false, parked: false, ...o }; this.spaces.push(s); return s; }
  live() { return this.spaces.filter(s => !s.parked); }
  sp(id) { return this.spaces.find(s => s.id === id); }
  spaceOf(tab) { return this.spaces.find(s => s.tabs.includes(tab)); }
  tabOf(pane) { return Object.values(this.tabs).find(t => leaves(t.root).includes(pane)); }
  panesOf(s) { return s.tabs.flatMap(t => leaves(this.tabs[t].root)).map(p => this.panes[p]); }
  // blocked first, then error and done not yet seen, oldest first: the order C-a N uses today
  waiting() { return this.live().flatMap(s => this.panesOf(s)).filter(p => RANK[p.st] >= 4 && !p.seen).sort((a, b) => (b.st === "blocked") - (a.st === "blocked") || a.at - b.at); }
  counts(ps) { const c = {}; for (const p of ps) if (isAgent(p)) c[p.st] = (c[p.st] || 0) + 1; return c; }
  set(p, st, msg) { p.st = st; p.seen = false; p.at = clock(); p.msg = msg || ""; }
}
// a tab is a tree of splits: "p1" or [direction, share of the first, a, b]
const leaves = n => typeof n === "string" ? [n] : [...leaves(n[2]), ...leaves(n[3])];
const swapLeaf = (n, id, to) => typeof n === "string" ? (n === id ? to : n) : [n[0], n[1], swapLeaf(n[2], id, to), swapLeaf(n[3], id, to)];
function dropLeaf(n, id) { if (typeof n === "string") return n === id ? null : n; const a = dropLeaf(n[2], id), b = dropLeaf(n[3], id); return !a ? b : !b ? a : [n[0], n[1], a, b]; }
function rects(n, x, y, w, h, out) {
  if (typeof n === "string") { out[n] = { x, y, w, h }; return out; }
  if (n[0] === "h") { const a = Math.round(w * n[1]); rects(n[2], x, y, a, h, out); rects(n[3], x + a, y, w - a, h, out); }
  else { const a = Math.round(h * n[1]); rects(n[2], x, y, w, a, out); rects(n[3], x, y + a, w, h - a, out); }
  return out;
}

const WORLDS = {
  one() { const w = new World(), s = w.space("main"); w.tab(s, "price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]); return w; },
  day() {
    const w = new World(); let s = w.space("checkout");
    w.tab(s, "price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]);
    w.tab(s, "payments", ["h", .5, w.agent("pay"), w.agent("mail")]); w.tab(s, "editor", w.shell("vim"));
    s = w.space("search"); w.tab(s, "stock-sync", w.agent("stock")); w.tab(s, "ranking", ["h", .6, w.agent("rank"), ["v", .6, w.agent("index"), w.shell("gpu")]]);
    s = w.space("ops"); w.tab(s, "canary", ["h", .55, w.agent("deploy"), w.shell("logs")]); w.tab(s, "notes", w.shell("note"));
    return w;
  },
  floor() {
    const w = new World(); let s = w.space("checkout");
    w.tab(s, "price-svc", ["h", .56, w.agent("price"), ["v", .55, w.agent("cart"), w.shell("test")]]);
    w.tab(s, "payments", ["h", .5, w.agent("pay"), w.agent("mail")]); w.tab(s, "quality", ["h", .5, w.agent("a11y"), w.agent("load")]); w.tab(s, "editor", w.shell("vim"));
    s = w.space("search"); w.tab(s, "stock-sync", w.agent("stock")); w.tab(s, "ranking", ["h", .6, w.agent("rank"), ["v", .6, w.agent("index"), w.shell("gpu")]]); w.tab(s, "evals", ["h", .5, w.agent("evals"), ["v", .5, w.agent("feat"), w.agent("syn")]]);
    s = w.space("ops"); w.tab(s, "canary", ["h", .55, w.agent("deploy"), w.shell("logs")]); w.tab(s, "infra", ["h", .5, w.agent("tf"), w.agent("alerts")]); w.tab(s, "notes", w.shell("note"));
    s = w.space("side"); w.tab(s, "tide-app", w.agent("tide")); w.tab(s, "handbook", w.agent("docs"));
    return w;
  },
};
