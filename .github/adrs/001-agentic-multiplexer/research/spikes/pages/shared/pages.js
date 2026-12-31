// The behaviour of our pages: a review he answers, and code with notes. Content is plain HTML from any Markdown
// tool, plus the tags below. A content change never touches this file, and `test.py` drives it in a browser.
//
//   <review-page key old name round>   key: where his answers are kept. Never change it. old: a key we only read.
//   <review-section id tick closed>    "## Title", an intro, then cards. closed: a folded list of rows.
//   <review-card id was>               "### 6. Title", "> what we need from him", text, "#### Heading" + list.
//                                      "#### Your pick" + "- [id] Text (recommended)" are the picks.
//                                      A quote (>) can change without his tick being lost, any other text can't.
//   <review-row id round>              one line in a closed section, under the id its card had.
//   <code-notes src item>              a code block, then "- `line starts with` note" for each note.
//   [[C-a w]]                          a key.
(() => {
const $$ = (s, e = document) => [...e.querySelectorAll(s)], $ = (s, e = document) => e.querySelector(s);
const make = (html, tag = "div") => { const t = document.createElement(tag); t.innerHTML = html; return t; };
const problems = [];
function problem(text) {
  problems.push(text);
  let box = $("#problems"); if (!box) { box = make(""); box.id = "problems"; document.body.prepend(box); }
  box.textContent = "This page has mistakes in its content:\n" + problems.join("\n");
}
// Two hashes of the letters only, so that the spaces and line breaks of one Markdown tool or another don't count.
function hash(text) {
  let a = 0xdeadbeef, b = 0x41c6ce57;
  for (const ch of text.replace(/\s+/g, "")) { const c = ch.codePointAt(0); a = Math.imul(a ^ c, 2654435761); b = Math.imul(b ^ c, 1597334677); }
  return (a >>> 0).toString(16).padStart(8, "0") + (b >>> 0).toString(16).padStart(8, "0");
}
async function copy(t) {
  try { await navigator.clipboard.writeText(t); return true; } catch (e) { }
  const a = document.createElement("textarea"); a.value = t; ($("dialog[open]") || document.body).append(a); a.select();
  const ok = document.execCommand("copy"); a.remove(); return ok;
}

// ---- the small things: keys, commands with a Copy button ----

function keys(root) {
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT), found = [];
  while (walk.nextNode()) if (walk.currentNode.data.includes("[[") && !walk.currentNode.parentElement.closest("code, pre, script")) found.push(walk.currentNode);
  for (const n of found) n.replaceWith(...n.data.split(/(\[\[.+?\]\])/).map(p => {
    if (!/^\[\[.+\]\]$/.test(p)) return p;
    const s = make("", "span"); s.className = "keys"; s.append(...p.slice(2, -2).split(" ").map(k => { const e = make("", "kbd"); e.textContent = k; return e; })); return s;
  }));
}
function commands(root) {
  for (const pre of $$("pre", root)) {
    const box = make(""), b = make("Copy", "button"); box.className = "cmd"; b.className = "copy"; b.type = "button";
    pre.textContent = pre.textContent.trimEnd(); pre.replaceWith(box); box.append(pre, b);
    b.onclick = async () => { b.textContent = await copy(pre.textContent) ? "Copied" : "Failed"; setTimeout(() => b.textContent = "Copy", 1400); };
  }
}

// ---- code with notes ----

function codeNotes(el) {
  const name = `${el.getAttribute("src")} ${el.getAttribute("item") || ""}`, code = $("pre", el), list = $("ul", el);
  if (!code) return problem(`${name}: no code in it`);
  const box = make(`<div></div><pre><code></code></pre>`); box.className = "code"; $("div", box).textContent = name;
  const lines = code.textContent.trimEnd().split("\n").map(t => { const s = make("", "span"); s.className = "line"; s.textContent = t; return s; });
  $("code", box).append(...lines);
  let from = 0;
  for (const li of list ? [...list.children] : []) {
    const start = $("code", li), at = start ? lines.findIndex((l, i) => i >= from && l.textContent.trim().startsWith(start.textContent.trim())) : -1;
    if (at < 0) { problem(`${name}: no line for the note "${li.textContent.trim().slice(0, 60)}"`); continue; }
    start.remove(); from = at + 1; lines[at].classList.add("noted"); lines[at].tabIndex = 0; lines[at].note = li.innerHTML.trim();
  }
  code.remove(); list?.remove(); el.append(box);
}
function hovers() {
  const card = make(""); let owner = null, pinned = false, timer; card.id = "hover"; card.hidden = true; document.body.append(card);
  const hide = () => { card.hidden = true; owner = null; pinned = false; };
  const show = (l, pin) => {
    if (owner !== l) {
      owner = l; card.innerHTML = l.note; card.hidden = false; const r = l.getBoundingClientRect(), h = card.offsetHeight;
      card.style.left = Math.max(8, Math.min(r.left + 60, innerWidth - card.offsetWidth - 8)) + "px"; card.style.top = (r.bottom + h + 12 < innerHeight ? r.bottom + 4 : r.top - h - 4) + "px";
    }
    pinned = pin;
  };
  const over = e => e.target.closest?.(".noted");
  addEventListener("mouseover", e => { if (pinned) return; clearTimeout(timer); if (over(e)) show(over(e), false); else if (!card.contains(e.target)) timer = setTimeout(hide, 200); });
  addEventListener("focusin", e => over(e) ? show(over(e), pinned) : hide());
  addEventListener("click", e => over(e) ? show(over(e), true) : card.contains(e.target) || hide());
  addEventListener("keydown", e => e.key === "Escape" && hide()); addEventListener("scroll", hide, { passive: true });
}

// ---- the review ----

// "6. The overview" is the short name and the title.
function named(el) {
  const h = $("h3", el), m = /^\s*(\w+)\.\s+(.+?)\s*$/s.exec(h?.textContent || "");
  if (!m) problem(`${el.id || el.localName}: it needs a line like "### 6. Title"`);
  el.dataset.n = m?.[1] || "?"; el.dataset.title = m?.[2] || h?.textContent || "";
  if (h) { h.textContent = ""; h.append(make("", "i"), el.dataset.title); h.firstChild.textContent = el.dataset.n; }
}
function buildCard(el, tick) {
  const copyOf = el.cloneNode(true); $$("blockquote", copyOf).forEach(q => q.remove()); named(el);
  $("h3", copyOf)?.replaceWith(el.dataset.title); el.dataset.hash = hash(copyOf.textContent);
  el.classList.add("card");
  const head = make(`<label class="tick"><input type="checkbox" class="done" autocomplete="off"><span></span></label><span class="tag changed">changed since you reviewed</span>`, "header");
  $(".tick span", head).textContent = tick; head.prepend($("h3", el) || ""); el.prepend(head);
  $$("blockquote", el).forEach((q, i) => { const p = $("p", q) || q; p.className = i ? "soon" : "ask"; q.replaceWith(p); });
  if (!$(".ask", el)) problem(`${el.id}: it needs a line like "> What we need from you"`);
  $$(":scope > p:not([class])", el).forEach(p => p.className = "what");
  const cols = make(""); cols.className = "cols";
  for (const h of $$(":scope > h4", el)) {
    const list = h.nextElementSibling;
    if (!list?.matches("ol, ul")) { problem(`${el.id}: no list under "${h.textContent}"`); continue; }
    if (h.textContent.trim() !== "Your pick") { if (!cols.isConnected) h.before(cols); const d = make(""); d.append(h, list); cols.append(d); continue; }
    const set = make("<legend>Your pick</legend>", "fieldset"), why = list.nextElementSibling;
    for (const li of list.children) {
      const first = document.createTreeWalker(li, NodeFilter.SHOW_TEXT); let t = first.nextNode(); while (t && !t.data.trim()) t = first.nextNode();
      const m = /^\s*\[([\w-]+)\]\s*/.exec(t?.data || ""); if (!m) { problem(`${el.id}: a pick needs an id, like "- [keep] Keep it": ${li.textContent.trim()}`); continue; }
      t.data = t.data.slice(m[0].length); const rec = /\s*\(recommended\)\s*$/, isRec = rec.test(li.textContent); if (isRec) li.lastChild.data = li.lastChild.data.replace(rec, "");
      const o = make(`<input type="radio" autocomplete="off"><span></span>${isRec ? "<em>we recommend this</em>" : ""}`, "label"), r = $("input", o);
      o.className = "opt"; r.name = el.id; r.value = m[1]; r.dataset.text = li.textContent.replace(/\[\[|\]\]/g, "").trim(); $("span", o).append(...li.childNodes); set.append(o);
    }
    if (why?.matches("p")) { why.className = "why"; set.append(why); }
    h.replaceWith(set); list.remove();
  }
  el.append(...make(`<div class="earlier"></div><div class="say"><textarea rows="1" autocomplete="off"></textarea><button type="button" class="wrong" aria-pressed="false">Not right</button></div>`).childNodes);
  $("textarea", el).setAttribute("aria-label", "Comment on " + el.dataset.title);
}

function review(page) {
  const KEY = page.getAttribute("key"), OLD = page.getAttribute("old"), ROUND = +page.getAttribute("round") || 1, NAME = page.getAttribute("name") || document.title;
  if (!KEY) return problem("review-page needs a key: his answers are kept under it");
  const sections = $$("review-section", page), open = sections.filter(s => !s.hasAttribute("closed")), cards = $$("review-card", page), rows = $$("review-row", page);
  let state = {}, filter = "all", kept = true;

  // ids first: two that are the same would share his answers
  const ids = new Set();
  for (const c of [...cards, ...rows]) { if (!c.id) problem(`"${$("h3", c)?.textContent}" has no id`); else if (ids.has(c.id)) problem(`two items have the id ${c.id}`); ids.add(c.id); }
  cards.forEach(c => buildCard(c, c.closest("review-section")?.getAttribute("tick") || "Done"));
  rows.forEach(r => { named(r); r.append(make("")); r.lastChild.className = "earlier"; });
  for (const s of sections) {
    const h = $("h2", s); if (!h) { problem(`section ${s.id}: it needs a line like "## Title"`); continue; }
    s.dataset.name = h.textContent; h.append(" ", make("", "small")); $(":scope > p", s)?.classList.add("lede");
    if (s.hasAttribute("closed")) { const d = make("", "details"), sum = make("", "summary"); s.classList.add("rows"); sum.append(h); d.append(sum, ...s.childNodes); s.append(d); $("small", h).textContent = $$("review-row", s).length; }
  }
  $$(":scope > blockquote", page).forEach(q => { const p = $("p", q) || q; p.className = "soon"; q.replaceWith(p); });
  const hero = make(""), main = make("", "main"); hero.className = "wrap hero"; main.className = "wrap";
  while (page.firstChild && page.firstChild.localName !== "review-section") hero.append(page.firstChild);
  main.append(...page.childNodes, make("Nothing here.", "p")); main.lastChild.id = "none";
  const bar = make(`<div class="wrap"><div id="count" role="status"></div>
    <div class="filters" role="group" aria-label="Show"><button type="button" data-f="all">All</button><button type="button" data-f="todo">Not done</button><button type="button" data-f="wrong">Needs work</button><button type="button" data-f="picks">Decisions</button></div>
    <div class="acts"><button type="button" id="next">Next <kbd>n</kbd></button><button type="button" id="copytodo">Copy what's not done</button><button type="button" id="copyall" class="main">Copy my review</button></div></div><div class="track"><div></div></div>`);
  bar.className = "bar";
  const foot = make("Always open this page from the same folder, since the browser keeps your answers for each place it's opened from. After an update, reload it: your answers stay. What you wrote before the update stands in a box you can't edit, with an empty one under it for anything new.", "footer"); foot.className = "wrap";
  const dialog = make(`<h2></h2><p></p><textarea readonly aria-label="Your review as text"></textarea><form method="dialog"><button>Close</button></form>`, "dialog");
  page.append(hero, bar, main, foot, dialog); commands(page); keys(page);

  // ---- what he said. From here on it is the page of today, line by line. ----
  const read = k => { try { return JSON.parse(localStorage.getItem(k)) || {}; } catch (e) { return {}; } };
  function store() {
    try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) { kept = false; $("#count").title = "This browser does not keep your answers. Copy your review before you close the page."; }
  }
  // Adds a text to the read-only ones, once. One of the same round that it only goes on from is replaced.
  function keep(st, round, text) {
    const had = st.earlier || [];
    if (!(text || "").trim() || had.some(e => e.round === round && e.text === text)) return st;
    return { ...st, earlier: [...had.filter(e => e.round !== round || !text.startsWith(e.text)), { round, text }].sort((a, b) => a.round - b.round) };
  }
  // was="before:after ...": the hash of the same text on an older page, so a tick from there still counts.
  const was = Object.fromEntries(cards.flatMap(c => (c.getAttribute("was") || "").split(" ").filter(Boolean).map(p => p.split(":"))));
  // Each answer carries its round, so doing this again, or in two tabs, moves nothing twice.
  function refresh() {
    if (kept) state = { ...state, ...read(KEY) };
    const before = JSON.stringify(state), old = OLD ? read(OLD) : {};
    for (const id in old) state[id] = state[id] ? keep(state[id], 1, old[id].note) : old[id];
    for (const id in state) {
      let st = state[id]; const r = st.round || 1;
      if (was[st.done]) st = { ...st, done: was[st.done] }; if (was[st.seen]) st = { ...st, seen: was[st.seen] };
      state[id] = r < ROUND ? { ...keep(st, r, st.note), note: "", round: ROUND } : st;
    }
    if (JSON.stringify(state) !== before) store();
    cards.forEach(draw); rows.forEach(r => boxes(r, texts(of(r)))); totals();
  }
  const texts = st => [...st.earlier || [], ...(st.note || "").trim() ? [{ round: st.round, text: st.note }] : []];
  function boxes(el, list) {
    $(".earlier", el).replaceChildren(...list.map(e => {
      const d = make("<b>Your earlier answer<small></small></b><p></p>"); $("small", d).textContent = `round ${e.round}`; $("p", d).textContent = e.text; return d;
    }));
  }
  // A tick counts for the text he ticked: st.done is the hash of that text. A comment belongs to a text too: st.seen.
  const of = c => state[c.id] || {}, done = c => of(c).done === c.dataset.hash;
  const touched = st => st.done || st.pick || st.wrong || st.note || st.earlier?.length;
  const changed = c => { const st = of(c); return st.done ? !done(c) : !!touched(st) && (st.seen ? st.seen !== c.dataset.hash : st.title !== c.dataset.title); };
  function save(c, change) {
    // Another tab may have written since. Only this card is ours to change.
    if (kept) state = { ...state, ...read(KEY) };
    state[c.id] = { ...of(c), ...change, round: Math.max(ROUND, of(c).round || 0), seen: c.dataset.hash, n: c.dataset.n, title: c.dataset.title, section: c.closest("review-section")?.id };
    store(); draw(c); totals();
  }
  function draw(c) {
    const st = of(c), note = $(".say textarea", c);
    $(".done", c).checked = done(c); $(".wrong", c).setAttribute("aria-pressed", !!st.wrong);
    c.classList.toggle("is-done", done(c)); c.classList.toggle("is-changed", changed(c)); c.classList.toggle("is-wrong", !!st.wrong);
    if (note.value !== (st.note || "")) note.value = st.note || "";
    note.placeholder = st.wrong ? "What's not right, and what did you expect?" : st.earlier?.length ? "Anything new? Write it here" : "Your comment";
    boxes(c, st.earlier || []); $$("[type=radio]", c).forEach(r => r.checked = r.value === st.pick);
  }
  function totals() {
    const n = cards.filter(done).length, w = cards.filter(c => of(c).wrong).length;
    $("#count").innerHTML = `${n} of ${cards.length} done` + (w ? `<small>${w} not right</small>` : "");
    $(".track div").style.width = 100 * n / cards.length + "%";
    open.forEach(s => { const all = $$("review-card", s), small = $("h2 small", s); if (small) small.textContent = `${all.filter(done).length} of ${all.length}`; });
  }
  const fits = c => ({ all: true, todo: !done(c), wrong: !!of(c).wrong, picks: !!$("fieldset", c) })[filter];
  function show(f) {
    filter = f; $$(".filters button").forEach(b => b.setAttribute("aria-pressed", b.dataset.f === f));
    cards.forEach(c => c.classList.toggle("hide", !fits(c)));
    sections.forEach(s => s.classList.toggle("hide", s.hasAttribute("closed") ? f !== "all" : !$(".card:not(.hide)", s))); $("#none").classList.toggle("hide", cards.some(fits));
  }
  function next() {
    const line = bar.offsetHeight + 40, todo = cards.filter(c => !done(c) && !c.classList.contains("hide"));
    const on = document.activeElement.closest(".card"), after = todo.filter(c => on ? on.compareDocumentPosition(c) & 4 : c.getBoundingClientRect().top > line);
    const c = after[0] || todo[0]; if (!c) return;
    c.tabIndex = -1; c.focus({ preventScroll: true }); c.scrollIntoView();
  }
  const lines = t => t.trim().replace(/\n/g, "\n      ");
  function entry(id, st, box) {
    const r = $(`#${CSS.escape(id)} [type=radio][value="${st.pick}"]`);
    return [`[${box}] ${st.n}. ${st.title} (${id})`, st.pick && `    pick: ${r ? r.dataset.text : st.pick}`, st.wrong && "    NOT RIGHT",
      ...(st.earlier || []).map(e => `    earlier, round ${e.round}: ${lines(e.text)}`), (st.note || "").trim() && `    new comment: ${lines(st.note)}`].filter(Boolean).join("\n");
  }
  function text(todo) {
    const out = [`${NAME} review, ${cards.filter(done).length} of ${cards.length} done` + (todo ? ". Not done yet:" : "")], now = c => ({ ...of(c), n: c.dataset.n, title: c.dataset.title });
    for (const s of open) {
      const list = $$("review-card", s).filter(c => todo ? !done(c) : touched(of(c)));
      if (list.length) out.push(s.dataset.name.toUpperCase() + "\n" + list.map(c => entry(c.id, now(c), done(c) ? "x" : changed(c) ? "changed since" : " ")).join("\n"));
    }
    // A row stays out, unless it only informs or was settled in this round: he may have written on it after we last heard from him.
    const late = rows.filter(r => +(r.getAttribute("round") || ROUND) === ROUND && (texts(of(r)).length || of(r).pick || of(r).wrong));
    if (!todo && late.length) out.push("NOT OPEN ANY MORE, BUT YOU WROTE THIS\n" + late.map(r => entry(r.id, now(r), "moved")).join("\n"));
    // What he said about an item that has left the page still goes along.
    const gone = Object.keys(state).filter(id => !ids.has(id) && touched(state[id]));
    if (!todo && gone.length) out.push("NO LONGER ON THE PAGE\n" + gone.map(id => entry(id, state[id], state[id].done ? "x" : " ")).join("\n"));
    return out.length > 1 ? out.join("\n\n") : out[0] + "\n\n" + (todo ? "Nothing." : "Nothing ticked or written yet.");
  }
  async function give(todo) {
    const t = text(todo); $("textarea", dialog).value = t; dialog.showModal(); const ok = await copy(t);
    $("h2", dialog).textContent = ok ? "Copied" : "Copy this text"; $("p", dialog).textContent = ok ? "Paste it to us. This is what it says." : "The browser didn't let us copy it. Select it all and press cmd+c.";
  }
  cards.forEach(c => {
    const tick = () => ({ done: c.dataset.hash }), note = $(".say textarea", c);
    $(".done", c).onchange = e => save(c, { done: e.target.checked ? c.dataset.hash : "" });
    $$("[type=radio]", c).forEach(r => r.onchange = () => save(c, { pick: r.value, ...tick() }));
    $(".wrong", c).onclick = () => { const on = !of(c).wrong; save(c, on ? { wrong: true, ...tick() } : { wrong: false }); if (on) note.focus(); };
    note.oninput = () => save(c, { note: note.value });
  });
  $$(".filters button").forEach(b => b.onclick = () => show(b.dataset.f));
  $("#next").onclick = next; $("#copyall").onclick = () => give(false); $("#copytodo").onclick = () => give(true);
  document.addEventListener("keydown", e => { if (e.key === "n" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.target.closest("textarea") && !dialog.open) { e.preventDefault(); next(); } });
  // Another tab wrote, or the browser brought this page back as it was.
  addEventListener("storage", refresh); addEventListener("pageshow", refresh);
  refresh(); show("all");
}

const TAGS = ["review-page", "review-section", "review-card", "review-row", "code-notes"];
function start() {
  // "ph <name>" outside of backticks is a tag to a browser, and its text would be gone without a word.
  for (const e of $$("body *")) if (e instanceof HTMLUnknownElement || e.localName.includes("-") && !TAGS.includes(e.localName)) problem(`<${e.localName}> is no tag of ours. Put it in backticks`);
  for (const e of $$("review-card review-card, review-row review-row, review-card review-section, code-notes code-notes")) problem(`${e.id || e.localName}: the one before it is not closed`);
  $$("code-notes").forEach(codeNotes); if ($(".noted")) hovers();
  const page = $("review-page"); if (page) review(page); else { document.body.classList.add("wrap"); keys(document.body); }
  document.documentElement.dataset.ready = problems.length;
}
document.readyState === "loading" ? document.addEventListener("DOMContentLoaded", start) : start();
})();
