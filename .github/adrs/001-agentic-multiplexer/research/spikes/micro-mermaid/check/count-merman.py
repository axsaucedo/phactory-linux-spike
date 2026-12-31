# Counts the lines of merman 0.14.0 by part and by kind: python3 -I count-merman.py CARGO_REGISTRY_SRC_FOLDER
import os,re,sys,collections
R=sys.argv[1]
def rs(d):
    for p,_,fs in os.walk(d):
        for f in fs:
            if f.endswith(".rs"): yield os.path.join(p,f)
def istest(rel):
    parts=rel.split("/")
    return any(x in("tests","benches","examples","test_support","fixtures") for x in parts[:-1]) or re.search(r"(^|_)(tests?|test_support|calibration|bench)\.rs$",parts[-1]) is not None
def split(text):
    """lines outside of an inline test module, and lines in one"""
    L=text.split("\n"); out=[];t=[];i=0
    while i<len(L):
        if re.match(r"\s*#\[cfg\((all\()?test",L[i]):
            j=i+1
            while j<len(L) and re.match(r"\s*#\[",L[j]): j+=1
            if j<len(L) and re.match(r"\s*(pub(\(.*?\))? )?mod \w+ \{",L[j]):
                ind=re.match(r"\s*",L[j]).group(0); k=j+1
                while k<len(L) and L[k]!=ind+"}": k+=1
                t+=L[i:k+1]; i=k+1; continue
        out.append(L[i]); i+=1
    return out,t
KINDS="flowchart sequence state class er gantt pie journey git_graph gitgraph mindmap timeline".split()
def part(c,rel):
    r=rel.split("src/",1)[-1]
    if c in("dugong","dugong-graphlib"): return "layout: a port of dagre, Mermaid's own algorithm"
    if c=="merman-layout-shoal": return "layout: Shoal, its own engine, the default"
    if c.startswith("merman-ascii"): return "drawing as letters for a terminal"
    if c in("merman-analysis","merman-editor-core"): return "help for editors: finding and mending mistakes"
    if c in("merman-core","merman-core-flow","merman-core-graph","merman-core-sequence","merman-core-structured","merman-core-preprocess","merman-model","merman-markup"):
        if "theme" in r or "css_color" in r or "presentation" in r: return "themes and styling"
        if c in("merman-markup",) or r.startswith("text") : return "text: measuring, breaking, HTML and Markdown in labels"
        return "reading: the parsers of 35 kinds and what they give"
    if c=="merman-theme-contract": return "themes and styling"
    if c=="merman-unicode-linebreak": return "text: measuring, breaking, HTML and Markdown in labels"
    if c.startswith("merman-render"):
        if re.search(r"theme|style",r): return "themes and styling"
        if re.search(r"(^|/)(text|math|svg_label|label)",r): return "text: measuring, breaking, HTML and Markdown in labels"
        if re.search(r"graph_layout|dagre|elk|layered|swimlane",r): return "layout: joining the engines to each kind (dagre, ELK, Shoal, lanes)"
        return "drawing: each kind into SVG and shapes"
    return "the front: one interface over all of it"
P=collections.Counter();T=collections.Counter();code=collections.Counter();tests=0;tot=0;par=0;inl=0
fam=collections.Counter()
for d in sorted(os.listdir(R)):
    m=re.match(r"((?:merman|dugong)[a-z-]*)-0\.14\.0$",d)
    if not m: continue
    for f in rs(os.path.join(R,d)):
        rel=os.path.relpath(f,os.path.join(R,d)); s=open(f,errors="replace").read()
        o,t=split(s.rstrip("\n"))
        tot+=len(o)+len(t)
        if istest(rel): tests+=len(o)+len(t); T[m.group(1)]+=len(o)+len(t); continue
        tests+=len(t); inl+=len(t)
        p=part(m.group(1),rel); P[p]+=len(o)
        code[p]+=sum(1 for l in o if l.strip() and not l.strip().startswith("//"))
        if re.search(r"parity|legacy|dagre|elk|cytoscape|rough|mermaid_style|compat",rel) or m.group(1).startswith("dugong"): par+=len(o)
print("all lines",tot,"tests",tests,"of which inline",inl)
for p,n in P.most_common(): print(f"{n:8} {code[p]:8} {p}")
print("sum",sum(P.values()),sum(code.values())); print("files whose path names parity, legacy, dagre, elk, cytoscape, rough, mermaid_style or compat:",par)
print("--- by kind, without tests, all but the terminal and editor crates")
K={"flowchart":r"flow","sequence":r"sequence","state":r"state","class":r"(^|/)class","er":r"(^|/)er(\.|/|_)","gantt":"gantt","pie":r"(^|/)pie","journey":"journey","gitGraph":"git_?graph","mindmap":"mindmap","timeline":"timeline"}
k=collections.Counter();g=collections.Counter();kfiles=0
others=r"agentflow|architecture|block|c4|cynefin|event_?modeling|info\.|info/|ishikawa|(^|/)json|kanban|packet|quadrant|radar|railroad|requirement|sankey|swimlane|tree_?view|treemap|use_?case|venn|wardley|xy_?chart|zenuml"
for d in sorted(os.listdir(R)):
    m=re.match(r"((?:merman|dugong)[a-z-]*)-0\.14\.0$",d)
    if not m or m.group(1).startswith("merman-ascii") or m.group(1) in("merman-analysis","merman-editor-core"): continue
    c=m.group(1)
    for f in rs(os.path.join(R,d)):
        rel=os.path.relpath(f,os.path.join(R,d))
        if istest(rel): continue
        n=len(split(open(f,errors="replace").read().rstrip("\n"))[0])
        key=c.replace("merman-","")+"/"+rel.replace("src/","")
        hit=None
        if re.search(others,rel): hit="the 24 other kinds"
        else:
            for a,b in K.items():
                if re.search(b,key.replace("render-flow/","render-flow/flow/")): hit=a;break
        k[hit or "shared"]+=n
        if not hit: g[c+"/"+rel.replace("src/","").split("/")[0]]+=n
for a,n in k.most_common(): print(f"{n:8} {a}")
print(sum(k.values())); print(g.most_common(28))
