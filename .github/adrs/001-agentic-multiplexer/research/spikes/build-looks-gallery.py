#!/usr/bin/env python3
"""Regenerate looks-gallery.html from the media folders of the looks spikes.

Run from this folder after a spike adds clips: python3 build-looks-gallery.py
A folder with media/captions.json (file, title, look, group) gets captions, a section per group and a
pick on each choice; the others list their files.
"""
import html, json, os

GROUPS = [
    ("looks-shader-2", "Round 2: every piece in several styles", "Unmodified Ghostty, one shader steered by ph. Dark only. Pick one in each section, then press 'copy my picks'."),
    ("looks-shader", "Round 1: stock Ghostty with a shader", "The clips from before your review, for comparison."),
    ("looks-native", "Our own window", "A prototype window on the same daemon. Every pane is a layer, moved with springs."),
    ("looks-cells", "Cells and graphics, no shader", "What the daemon can draw by itself."),
]
# Sections of a captioned folder: name, heading, whether it is a choice.
SECTIONS = [
    ("tabs", "Tab styles", True), ("border", "Pane line and title", True), ("marks", "State marks, and how work moves", True),
    ("status", "Status line", True), ("popup", "Popup", True), ("glow", "How much glow", True), ("title", "Colours of the name in front", True),
    ("drift", "When the colours turn", True), ("motion", "Panes opening, closing and zooming", False), ("cells", "Without a shader: iTerm2 and other terminals", False),
]
HEAD = """<!doctype html><meta charset="utf-8"><title>phactory looks: clips</title>
<style>
:root{color-scheme:dark;--bg:#0f1115;--fg:#e6e6e6;--dim:#9aa0aa;--line:#2a2e37;--panel:#171a21;--on:#6cb6ff}
body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.5 -apple-system,system-ui,sans-serif}
header{position:sticky;top:0;background:var(--bg);border-bottom:1px solid var(--line);padding:10px 20px;display:flex;gap:8px 14px;align-items:center;z-index:2;flex-wrap:wrap}
header b{font-size:16px}a.j,button{color:var(--fg);background:none;font:inherit;text-decoration:none;border:1px solid var(--line);border-radius:6px;padding:3px 10px;cursor:pointer}
button#copy{border-color:var(--on)}label{color:var(--dim)}main{padding:8px 20px 60px}h2{margin:32px 0 2px}h3{margin:26px 0 8px;scroll-margin-top:110px}p.d{color:var(--dim);margin:0 0 12px}
.grid{display:grid;grid-template-columns:repeat(var(--cols,2),minmax(0,1fr));gap:14px}
figure{margin:0;background:var(--panel);border:1px solid var(--line);border-radius:8px;overflow:hidden}
figure.all{margin-bottom:14px}figure.picked{border-color:var(--on);box-shadow:0 0 0 1px var(--on)}
figure video,figure img{display:block;width:100%;background:#000;cursor:zoom-in}
figcaption{padding:6px 10px;font-weight:600;display:flex;justify-content:space-between;gap:12px}figcaption span{color:var(--dim);font-weight:400}
figcaption label{color:var(--fg);cursor:pointer;white-space:nowrap}figure p{margin:0;padding:0 10px 8px;color:var(--dim)}figure p a{color:inherit}
figure.big{position:fixed;inset:3vh 3vw;z-index:5;display:flex;flex-direction:column}figure.big video,figure.big img{flex:1;min-height:0;object-fit:contain;cursor:zoom-out}
#picks{white-space:pre-wrap;color:var(--dim);margin:0 20px}
</style>
<header><b>phactory looks: clips</b>
"""
CONTROLS = """<label>columns <input id=c type=range min=1 max=4 value=2></label>
<label>speed <select id=s><option>0.25<option>0.5<option selected>1<option>2</select></label>
<label><input id=a type=checkbox checked> play all, looping</label>
<button id=copy>copy my picks</button><span style="color:var(--dim)">click a clip to enlarge, Esc or a click on its name to close</span></header><pre id=picks></pre>"""
TAIL = """<script>
const V=[...document.querySelectorAll('video')],$=i=>document.getElementById(i),c=$('c'),s=$('s'),a=$('a');
c.oninput=()=>document.documentElement.style.setProperty('--cols',c.value);
const rate=()=>V.forEach(v=>v.playbackRate=+s.value);s.onchange=rate;
// Only play what is on screen, so 60 clips do not all decode at once.
const io=new IntersectionObserver(es=>es.forEach(e=>{if(a.checked&&e.isIntersecting)e.target.play().catch(()=>{});else e.target.pause()}),{threshold:.25});
V.forEach(v=>io.observe(v));a.onchange=()=>V.forEach(v=>{io.unobserve(v);io.observe(v)});rate();
// The player's bar covers the status line and swallows clicks, so only an enlarged clip has one.
const big=(f,on)=>{f.classList.toggle('big',on);const v=f.querySelector('video');if(v)v.controls=on};
document.querySelectorAll('figure').forEach(f=>f.addEventListener('click',e=>{if(e.target.closest('label,a'))return;if(e.target.matches('video,img')||f.matches('.big'))big(f,!f.matches('.big'))}));
addEventListener('keydown',e=>{if(e.key=='Escape')document.querySelectorAll('.big').forEach(f=>big(f,false))});
// Picks: one a section, kept in this browser.
const R=[...document.querySelectorAll('input[type=radio]')],K='ph-looks-picks';let P={};
try{P=JSON.parse(localStorage.getItem(K))||{}}catch{}
const text=()=>{const h=[...new Set(R.map(r=>r.name))];return 'My picks for phactory:\\n'+h.map(n=>`- ${n}: ${P[n]||'(none yet)'}`).join('\\n')};
const show=()=>R.forEach(r=>{r.checked=P[r.name]==r.value;r.closest('figure').classList.toggle('picked',r.checked)});show();
R.forEach(r=>r.onchange=()=>{P[r.name]=r.value;try{localStorage.setItem(K,JSON.stringify(P))}catch{};show()});
$('copy').onclick=async()=>{const t=text();$('picks').textContent=t;try{await navigator.clipboard.writeText(t);$('copy').textContent='copied'}catch{const r=document.createRange();r.selectNodeContents($('picks'));getSelection().removeAllRanges();getSelection().addRange(r);$('copy').textContent=document.execCommand('copy')?'copied':'select and copy below'}setTimeout(()=>$('copy').textContent='copy my picks',1500)};
</script>"""

def media(g, f, poster=""):
    src = html.escape(f"{g}/media/{f}")
    return f'<video src="{src}"{poster} muted loop playsinline preload="metadata"></video>' if f.endswith(".mp4") else f'<img src="{src}" loading="lazy">'

def captioned(g, caps):
    out = []
    for key, title, choice in SECTIONS:
        mine = [c for c in caps if c["group"] == key]
        if not mine: continue
        out.append(f'<h3 id="{key}">{title}</h3>')
        for c in [c for c in mine if c["file"].startswith("still-all-")]:
            out.append(f'<figure class=all>{media(g, c["file"])}<figcaption>{html.escape(c["title"])}</figcaption></figure>')
        out.append("<div class=grid>")
        stills = {c["file"] for c in mine}
        for c in mine:
            f = c["file"]
            if f.startswith("still-"): continue
            still = "still-" + os.path.splitext(f)[0] + ".jpg"
            has = still in stills
            pick = f'<label><input type=radio name="{html.escape(title)}" value="{html.escape(c["title"])}"> pick</label>' if choice else ""
            poster = f' poster="{g}/media/{still}"' if has else ""
            link = f' <a href="{g}/media/{still}">still</a>' if has else ""
            out.append(f'<figure>{media(g, f, poster)}<figcaption>{html.escape(c["title"])}{pick}</figcaption><p>{html.escape(c["look"])}{link}</p></figure>')
        out.append("</div>")
    return out

out, links = [], []
for g, title, desc in GROUPS:
    d = os.path.join(g, "media")
    out.append(f'<h2 id="{g}">{title}</h2><p class=d>{desc} Folder: <code>{g}/</code>, report: <a href="{g}/REPORT.md" style="color:inherit">REPORT.md</a></p>')
    caps = os.path.join(d, "captions.json")
    if os.path.exists(caps):
        caps = json.load(open(caps))
        out += captioned(g, caps)
        links += [(k, t.split(",")[0].split(":")[0].lower()) for k, t, _ in SECTIONS if any(c["group"] == k for c in caps)]
        continue
    links.append((g, g.replace("looks-", "").replace("shader", "round 1")))
    out.append("<div class=grid>")
    fs = sorted(os.listdir(d)) if os.path.isdir(d) else []
    clips = [f for f in fs if f.endswith(".mp4")] + [f for f in fs if f.endswith((".jpg", ".png", ".gif"))]
    # No light theme, and none of the -yours and -stamp takes, which look like the plain ones.
    clips = [f for f in clips if not any(x in f for x in ("-light", "-yours", "-stamp"))]
    for f in clips:
        name = os.path.splitext(f)[0].replace("still-", "").replace("-", " ")
        out.append(f"<figure>{media(g, f)}<figcaption>{html.escape(name)}<span>{html.escape(f)}</span></figcaption></figure>")
    if not clips:
        out.append("<p class=d>Nothing here yet.</p>")
    out.append("</div>")
nav = "".join(f'<a class=j href="#{k}">{html.escape(t)}</a>\n' for k, t in links)
open("looks-gallery.html", "w").write(HEAD + nav + CONTROLS + "<main>" + "\n".join(out) + "</main>" + TAIL)
print("wrote looks-gallery.html")
